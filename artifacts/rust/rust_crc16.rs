// SPDX-License-Identifier: GPL-2.0

//! C-to-Rust rewrite demonstration.
//!
//! This module reimplements the kernel's C `crc16()` routine (from
//! `lib/crc/crc16.c`) in **memory-safe Rust**, then proves the port is correct
//! by running both implementations over a set of test vectors at init and
//! checking they produce *bit-identical* results.
//!
//! The C original walks a raw pointer with a separately-passed length:
//! ```c
//! u16 crc16(u16 crc, const u8 *p, size_t len)
//! {
//!     while (len--)
//!         crc = (crc >> 8) ^ crc16_table[(crc & 0xff) ^ *p++];
//!     return crc;
//! }
//! ```
//! The pointer/length split is exactly the shape that produces out-of-bounds
//! reads when a caller gets the length wrong. The Rust port below takes a
//! `&[u8]` slice instead: the length travels *with* the data, the iterator can
//! never read past the end, and there is no raw pointer arithmetic at all — the
//! whole class of bug is removed, while the result is provably the same.

use kernel::prelude::*;

module! {
    type: RustCrc16,
    name: "rust_crc16",
    authors: ["Linux-kernel Rust experiment"],
    description: "Memory-safe Rust rewrite of lib/crc/crc16.c, verified against the C original",
    license: "GPL",
}

// The kernel's exported C implementation: `u16 crc16(u16, const u8 *, size_t)`.
// EXPORT_SYMBOL'd in lib/crc/crc16.c, so a built-in Rust module can call it.
extern "C" {
    fn crc16(crc: u16, p: *const u8, len: usize) -> u16;
}

/// Safe Rust port of CRC-16 (reflected, polynomial 0xA001 — the same table the
/// C version precomputes). Operates on a slice: no length parameter to get
/// wrong, no out-of-bounds read possible.
fn crc16_rust(seed: u16, data: &[u8]) -> u16 {
    let mut crc = seed;
    for &byte in data {
        crc ^= byte as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xA001 } else { crc >> 1 };
        }
    }
    crc
}

struct RustCrc16;

impl kernel::Module for RustCrc16 {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("rust_crc16: verifying the Rust port against the C crc16()\n");

        let vectors: [&[u8]; 5] = [
            b"",
            b"A",
            b"123456789",
            b"The quick brown fox jumps over the lazy dog",
            &[0u8, 1, 2, 3, 4, 5, 255, 128, 64],
        ];

        let mut all_ok = true;
        for v in vectors {
            let rust = crc16_rust(0, v);
            // SAFETY: `crc16` is the kernel's exported C function; we pass the
            // pointer and length of a live slice, which is always valid.
            let c = unsafe { crc16(0, v.as_ptr(), v.len()) };
            let ok = rust == c;
            all_ok &= ok;
            pr_info!(
                "rust_crc16: len={:>2}  rust=0x{:04x}  C=0x{:04x}  {}\n",
                v.len(),
                rust,
                c,
                if ok { "match" } else { "MISMATCH" }
            );
        }

        pr_info!(
            "rust_crc16: overall {} — the safe Rust port is {} to the C original\n",
            if all_ok { "PASS" } else { "FAIL" },
            if all_ok { "bit-identical" } else { "NOT identical" }
        );

        Ok(RustCrc16)
    }
}
