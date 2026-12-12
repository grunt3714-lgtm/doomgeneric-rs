//! Fixed-point arithmetic (m_fixed.c), with wrapping semantics as -fwrapv.

pub type Fixed = i32;
pub const FRACBITS: u32 = 16;

pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> FRACBITS) as Fixed
}

pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as Fixed
    }
}
