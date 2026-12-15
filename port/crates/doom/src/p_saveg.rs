//! `p_saveg.c` port: byte-exact savegame serialization.
//!
//! Reproduces the reference `.dsg` layout exactly, including the harness's
//! pointer normalisation (`wrap_p_saveg.c` redefines `intptr_t` as `_Bool`, so
//! every `saveg_writep` emits int32 `0`/`1` instead of an address) and the
//! little-endian byte order throughout.
//!
//! This module currently carries the byte primitives, the savegame header, the
//! ticcmd / pspdef / player records, the player archive, and the EOF marker.
//! The world, thinker and special archives — plus `G_DoSaveGame` /
//! `G_LoadGame` and demo recording — layer on the same [`SaveWriter`].

use crate::engine::Engine;
use crate::game::{PspDef, Player, TicCmd};
use crate::menu::SAVESTRINGSIZE;

/// `p_saveg.c:36` — appended after the last record.
pub const SAVEGAME_EOF: u8 = 0x1d;
/// `g_game.c:1545` — width of the version-string field in the header.
pub const VERSIONSIZE: usize = 16;

/// Little-endian writer mirroring `p_saveg.c`'s `saveg_write*` primitives.
#[derive(Default)]
pub struct SaveWriter {
    buf: Vec<u8>,
}

impl SaveWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    /// `saveg_write8`
    pub fn write8(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// `saveg_write16` — low byte first.
    pub fn write16(&mut self, v: i16) {
        self.buf.push((v & 0xff) as u8);
        self.buf.push(((v >> 8) & 0xff) as u8);
    }

    /// `saveg_write32` — low byte first.
    pub fn write32(&mut self, v: i32) {
        self.buf.push((v & 0xff) as u8);
        self.buf.push(((v >> 8) & 0xff) as u8);
        self.buf.push(((v >> 16) & 0xff) as u8);
        self.buf.push(((v >> 24) & 0xff) as u8);
    }

    /// `saveg_write_pad` — zero-fill up to the next 4-byte boundary.
    pub fn write_pad(&mut self) {
        let padding = (4 - (self.buf.len() & 3)) & 3;
        for _ in 0..padding {
            self.buf.push(0);
        }
    }

    /// `saveg_writep` — a pointer, normalised by the harness to `0` (NULL) or
    /// `1` (non-NULL) as an int32.
    pub fn writep(&mut self, present: bool) {
        self.write32(if present { 1 } else { 0 });
    }

    /// An enum value, serialised as a 32-bit integer (`saveg_write32`).
    pub fn write_enum(&mut self, v: i32) {
        self.write32(v);
    }
}

/// `saveg_write_ticcmd_t` (p_saveg.c:541).
///
/// Field order follows the C writer, not the struct layout: `consistancy` is a
/// `byte` in `ticcmd_t` (d_ticcmd.h:41) but is emitted as a 16-bit value
/// (`[val, 0]`), and it sits between `angleturn` and `chatchar` in the file.
pub fn write_ticcmd(w: &mut SaveWriter, cmd: &TicCmd) {
    w.write8(cmd.forwardmove as u8);
    w.write8(cmd.sidemove as u8);
    w.write16(cmd.angleturn);
    w.write16(cmd.consistancy as i16);
    w.write8(cmd.chatchar);
    w.write8(cmd.buttons);
}

/// `saveg_write_pspdef_t` (p_saveg.c:624). `state` is the `states`-relative
/// index; `None` (NULL) serialises as 0.
pub fn write_pspdef(w: &mut SaveWriter, psp: &PspDef) {
    w.write32(psp.state.map(|s| s as i32).unwrap_or(0));
    w.write32(psp.tics);
    w.write32(psp.sx);
    w.write32(psp.sy);
}

/// `saveg_write_player_t` (p_saveg.c:772), in the exact C field order.
///
/// `usedown` lives on [`Engine`] in the port (a single global flag, equal to
/// `player[console].usedown` for the single-player harness cases); `colormap`
/// and `didsecret` are player fields added for serialisation.
pub fn write_player(w: &mut SaveWriter, e: &Engine, p: &Player) {
    w.writep(p.mo.is_some());
    w.write_enum(p.playerstate);
    write_ticcmd(w, &p.cmd);
    w.write32(p.viewz);
    w.write32(p.viewheight);
    w.write32(p.deltaviewheight);
    w.write32(p.bob);
    w.write32(p.health);
    w.write32(p.armorpoints);
    w.write32(p.armortype);
    for &pw in &p.powers {
        w.write32(pw);
    }
    for &c in &p.cards {
        w.write32(c);
    }
    w.write32(p.backpack);
    for &f in &p.frags {
        w.write32(f);
    }
    w.write_enum(p.readyweapon);
    w.write_enum(p.pendingweapon);
    for &wo in &p.weaponowned {
        w.write32(wo);
    }
    for &a in &p.ammo {
        w.write32(a);
    }
    for &m in &p.maxammo {
        w.write32(m);
    }
    w.write32(p.attackdown as i32);
    w.write32(e.usedown as i32);
    w.write32(p.cheats);
    w.write32(p.refire);
    w.write32(p.killcount);
    w.write32(p.itemcount);
    w.write32(p.secretcount);
    w.writep(p.message.is_some());
    w.write32(p.damagecount);
    w.write32(p.bonuscount);
    w.writep(p.attacker.is_some());
    w.write32(p.extralight);
    w.write32(p.fixedcolormap);
    w.write32(p.colormap);
    for psp in &p.psprites {
        write_pspdef(w, psp);
    }
    w.write32(p.didsecret);
}

/// `P_ArchivePlayers` (p_saveg.c:1440): a 4-byte pad, then each in-game
/// player's record.
pub fn archive_players(w: &mut SaveWriter, e: &Engine) {
    for (i, &ingame) in e.playeringame.iter().enumerate() {
        if ingame {
            w.write_pad();
            if let Some(p) = e.players.get(i) {
                write_player(w, e, p);
            }
        }
    }
}

/// `P_WriteSaveGameHeader` (p_saveg.c:1347).
///
/// `description` is the savegame name; it is written up to the first NUL and
/// then zero-filled to [`SAVESTRINGSIZE`], exactly as the C does.
pub fn write_savegame_header(w: &mut SaveWriter, e: &Engine, description: &[u8]) {
    let mut i = 0;
    while i < description.len() && description[i] != 0 {
        w.write8(description[i]);
        i += 1;
    }
    while i < SAVESTRINGSIZE {
        w.write8(0);
        i += 1;
    }

    // "version %i", NUL-padded to VERSIONSIZE (M_snprintf semantics).
    let version = format!("version {}", e.g_vanilla_version_code());
    let mut name = [0u8; VERSIONSIZE];
    let vb = version.as_bytes();
    let n = vb.len().min(VERSIONSIZE - 1);
    name[..n].copy_from_slice(&vb[..n]);
    for &b in &name {
        w.write8(b);
    }

    w.write8(e.gameskill as u8);
    w.write8(e.gameepisode as u8);
    w.write8(e.gamemap as u8);
    for &ingame in &e.playeringame {
        w.write8(ingame as u8);
    }
    // leveltime: three bytes, most-significant first.
    w.write8(((e.leveltime >> 16) & 0xff) as u8);
    w.write8(((e.leveltime >> 8) & 0xff) as u8);
    w.write8((e.leveltime & 0xff) as u8);
}

/// `P_WriteSaveGameEOF` (p_saveg.c:1426).
pub fn write_savegame_eof(w: &mut SaveWriter) {
    w.write8(SAVEGAME_EOF);
}