# Phase 7 — The modern kernel on a real Debian rootfs

Booting our hardened **`7.1.0-modern`** kernel against a genuine Debian userland
on a **virtio block device** — not an initramfs toy, a real root filesystem.

## Build the rootfs (no loop-mount, no fuss)

```bash
# 1. a minimal Debian base system (Debian 13 "trixie")
sudo apt-get install -y debootstrap
sudo debootstrap --arch=amd64 --variant=minbase \
     --include=procps,iproute2,nano \
     stable rootfs-debian http://deb.debian.org/debian      # ~233 MB

# 2. our PID-1 demo script + a tiny static power-off helper
gcc -static -Os -s -o kpoweroff kpoweroff.c
sudo cp kpoweroff demo-init.sh rootfs-debian/

# 3. turn the directory into an ext4 image WITHOUT mounting it
#    (mke2fs -d populates the fs at creation — no root loop device needed)
sudo mkfs.ext4 -q -F -L debianroot -d rootfs-debian rootfs.img 2G
```

The `mkfs.ext4 -d <dir>` trick is the key convenience: it builds a populated
ext4 image directly from a directory tree, so we never touch `losetup`/`mount`
(which are awkward and root-only under WSL2).

Because the rootfs has **no init system** (`minbase` ships none), we boot with
`init=/demo-init.sh`: it mounts `/proc` + `/sys`, prints a few facts proving it's
a real userland, greps `dmesg` for the kernel's hardening, then calls the static
`kpoweroff` (a 4-line `reboot(RB_POWER_OFF)`), since `/sbin/poweroff` would have
no systemd to talk to.

## Boot it (virtio-blk root)

```bash
qemu-system-x86_64 -M q35 -accel kvm -cpu host -smp 2 -m 1024 \
  -kernel build-modern/arch/x86/boot/bzImage \
  -drive file=rootfs.img,if=virtio,format=raw \
  -append "root=/dev/vda rw console=ttyS0 init=/demo-init.sh" \
  -nographic -no-reboot
```

This exercises real driver paths in the modern kernel: `virtio_blk` finds the
disk, the built-in `ext4` mounts it read-write as `/dev/vda`, and a dynamically
linked `bash` (with all its shared libraries on that disk) runs as PID 1.

## Result (QEMU rc=0, captured `artifacts/modern/rootfs-boot.log`)

```
================ REAL DEBIAN ON THE 7.1-modern KERNEL ================
--- uname -a ---
Linux (none) 7.1.0-modern #1 SMP PREEMPT_DYNAMIC ... x86_64 GNU/Linux
--- /etc/os-release ---
PRETTY_NAME="Debian GNU/Linux 13 (trixie)"
--- it is a real userland ---
  /usr/bin entries : 288
  dpkg            : Debian 'dpkg' package management program version 1.22.22 (amd64).
  root mount      : /dev/vda on / type ext4 (rw,relatime)
--- kernel hardening seen from userspace (dmesg) ---
SMP alternatives: CFI: Using rehashed retpoline kCFI
landlock: Up and running.
Spectre V2 : Mitigation: Retpolines
virtio_blk virtio0: [vda] 4194304 512-byte logical blocks (2.15 GB/2.00 GiB)
================ test OK — powering off ================
ACPI: PM: Preparing to enter system sleep state S5
reboot: Power down
```

A full Debian 13 root filesystem on `/dev/vda` (ext4 over virtio), 288 userland
binaries, `dpkg` working, and the kernel's kCFI + Landlock + Spectre mitigations
all visible from inside that userland — then a clean ACPI power-off.

## Networking (virtio-net + QEMU NAT) — real internet from the guest

The modern kernel already has `virtio-net` built in, so we just add a NIC and a
user-mode NAT to QEMU and configure the interface from our init script:

```bash
qemu-system-x86_64 ... \
  -drive file=rootfs.img,if=virtio,format=raw \
  -netdev user,id=n0 -device virtio-net-pci,netdev=n0 \
  -append "root=/dev/vda rw console=ttyS0 init=/demo-init-net.sh"
```

`demo-init-net.sh` brings the NIC up with QEMU's standard SLIRP addressing
(guest `10.0.2.15/24`, gateway `10.0.2.2`, DNS `10.0.2.3`) using `ip` from
`iproute2` — no DHCP client needed. (Without udev the NIC keeps its kernel name
`eth0`, which the script detects generically.) Then a tiny static client,
`netdemo`, connects out to `1.1.1.1:80` *by IP* (so no DNS dependency) and issues
an HTTP request.

### Result (`artifacts/rootfs/boot-net.log`, QEMU rc=0)

```
================ NETWORKING ON 7.1-modern (virtio-net) ================
[net] NIC = eth0
eth0   UP   10.0.2.15/24  fe80::5054:ff:fe12:3456/64
default via 10.0.2.2 dev eth0
[netdemo] testing real internet via virtio-net + QEMU NAT...
[netdemo] TCP connect to 1.1.1.1:80 OK
[netdemo] HTTP response: HTTP/1.1 301 Moved Permanently     <-- real reply from Cloudflare
[netdemo] NETWORK OK
```

That `301 Moved Permanently` is a genuine HTTP response from Cloudflare's
`1.1.1.1`, fetched over the full path: the Rust-free C `virtio_net` driver → the
kernel IP stack → routing → QEMU's NAT → the internet. The modern kernel's
networking works end-to-end against a real Debian userland.

## Going further
Add `systemd-sysv` to `--include=` and boot *without* `init=` to get a full
systemd boot to a serial login; forward a host port with
`-netdev user,id=n0,hostfwd=tcp::2222-:22`; resize with `resize2fs`. The kernel
already has the drivers (virtio-net, ext4 online resize) built in.
