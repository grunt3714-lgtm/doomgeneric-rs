//! `R_PointToAngle2` (r_main.c) and `P_AproxDistance` (p_maputl.c).
//!
//! The reference is built with `-fwrapv`: the `fixed_t` subtractions and
//! negations below wrap, the `angle_t` results are 32-bit unsigned and
//! wrap too. `fixed_t` is `int`, `angle_t` is `unsigned`.
#![allow(dead_code)]

use crate::tables::TANTOANGLE;
use crate::tables_slope::slope_div;

/// Angle constants of `tables.h`.
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xc000_0000;

/// `R_PointToAngle2(x1, y1, x2, y2)`: the angle from `(x1, y1)` to
/// `(x2, y2)`. The C sets the `viewx`/`viewy` globals and calls
/// `R_PointToAngle`; here the view is a local.
pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    // R_PointToAngle(x2, y2) with viewx = x1, viewy = y1.
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);

    if x == 0 && y == 0 {
        return 0;
    }

    if x >= 0 {
        // x >= 0
        if y >= 0 {
            // y >= 0
            if x > y {
                // octant 0
                return TANTOANGLE[slope_div(y as u32, x as u32) as usize];
            } else {
                // octant 1
                return ANG90
                    .wrapping_sub(1)
                    .wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize]);
            }
        } else {
            // y < 0
            y = y.wrapping_neg();

            if x > y {
                // octant 8
                return TANTOANGLE[slope_div(y as u32, x as u32) as usize].wrapping_neg();
            } else {
                // octant 7
                return ANG270.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32) as usize]);
            }
        }
    } else {
        // x < 0
        x = x.wrapping_neg();

        if y >= 0 {
            // y >= 0
            if x > y {
                // octant 3
                return ANG180
                    .wrapping_sub(1)
                    .wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32) as usize]);
            } else {
                // octant 2
                return ANG90.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32) as usize]);
            }
        } else {
            // y < 0
            y = y.wrapping_neg();

            if x > y {
                // octant 4
                return ANG180.wrapping_add(TANTOANGLE[slope_div(y as u32, x as u32) as usize]);
            } else {
                // octant 5
                return ANG270
                    .wrapping_sub(1)
                    .wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize]);
            }
        }
    }
}

/// `P_AproxDistance(dx, dy)`: an estimation of distance. `abs` of
/// `i32::MIN` stays negative under `-fwrapv`, as in the reference.
pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_to_angle2_cardinals() {
        // Same point: 0.
        assert_eq!(point_to_angle2(5, 5, 5, 5), 0);
        // (5, 5) from the origin: x == y, octant 1, SlopeDiv(5, 5) = 2048
        // (den < 512) -> ANG90 - 1 - tantoangle[2048], i.e. 45 degrees.
        assert_eq!(
            point_to_angle2(0, 0, 5, 5),
            ANG90.wrapping_sub(1).wrapping_sub(crate::tables::TANTOANGLE[2048])
        );
        // Due east: octant 0, SlopeDiv(0, x) = 0 -> tantoangle[0] = 0.
        assert_eq!(point_to_angle2(0, 0, 0x10000, 0), 0);
        // Due north (y up in the fixed-point frame): octant 1,
        // SlopeDiv(x=0, y) = 0 -> ANG90 - 1.
        assert_eq!(point_to_angle2(0, 0, 0, 0x10000), ANG90.wrapping_sub(1));
        // Due west: octant 3 -> ANG180 - 1 - tantoangle[SlopeDiv(0, x)] = ANG180 - 1.
        assert_eq!(point_to_angle2(0, 0, -0x10000, 0), ANG180.wrapping_sub(1));
        // Due south: x = 0 >= 0, y < 0 -> octant 7:
        // ANG270 + tantoangle[SlopeDiv(0, 0x10000)] = ANG270.
        assert_eq!(point_to_angle2(0, 0, 0, -0x10000), ANG270);
    }

    #[test]
    fn point_to_angle2_wraps_like_c() {
        // x2 - x1 overflows i32: under -fwrapv it wraps.
        let got = point_to_angle2(0x4000_0000, 0, -0x4000_0000, 0);
        let x = (-0x4000_0000i32).wrapping_sub(0x4000_0000); // == 0? no: -2^30 - 2^30 = -2^31
        assert_eq!(x, i32::MIN);
        // x = i32::MIN < 0 -> else branch, y = 0 >= 0, x = -x wraps to
        // i32::MIN (still < 0), x > y false -> octant 2:
        // ANG90 + tantoangle[SlopeDiv(MIN, 0)] = ANG90 + tantoangle[2048].
        let expect = ANG90.wrapping_add(TANTOANGLE[slope_div(i32::MIN as u32, 0) as usize]);
        assert_eq!(got, expect);
    }

    #[test]
    fn aprox_distance_matches_c() {
        assert_eq!(aprox_distance(0, 0), 0);
        assert_eq!(aprox_distance(3, 4), 3 + 4 - 1);
        assert_eq!(aprox_distance(4, 3), 3 + 4 - 1);
        assert_eq!(aprox_distance(-3, -4), 3 + 4 - 1);
        assert_eq!(aprox_distance(0x10000, -0x20000), 0x10000 + 0x20000 - 0x8000);
        // abs(INT_MIN) stays negative under -fwrapv, then dx < dy holds
        // and the sum wraps.
        assert_eq!(
            aprox_distance(i32::MIN, 1),
            (i32::MIN.wrapping_abs())
                .wrapping_add(1)
                .wrapping_sub((i32::MIN.wrapping_abs()) >> 1)
        );
    }
}