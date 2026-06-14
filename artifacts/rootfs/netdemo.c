/* Static network self-test for the rootfs networking demo.
 * Connects out to 1.1.1.1:80 (by IP, so no DNS needed) over virtio-net + QEMU's
 * user-mode NAT, issues an HTTP request, and prints the status line — proving
 * the whole path: virtio_net driver -> IP stack -> routing -> NAT -> internet. */
#include <arpa/inet.h>
#include <netinet/in.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <unistd.h>

static int http_get(const char *ip)
{
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) { perror("socket"); return -1; }

    struct timeval tv = { .tv_sec = 8, .tv_usec = 0 };
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
    setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof tv);

    struct sockaddr_in sa = { 0 };
    sa.sin_family = AF_INET;
    sa.sin_port = htons(80);
    inet_pton(AF_INET, ip, &sa.sin_addr);

    if (connect(fd, (struct sockaddr *)&sa, sizeof sa) != 0) {
        perror("connect");
        close(fd);
        return -1;
    }
    printf("[netdemo] TCP connect to %s:80 OK\n", ip);

    const char *req = "GET / HTTP/1.0\r\nHost: one.one.one.one\r\nConnection: close\r\n\r\n";
    if (write(fd, req, strlen(req)) < 0) { perror("write"); close(fd); return -1; }

    char buf[256];
    ssize_t n = read(fd, buf, sizeof buf - 1);
    if (n > 0) {
        buf[n] = 0;
        char *eol = strpbrk(buf, "\r\n");
        if (eol) *eol = 0;
        printf("[netdemo] HTTP response: %s\n", buf);
    } else {
        printf("[netdemo] connected but no HTTP response\n");
    }
    close(fd);
    return 0;
}

int main(void)
{
    printf("[netdemo] testing real internet via virtio-net + QEMU NAT...\n");
    if (http_get("1.1.1.1") == 0)
        printf("[netdemo] NETWORK OK\n");
    else
        printf("[netdemo] NETWORK FAILED\n");
    return 0;
}
