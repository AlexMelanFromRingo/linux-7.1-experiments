/* PID 1 for the Rust-kernel boot test.
 * Mounts devtmpfs, then exercises the /dev/rust-safe-counter driver written in
 * Rust: HELLO, RESET, three INCs, then GET — expecting the value 3.
 * Statically linked; prints to the serial console and powers off. */
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mount.h>
#include <sys/reboot.h>
#include <sys/stat.h>
#include <unistd.h>

#define RUST_COUNTER_INC   _IO('C', 0x01)
#define RUST_COUNTER_GET   _IOR('C', 0x02, uint64_t)
#define RUST_COUNTER_RESET _IO('C', 0x03)
#define RUST_COUNTER_HELLO _IO('C', 0x04)

static void say(const char *s) { write(1, s, strlen(s)); }

int main(void)
{
    say("\n========== Rust driver userspace test ==========\n");

    mkdir("/dev", 0755);
    if (mount("devtmpfs", "/dev", "devtmpfs", 0, NULL) != 0)
        say("[rust-test] warning: could not mount devtmpfs\n");

    int fd = open("/dev/rust-safe-counter", O_RDWR);
    if (fd < 0) {
        say("[rust-test] FAILED to open /dev/rust-safe-counter\n");
        goto out;
    }
    say("[rust-test] opened /dev/rust-safe-counter\n");

    ioctl(fd, RUST_COUNTER_HELLO);
    ioctl(fd, RUST_COUNTER_RESET);
    ioctl(fd, RUST_COUNTER_INC);
    ioctl(fd, RUST_COUNTER_INC);
    ioctl(fd, RUST_COUNTER_INC);

    uint64_t v = 0;
    ioctl(fd, RUST_COUNTER_GET, &v);

    char buf[80];
    int n = snprintf(buf, sizeof buf,
                     "[rust-test] counter value = %llu (expected 3) -> %s\n",
                     (unsigned long long)v, v == 3 ? "PASS" : "FAIL");
    write(1, buf, n);
    close(fd);

out:
    say("========== test done, powering off ==========\n\n");
    sync();
    reboot(RB_POWER_OFF);
    for (;;)
        pause();
    return 0;
}
