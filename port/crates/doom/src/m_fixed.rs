//! Fixed-point maths: the port of doomgeneric's `m_fixed.c`
//! (`FixedMul`, `FixedDiv`).
//!
//! The reference is built with `gcc -O2 -fwrapv`, so every signed
//! overflow wraps; the port uses Rust's wrapping operations and the
//! truncating casts where the C truncates. `fixed_t` is `int`.
#![allow(dead_code)]

/// `FRACBITS` of `m_fixed.h`.
pub const FRACBITS: u32 = 16;

/// `FixedMul`: `((int64_t) a * (int64_t) b) >> FRACBITS`, then the
/// 64-bit result is truncated back to `fixed_t` (as the C cast does).
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    let p = (a as i64).wrapping_mul(b as i64);
    (p >> FRACBITS as i64) as i32
}

/// `FixedDiv` (the C version): overflow clamp when `abs(a) >> 14`
/// reaches `abs(b)`, else the 64-bit quotient truncated to `fixed_t`.
///
/// With `b == 0` the C division would trap, but the clamp branch is
/// taken for every `a` whose `abs(a) >> 14` is not negative; the guard
/// below keeps the port total and matches that branch's answer.
pub fn fixed_div(a: i32, b: i32) -> i32 {
    let aa = a.wrapping_abs();
    let bb = b.wrapping_abs();
    if (aa >> 14) >= bb {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    if b == 0 {
        // Only reachable for a == i32::MIN in C (which traps there);
        // answer as the sign branch above would.
        return if a < 0 { i32::MIN } else { i32::MAX };
    }
    let result = ((a as i64) << 16) / (b as i64);
    result as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_mul_matches_c() {
        // 1.0 * 1.0
        assert_eq!(fixed_mul(0x10000, 0x10000), 0x10000);
        // Half of 1.0.
        assert_eq!(fixed_mul(0x8000, 0x10000), 0x8000);
        // Negative.
        assert_eq!(fixed_mul(-0x10000, 0x10000), -0x10000);
        assert_eq!(fixed_mul(-0x10000, -0x10000), 0x10000);
        // Overflow: the 64-bit product is shifted, then truncated to 32.
        assert_eq!(fixed_mul(0x7FFFFFFF, 0x7FFFFFFF), (((0x7FFFFFFFi64 * 0x7FFFFFFFi64) >> 16) as i32));
        // Zero.
        assert_eq!(fixed_mul(0, 0x7FFFFFFF), 0);
    }

    #[test]
    fn fixed_div_matches_c() {
        assert_eq!(fixed_div(0x10000, 0x10000), 0x10000);
        assert_eq!(fixed_div(0x20000, 0x10000), 0x20000);
        assert_eq!(fixed_div(-0x20000, 0x10000), -0x20000);
        assert_eq!(fixed_div(0x10000, -0x20000), -0x8000);
        // (1 << 16) / 0x10000 == 1: the 64-bit numerator is scaled first.
        assert_eq!(fixed_div(1, 0x10000), 1);
        assert_eq!(fixed_div(-1, 0x10000), -1);
        // Truncation towards zero below one unit.
        assert_eq!(fixed_div(1, 0x20000), 0);
        // Overflow clamp: (a^b) < 0 (signs differ) picks INT_MIN.
        assert_eq!(fixed_div(0x40000000, 1), i32::MAX);
        assert_eq!(fixed_div(-0x40000000, 1), i32::MIN);
        assert_eq!(fixed_div(0x40000000, -1), i32::MIN);
        assert_eq!(fixed_div(-0x40000000, -1), i32::MAX);
        // Division by zero takes the clamp branch in C.
        assert_eq!(fixed_div(5, 0), i32::MAX);
        assert_eq!(fixed_div(-5, 0), i32::MIN);
        // abs(INT_MIN) stays negative under -fwrapv, so the clamp is
        // not taken and the 64-bit path runs.
        assert_eq!(fixed_div(i32::MIN, 3), (((i32::MIN as i64) << 16) / 3) as i32);
    }
}