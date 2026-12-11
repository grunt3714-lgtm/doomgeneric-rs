//! `SlopeDiv` of doomgeneric's `tables.c`, plus spot checks of the
//! generated tables. `SlopeDiv` lives here so `tables.rs` can stay a
//! generated file.
#![allow(dead_code)]

/// `SLOPERANGE` of `tables.h`.
pub const SLOPERANGE: u32 = 2048;

/// `SlopeDiv(unsigned num, unsigned den)`: the slope of `num/den` as an
/// index into `tantoangle[]`, clamped to `SLOPERANGE`. Unsigned
/// arithmetic wraps as in C.
pub fn slope_div(num: u32, den: u32) -> i32 {
    if den < 512 {
        return SLOPERANGE as i32;
    }
    let ans = num.wrapping_shl(3) / (den >> 8);
    if ans <= SLOPERANGE {
        ans as i32
    } else {
        SLOPERANGE as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::{FINESINE, FINETANGENT, TANTOANGLE};

    #[test]
    fn tables_match_the_c_sources() {
        assert_eq!(FINESINE.len(), 10240);
        assert_eq!(FINETANGENT.len(), 4096);
        assert_eq!(TANTOANGLE.len(), 2049);
        assert_eq!(FINESINE[0], 25);
        assert_eq!(FINETANGENT[0], -170910304);
        assert_eq!(TANTOANGLE[0], 0);
        assert_eq!(TANTOANGLE[1], 333772);
    }

    #[test]
    fn slope_div_matches_c() {
        // den < 512: the whole range.
        assert_eq!(slope_div(123, 511), 2048);
        assert_eq!(slope_div(0, 0), 2048);
        // den == 512: den >> 8 == 2.
        assert_eq!(slope_div(100, 512), 100 * 8 / 2);
        // Clamped at SLOPERANGE: (0xFFFFFFFF << 3) wraps to 0xFFFFFFF8, / 2 > 2048.
        assert_eq!(slope_div(0xFFFF_FFFF, 512), 2048);
        // (512 << 3) / (512 >> 8) = 4096 / 2 = 2048.
        assert_eq!(slope_div(512, 512), 2048);
        // num << 3 wraps as unsigned: 0x20000000 << 3 == 0 (mod 2^32).
        assert_eq!(slope_div(0x2000_0000, 512), 0);
    }
}