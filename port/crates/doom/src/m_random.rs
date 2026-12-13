//! Random numbers (m_random.c): a fixed table walked by two indices.

const RNDTABLE: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66,
    74, 21, 211, 47, 80, 242, 154, 27, 205, 128, 161, 89, 77, 36,
    95, 110, 85, 48, 212, 140, 211, 249, 22, 79, 200, 50, 28, 188,
    52, 140, 202, 120, 68, 145, 62, 70, 184, 190, 91, 197, 152, 224,
    149, 104, 25, 178, 252, 182, 202, 182, 141, 197, 4, 81, 181, 242,
    145, 42, 39, 227, 156, 198, 225, 193, 219, 93, 122, 175, 249, 0,
    175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135, 2, 235,
    25, 92, 20, 145, 138, 77, 69, 166, 78, 176, 173, 212, 166, 113,
    94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75,
    136, 156, 11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196,
    135, 106, 63, 197, 195, 86, 96, 203, 113, 101, 170, 247, 181, 113,
    80, 250, 108, 7, 255, 237, 129, 226, 79, 107, 112, 166, 103, 241,
    24, 223, 239, 120, 198, 58, 60, 82, 128, 3, 184, 66, 143, 224,
    145, 224, 81, 206, 163, 45, 63, 90, 168, 114, 59, 33, 159, 95,
    28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14, 109, 226,
    71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36,
    17, 46, 52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106,
    197, 242, 98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187, 136,
    120, 163, 236, 249,
];

#[derive(Default, Clone, Copy)]
pub struct Random {
    pub rndindex: usize,
    pub prndindex: usize,
    /// task 1771 debug: non-wrapping P_Random call count (diagnostics only).
    pub total: i64,
    /// task 1771 debug: P_SpawnMobj lastlook call count.
    pub lastlook: i64,
    /// task 1771 debug: P_SpawnMapThing tics-randomization call count.
    pub ticsr: i64,
    /// task 1771 debug: leveltime mirror for the PRND trace (set at the top
    /// of p_ticker; stale outside tics, which is fine for the window gate).
    pub lt: i32,
}

/// `DOOM1771_PRNDLT=<lo>-<hi>` — the leveltime window for the per-call PRND
/// trace, mirroring the C harness's `CRTICFP_TRACE` + `CRTICFP_LT` pair.
fn prnd_trace_window() -> Option<(i32, i32)> {
    use std::sync::OnceLock;
    static W: OnceLock<Option<(i32, i32)>> = OnceLock::new();
    W.get_or_init(|| {
        let w = std::env::var("DOOM1771_PRNDLT").ok()?;
        let mut it = w.split('-');
        let lo: i32 = it.next()?.parse().ok()?;
        let hi: i32 = it.next()?.parse().ok()?;
        Some((lo, hi))
    })
    .as_ref()
    .copied()
}

impl Random {
    pub fn new() -> Self {
        Self::default()
    }

    /// `P_Random`: the playsim's generator.
    pub fn p_random(&mut self) -> i32 {
        if let Some((lo, hi)) = prnd_trace_window() {
            if self.lt >= lo && self.lt <= hi {
                eprintln!("PRND lt={} idx={}", self.lt, self.prndindex);
            }
        }
        self.prndindex = (self.prndindex + 1) & 0xff;
        self.total += 1;
        RNDTABLE[self.prndindex] as i32
    }

    /// `M_Random`: the menu/misc generator.
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }

    /// `M_ClearRandom`.
    pub fn clear(&mut self) {
        self.rndindex = 0;
        self.prndindex = 0;
    }
}
