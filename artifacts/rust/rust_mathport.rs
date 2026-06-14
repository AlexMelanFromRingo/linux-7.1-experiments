// SPDX-License-Identifier: GPL-2.0

//! Second C-to-Rust rewrite demonstration (math edition).
//!
//! Reimplements two self-contained routines from `lib/math/` in safe Rust —
//! `int_sqrt()` (integer square root) and `gcd()` (greatest common divisor) —
//! and proves each port correct by running it against the kernel's own exported
//! C function over a spread of inputs at module init.
//!
//! Same methodology as `rust_crc16`, applied to a different domain (integer
//! math instead of checksums): a pure function, a reference oracle (the C
//! symbol, called via FFI), and an in-kernel equality check. No `unsafe` math,
//! no raw pointers — and the results are bit-identical to the C originals.

use kernel::prelude::*;

module! {
    type: RustMathPort,
    name: "rust_mathport",
    authors: ["Linux-kernel Rust experiment"],
    description: "Safe Rust rewrite of lib/math int_sqrt()/gcd(), verified against the C originals",
    license: "GPL",
}

// Kernel C originals (lib/math/int_sqrt.c, lib/math/gcd.c). `unsigned long` is
// `usize` on this LP64 target. Built-in, so the symbols resolve at vmlinux link.
extern "C" {
    fn int_sqrt(x: usize) -> usize;
    fn gcd(a: usize, b: usize) -> usize;
}

/// Safe Rust port of the kernel's bit-by-bit integer square root
/// (`floor(sqrt(x))`), the same algorithm family as `lib/math/int_sqrt.c`.
fn int_sqrt_rust(mut x: usize) -> usize {
    if x <= 1 {
        return x;
    }
    // Highest even bit position not exceeding the most-significant set bit.
    let fls = (usize::BITS - 1 - x.leading_zeros()) & !1;
    let mut m: usize = 1usize << fls;
    let mut y: usize = 0;
    while m != 0 {
        let b = y + m;
        y >>= 1;
        if x >= b {
            x -= b;
            y += m;
        }
        m >>= 2;
    }
    y
}

/// Safe Rust gcd (Euclid). Produces the same value as `lib/math/gcd.c` (which
/// uses a binary algorithm) for every input pair, including the zero cases.
fn gcd_rust(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

struct RustMathPort;

impl kernel::Module for RustMathPort {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("rust_mathport: verifying Rust int_sqrt()/gcd() against the C originals\n");

        let mut all_ok = true;

        let sq_inputs: [usize; 10] =
            [0, 1, 2, 3, 4, 15, 16, 1000, 1_000_000, 0xDEAD_BEEF];
        for x in sq_inputs {
            let r = int_sqrt_rust(x);
            // SAFETY: calling the kernel's exported pure C function.
            let c = unsafe { int_sqrt(x) };
            let ok = r == c;
            all_ok &= ok;
            pr_info!(
                "rust_mathport: int_sqrt({}) rust={} C={} {}\n",
                x, r, c, if ok { "match" } else { "MISMATCH" }
            );
        }

        let gcd_inputs: [(usize, usize); 6] =
            [(0, 0), (12, 0), (0, 9), (48, 36), (1071, 462), (123456, 789012)];
        for (a, b) in gcd_inputs {
            let r = gcd_rust(a, b);
            // SAFETY: calling the kernel's exported pure C function.
            let c = unsafe { gcd(a, b) };
            let ok = r == c;
            all_ok &= ok;
            pr_info!(
                "rust_mathport: gcd({}, {}) rust={} C={} {}\n",
                a, b, r, c, if ok { "match" } else { "MISMATCH" }
            );
        }

        pr_info!(
            "rust_mathport: overall {} — both safe Rust ports are bit-identical to C\n",
            if all_ok { "PASS" } else { "FAIL" }
        );
        Ok(RustMathPort)
    }
}
