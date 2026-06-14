#!/usr/bin/env bash
# Boot the ThinLTO + kCFI modern kernel. Needs ../minimal/initramfs.cpio.gz.
HERE="$(cd "$(dirname "$0")" && pwd)"
exec qemu-system-x86_64 -M q35 -accel kvm -cpu host -smp 2 -m 1024 \
  -kernel "$HERE/bzImage" -initrd "$HERE/../minimal/initramfs.cpio.gz" \
  -append "console=ttyS0" -nographic -no-reboot
