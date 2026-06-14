#!/bin/bash
# PID 1 for the real-Debian-rootfs boot test of the modern kernel.
mount -t proc  proc /proc  2>/dev/null
mount -t sysfs sys  /sys   2>/dev/null
echo
echo "================ REAL DEBIAN ON THE 7.1-modern KERNEL ================"
echo "--- uname -a ---";          uname -a
echo "--- /etc/os-release ---";   grep -E 'PRETTY_NAME|VERSION=' /etc/os-release
echo "--- it is a real userland ---"
echo "  /usr/bin entries : $(ls /usr/bin | wc -l)"
echo "  dpkg            : $(dpkg --version | head -1)"
echo "  root mount      : $(mount | grep ' / ' )"
echo "--- kernel hardening seen from userspace (dmesg) ---"
dmesg | grep -iE 'kCFI|landlock|Spectre V2 : Mitigation|Run /init|virtio_blk' | head
echo "================ test OK — powering off ================"
echo
/kpoweroff
