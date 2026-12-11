//! The random number generators: the port of doomgeneric's `m_random.c`
//! (`M_Random`, `P_Random`, `M_ClearRandom`) over the shared 256-byte
//! table in [`crate::rndtable`].

#![allow(dead_code)]

use crate::rndtable::RNDTABLE;

/// The two indices of `m_random.c` (`rndindex`, `prndindex`).
#[derive(Default, Clone, Copy)]
pub struct Rnd {
    pub rndindex: i32,
    pub prndindex: i32,
}

impl Rnd {
    pub fn new() -> Rnd {
        Rnd::default()
    }

    /// `M_ClearRandom`: both indices back to 0.
    pub fn clear(&mut self) {
        self.rndindex = 0;
        self.prndindex = 0;
    }

    /// `P_Random`: "Which one is deterministic?" — advances its own
    /// index and returns the table byte there.
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex as usize] as i32
    }

    /// `M_Random`: the other generator, same table.
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex as usize] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generators_step_the_table() {
        let mut r = Rnd::new();
        // First call advances index 0 to 1: rndtable[1] == 8.
        assert_eq!(r.m_random(), 8);
        assert_eq!(r.p_random(), 8);
        assert_eq!(r.m_random(), 109);
        // Indices wrap at 256.
        r.clear();
        for i in 0..255 {
            let _ = r.p_random();
            assert_eq!(r.prndindex, i + 1);
        }
        assert_eq!(r.p_random(), RNDTABLE[0] as i32);
        assert_eq!(r.prndindex, 0);
        // M_ClearRandom resets both.
        r.clear();
        assert_eq!((r.rndindex, r.prndindex), (0, 0));
    }
}