/* Tiny static power-off helper for the real-rootfs demo, where our script is
 * PID 1 (no systemd) and /sbin/poweroff would have nobody to talk to. */
#include <unistd.h>
#include <sys/reboot.h>
int main(void) { sync(); reboot(RB_POWER_OFF); for (;;) pause(); }
