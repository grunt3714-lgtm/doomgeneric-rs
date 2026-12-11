//! Trigonometry tables and angles: tables.c / tables.h.

pub use crate::tables_data::{FINESINE, FINETANGENT, RNDTABLE, TANTOANGLE};

/// Binary angle: the full circle is 2^32.
pub type Angle = u32;

pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = FINEANGLES - 1;
/// From an `Angle` to a fine-table index.
pub const ANGLETOFINESHIFT: u32 = 19;

pub const ANG45: Angle = 0x2000_0000;
pub const ANG90: Angle = 0x4000_0000;
pub const ANG180: Angle = 0x8000_0000;
pub const ANG270: Angle = 0xc000_0000;

pub const SLOPERANGE: u32 = 2048;
pub const SLOPEBITS: i32 = 11;
pub const DBITS: i32 = crate::fixed::FRACBITS - SLOPEBITS;

/// `SlopeDiv`: an index into `tantoangle` for num/den, at most SLOPERANGE.
pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        SLOPERANGE
    } else {
        // num << 3 keeps only the low 32 bits, as in C.
        let ans = (num << 3) / (den >> 8);
        if ans <= SLOPERANGE {
            ans
        } else {
            SLOPERANGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables() {
        assert_eq!(FINESINE[0], 25);
        assert_eq!(FINESINE[10239], 65535);
        assert_eq!(FINETANGENT[0], -170910304);
        assert_eq!(FINETANGENT[4095], 170910304);
        assert_eq!(TANTOANGLE[0], 0);
        assert_eq!(TANTOANGLE[2048], 536870912);
        assert_eq!(RNDTABLE[1], 8);
    }

    #[test]
    fn slopes() {
        assert_eq!(slope_div(5, 511), SLOPERANGE);
        assert_eq!(slope_div(1 << 20, 1 << 20), SLOPERANGE);
        assert_eq!(slope_div(1 << 19, 1 << 20), 1024);
        // num << 3 wraps in 32 bits.
        assert_eq!(slope_div(0x2000_0001, 1 << 20), 0);
    }
}