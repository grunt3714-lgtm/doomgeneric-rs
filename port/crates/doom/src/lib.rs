//! The Doom engine, ported from doomgeneric (ref/doomgeneric).
//!
//! Safe Rust only, no dependencies outside this workspace, no C.
//! The engine talks to the outside world only through [`Platform`],
//! the Rust form of doomgeneric's `DG_*` functions plus its sound and
//! music modules (see ref/HARNESS.md).
#![forbid(unsafe_code)]

pub mod m_fixed;
pub mod m_random;
pub mod r_angle;
pub mod rndtable;
pub mod tables;
pub mod tables_slope;

/// Width and height of the frame buffer, as doomgeneric's defaults.
pub const RESX: usize = 640;
pub const RESY: usize = 400;

/// What the engine needs from the machine it runs on.
/// The headless test runner and the playable app each implement it.
pub trait Platform {
    /// `DG_DrawFrame`: `pixels` is RESX*RESY 0x00RRGGBB values.
    fn draw_frame(&mut self, pixels: &[u32]);
    /// `DG_SleepMs`.
    fn sleep_ms(&mut self, ms: u32);
    /// `DG_GetTicksMs`.
    fn ticks_ms(&mut self) -> u32;
    /// `DG_GetKey`: the next key event, `(pressed, doom key code)`.
    fn get_key(&mut self) -> Option<(bool, u8)>;
    /// `DG_SetWindowTitle`.
    fn set_window_title(&mut self, title: &str);
}
