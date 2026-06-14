#!/usr/bin/env bash
# Boot the minimal Linux 7.1 kernel under QEMU. Ctrl-A then X to quit.
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
exec qemu-system-x86_64 \
  -M pc -accel kvm -m 256M \
  -kernel "$HERE/bzImage" \
  -initrd "$HERE/initramfs.cpio.gz" \
  -append "console=ttyS0" \
  -nographic -no-reboot
