#!/usr/bin/env bash
# Boot the Rust-enhanced Linux 7.1 kernel. The userspace init drives the
# /dev/rust-safe-counter driver and prints PASS. Ctrl-A X to quit.
HERE="$(cd "$(dirname "$0")" && pwd)"
exec qemu-system-x86_64 -M q35 -accel kvm -cpu host -smp 2 -m 1024 \
  -kernel "$HERE/bzImage" -initrd "$HERE/initramfs.cpio.gz" \
  -append "console=ttyS0" -nographic -no-reboot
