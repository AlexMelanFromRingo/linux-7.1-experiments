/* Minimal PID 1 (init) for the minimal-kernel boot test.
 * Statically linked, writes a banner to the console (fd 1), then powers off. */
#include <unistd.h>
#include <string.h>
#include <sys/reboot.h>

int main(void)
{
    static const char msg[] =
        "\n"
        "==================================================\n"
        "  Hello from the MINIMAL Linux 7.1 kernel!\n"
        "  I am PID 1 (init), launched from initramfs.\n"
        "  The whole bzImage is < 1 MB.\n"
        "==================================================\n"
        "  Powering off...\n\n";

    write(1, msg, sizeof(msg) - 1);
    sync();

    /* Clean ACPI power-off if available; otherwise fall back to restart.
     * QEMU is run with -no-reboot, so a restart also makes it exit. */
    reboot(RB_POWER_OFF);
    reboot(RB_AUTOBOOT);

    for (;;)
        pause();
    return 0;
}
