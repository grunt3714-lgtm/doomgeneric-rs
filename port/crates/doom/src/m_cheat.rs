//! `m_cheat.c` / `m_cheat.h` — cheat sequence checking.
//!
//! The C keeps one `cheatseq_t` per cheat as a file-scope global
//! (`st_stuff.c`); the port stores them together in a [`CheatBank`] that
//! lives on the [`Engine`][crate::engine::Engine], so the match state
//! (how much of each sequence has been typed so far) persists across
//! calls exactly like the globals do.

/// `MAX_CHEAT_PARAMS` (m_cheat.h): the parameter buffer size.
pub const MAX_CHEAT_PARAMS: usize = 5;

/// `cheatseq_t` (m_cheat.h): one cheat sequence plus its match state.
#[derive(Clone)]
pub struct Cheatseq {
    /// `sequence` — the characters to match. The C NUL-terminates and uses
    /// `strlen`, so the effective length is `sequence.len()` (no NUL here).
    pub sequence: &'static [u8],
    /// `sequence_len` — the `CHEAT` macro stores `sizeof(value) - 1`, which
    /// equals `strlen(value)`. Kept as a separate field for fidelity.
    pub sequence_len: usize,
    /// `parameter_chars` — how many parameter characters follow the sequence.
    pub parameter_chars: i32,
    /// `chars_read` — how many sequence characters have matched so far.
    pub chars_read: usize,
    /// `param_chars_read` — how many parameter characters have been read.
    pub param_chars_read: i32,
    /// `parameter_buf` — the captured parameter characters.
    pub parameter_buf: [u8; MAX_CHEAT_PARAMS],
}

impl Cheatseq {
    /// `CHEAT(value, parameters)` (m_cheat.h): `{ value, sizeof(value) - 1,
    /// parameters, 0, 0, "" }`. `sizeof(value) - 1 == strlen(value)`.
    pub const fn new(value: &'static str, parameters: i32) -> Self {
        Cheatseq {
            sequence: value.as_bytes(),
            sequence_len: value.len(),
            parameter_chars: parameters,
            chars_read: 0,
            param_chars_read: 0,
            parameter_buf: [0; MAX_CHEAT_PARAMS],
        }
    }

    /// `cht_CheckCheat` (m_cheat.c:34). `key` is the typed character
    /// (`ev->data2`, truncated to `char` in C — comparing as `u8` is
    /// equivalent because every sequence is ASCII). Returns `true` once the
    /// sequence and all of its parameters have matched; the buffers reset at
    /// that point.
    pub fn check(&mut self, key: i32) -> bool {
        let key = key as u8;
        // "if we make a short sequence on a cheat with parameters, this will
        // not work in vanilla doom. behave the same." Since `sequence_len`
        // is `strlen`, `sequence.len() < sequence_len` is never true here —
        // the guard is dead code in both the C and the port.
        if self.parameter_chars > 0 && self.sequence.len() < self.sequence_len {
            return false;
        }

        if self.chars_read < self.sequence.len() {
            // still reading characters from the cheat code and verifying;
            // reset back to the beginning if a key is wrong.
            if key == self.sequence[self.chars_read] {
                self.chars_read += 1;
            } else {
                self.chars_read = 0;
            }
            self.param_chars_read = 0;
        } else if (self.param_chars_read as usize) < self.parameter_chars as usize {
            // past the end of the sequence: collect parameters now.
            self.parameter_buf[self.param_chars_read as usize] = key;
            self.param_chars_read += 1;
        }

        if self.chars_read >= self.sequence.len()
            && self.param_chars_read as usize >= self.parameter_chars as usize
        {
            self.chars_read = 0;
            self.param_chars_read = 0;
            return true;
        }

        false
    }

    /// `cht_GetParam` (m_cheat.c:70): copy `parameter_chars` bytes out of
    /// the parameter buffer (the C `memcpy`s into the caller's buffer).
    pub fn get_param(&self, buf: &mut [u8]) {
        let n = (self.parameter_chars as usize)
            .min(buf.len())
            .min(MAX_CHEAT_PARAMS);
        buf[..n].copy_from_slice(&self.parameter_buf[..n]);
    }
}

/// The cheat sequences declared by `st_stuff.c` (lines 388-408), in the same
/// order and with the same `parameter_chars` values.
#[derive(Clone)]
pub struct CheatBank {
    /// `cheat_mus` = CHEAT("idmus", 2)
    pub mus: Cheatseq,
    /// `cheat_god` = CHEAT("iddqd", 0)
    pub god: Cheatseq,
    /// `cheat_ammo` = CHEAT("idkfa", 0)
    pub ammo: Cheatseq,
    /// `cheat_ammonokey` = CHEAT("idfa", 0)
    pub ammokey: Cheatseq,
    /// `cheat_noclip` = CHEAT("idspispopd", 0)
    pub noclip: Cheatseq,
    /// `cheat_commercial_noclip` = CHEAT("idclip", 0)
    pub commercial_noclip: Cheatseq,
    /// `cheat_powerup[7]` = idbeholdv/s/i/r/a/l + the "idbehold" menu entry.
    pub powerup: [Cheatseq; 7],
    /// `cheat_choppers` = CHEAT("idchoppers", 0)
    pub choppers: Cheatseq,
    /// `cheat_clev` = CHEAT("idclev", 2)
    pub clev: Cheatseq,
    /// `cheat_mypos` = CHEAT("idmypos", 0)
    pub mypos: Cheatseq,
    /// `cheat_amap` = CHEAT("iddt", 0) — declared in am_map.c:266, not
    /// st_stuff.c, but checked from AM_Responder like the others.
    pub amap: Cheatseq,
}

impl CheatBank {
    /// The same initial state as the C globals: every sequence unread, every
    /// parameter buffer zeroed.
    pub fn new() -> Self {
        CheatBank {
            mus: Cheatseq::new("idmus", 2),
            god: Cheatseq::new("iddqd", 0),
            ammo: Cheatseq::new("idkfa", 0),
            ammokey: Cheatseq::new("idfa", 0),
            noclip: Cheatseq::new("idspispopd", 0),
            commercial_noclip: Cheatseq::new("idclip", 0),
            powerup: [
                Cheatseq::new("idbeholdv", 0),
                Cheatseq::new("idbeholds", 0),
                Cheatseq::new("idbeholdi", 0),
                Cheatseq::new("idbeholdr", 0),
                Cheatseq::new("idbeholda", 0),
                Cheatseq::new("idbeholdl", 0),
                Cheatseq::new("idbehold", 0),
            ],
            choppers: Cheatseq::new("idchoppers", 0),
            clev: Cheatseq::new("idclev", 2),
            mypos: Cheatseq::new("idmypos", 0),
            amap: Cheatseq::new("iddt", 0),
        }
    }
}

impl Default for CheatBank {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `cheat_amap` = CHEAT("iddt", 0) (am_map.c:266): matches after
    /// i-d-d-t, resets, and is unaffected by the other sequences' state.
    #[test]
    fn amap_sequence_matches_iddt() {
        let bank = CheatBank::new();
        let mut amap = bank.amap.clone();
        assert!(!amap.check(b'i' as i32));
        assert!(!amap.check(b'd' as i32));
        assert!(!amap.check(b'd' as i32));
        assert!(amap.check(b't' as i32));
        // matched: buffer reset, so a repeated final char does not match
        assert!(!amap.check(b't' as i32));
        // a wrong key mid-sequence restarts the match; `check` returns true
        // only on the final character
        assert!(!amap.check(b'i' as i32));
        assert!(!amap.check(b'd' as i32));
        assert!(!amap.check(b'x' as i32)); // wrong → reset
        assert!(!amap.check(b'i' as i32));
        assert!(!amap.check(b'd' as i32));
        assert!(!amap.check(b'd' as i32));
        assert!(amap.check(b't' as i32));
        // the sequence lives in its own bank slot: iddqd is untouched
        let mut god = bank.god.clone();
        assert!(!god.check(b't' as i32));
    }
}