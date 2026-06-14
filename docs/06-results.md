# Consolidated results

All three kernels are Linux **7.1.0**, built on a 12-core Ryzen 5 5500 / 15 GiB /
Ubuntu 24.04 (WSL2), and **boot-tested under QEMU 8.2 with KVM**.

## Summary table

| | Minimal | Modern | Rust-enhanced |
|---|---|---|---|
| Config base | `tinyconfig` (+boot opts) | `defconfig` + `modern.config` | `defconfig` + `RUST` |
| Compiler | gcc 13.3 | clang/lld 18 (`LLVM=1`) | clang 18 + rustc 1.91.1 |
| `bzImage` | **945 KB** | **20 MB** (zstd) | **15 MB** |
| `=y` symbols | 522 | 1852 | 1626 |
| Build time | ~40 s | 18 m 55 s | 9 m 25 s |
| Boots to userspace | ✅ 0.29 s | ✅ 1.49 s (2 vCPU, q35) | ✅ + driver PASS |

## Minimal — captured boot (KVM)

```
[    0.261603] Unpacking initramfs...
[    0.294286] Run /init as init process

==================================================
  Hello from the MINIMAL Linux 7.1 kernel!
  I am PID 1 (init), launched from initramfs.
  The whole bzImage is < 1 MB.
==================================================

[    0.696909] reboot: Power off not available: System halted instead
```

Full log: `artifacts/minimal/boot.log`.

## Modern — captured boot highlights (q35, KVM, 2 vCPU)

```
Linux version 7.1.0-modern … clang 18.1.3 … #1 SMP PREEMPT_DYNAMIC
SMP alternatives: CFI: Using rehashed retpoline kCFI     <-- kCFI active
landlock: Up and running.
SELinux:  Initializing.
Spectre V2 : Mitigation: Retpolines
smpboot: Total of 2 processors activated (14399.67 BogoMIPS)
Run /init as init process
reboot: Power down                                       <-- clean ACPI poweroff
```

Full log: `artifacts/modern/boot.log`. Final `.config`: `artifacts/modern/config`.

## Rust-enhanced — captured boot (q35, KVM, 2 vCPU)

Four built-in Rust modules init at boot; then the userspace test exercises our
own driver:

```
rust_minimal: Rust minimal sample (init) / Am I built-in? true
rust_misc_device: Initialising Rust Misc Device Sample
rust_safe_counter: init — safe Rust device coming up        <-- our module
rust_print: … c = "hello, world"
x86/mm: Checked W+X mappings: passed, no W+X pages found.
misc rust-safe-counter: opened / hello from safe Rust / reset / count -> 1/2/3
[rust-test] counter value = 3 (expected 3) -> PASS          <-- our driver works
reboot: Power down
```

Full log: `artifacts/rust/boot.log`. Module source:
`artifacts/rust/rust_safe_counter.rs`. Test program:
`artifacts/rust/rust_test_init.c`.

---

# Extension work (second round)

## ThinLTO modern kernel — `artifacts/modern-lto/`
| | Modern | Modern+ThinLTO |
|---|---|---|
| `LTO_CLANG_THIN` / `CFI` | off / y | **y / y** |
| Build time | 18 m 55 s | 21 m 25 s |
| Peak RAM | 7.7 GiB | 6.0 GiB |
| `bzImage` | 20 MB | 18 MB |
Boot: `CFI: Using rehashed retpoline kCFI` + clean power-down (rc=0).

## Rust PCI driver — `artifacts/rust/rust_pci_probe.rs` (boot with `-device pci-testdev`)
```
rust_pci_probe 0000:00:03.0: probing pci-testdev (PCI ID REDHAT, 0x5)
rust_pci_probe 0000:00:03.0: config space  vendor=0x1b36 device=0x0005 rev=0x00
rust_pci_probe 0000:00:03.0: BAR0 base = 0xfebd5000
rust_pci_probe 0000:00:03.0: MMIO ok, testdev data-match count = 1 -> driver bound
```

## C→Rust rewrite (`rust_crc16`) — `artifacts/rust/rust_crc16.rs`
```
rust_crc16: len= 9  rust=0xbb3d  C=0xbb3d  match   (0xBB3D = canonical CRC-16/ARC check value)
rust_crc16: overall PASS — the safe Rust port is bit-identical to the C original
```
Full log of both: `artifacts/rust/boot-pci-crc16.log`.
