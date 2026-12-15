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
use crate::game::{PspDef, Player, TicCmd, MAXPLAYERS};
use crate::menu::SAVESTRINGSIZE;

pub mod mobj;
pub mod specials;
pub mod world;

/// `p_saveg.c:36` — appended after the last record.
pub const SAVEGAME_EOF: u8 = 0x1d;
/// `g_game.c:76` — the cap `vanilla_savegame_limit` enforces on a save.
pub const SAVEGAMESIZE: usize = 0x2c000;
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

/// Little-endian reader mirroring `p_saveg.c`'s `saveg_read*` primitives.
///
/// Padding is computed from the running position exactly like the C's
/// `saveg_read_pad` (which uses `ftell`); reads past the end of the buffer
/// panic — a truncated savegame is a harness fault, and the reference
/// `I_Error`s on the same condition.
#[derive(Default)]
pub struct SaveReader {
    buf: Vec<u8>,
    pos: usize,
}

impl SaveReader {
    pub fn new(buf: Vec<u8>) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    /// `saveg_read8`
    pub fn read8(&mut self) -> u8 {
        let b = *self.buf.get(self.pos).expect("saveg_read8: past end of savegame");
        self.pos += 1;
        b
    }

    /// `saveg_read16` — low byte first.
    pub fn read16(&mut self) -> i16 {
        let lo = self.read8() as u16;
        let hi = self.read8() as u16;
        ((hi << 8) | lo) as i16
    }

    /// `saveg_read32` — low byte first.
    pub fn read32(&mut self) -> i32 {
        let b0 = self.read8() as u32;
        let b1 = self.read8() as u32;
        let b2 = self.read8() as u32;
        let b3 = self.read8() as u32;
        ((b3 << 24) | (b2 << 16) | (b1 << 8) | b0) as i32
    }

    /// An enum value, read as a 32-bit integer.
    pub fn read_enum(&mut self) -> i32 {
        self.read32()
    }

    /// `saveg_read_pad` — skip zero bytes up to the next 4-byte boundary.
    pub fn read_pad(&mut self) {
        let padding = (4 - (self.pos & 3)) & 3;
        self.pos += padding;
    }

    /// `saveg_readp` — a pointer word, normalised by the harness to 0/1.
    pub fn readp(&mut self) -> bool {
        self.read32() != 0
    }
}

/// `P_ReadSaveGameHeader`'s result (p_saveg.c:1379): the fields the C reader
/// assigns to globals before `G_InitNew` runs.
pub struct SaveHeader {
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub playeringame: [bool; MAXPLAYERS],
    pub leveltime: i32,
}

/// `P_ReadSaveGameHeader` (p_saveg.c:1379): skip the description, verify the
/// version string, then skill/episode/map, `playeringame[]` and the three
/// high-first `leveltime` bytes. `None` on a version mismatch — the caller
/// (mirroring g_game.c:1563) closes the file and returns silently.
pub fn read_savegame_header(r: &mut SaveReader, version_code: i32) -> Option<SaveHeader> {
    for _ in 0..SAVESTRINGSIZE {
        r.read8();
    }
    let mut vcheck = [0u8; VERSIONSIZE];
    for b in vcheck.iter_mut() {
        *b = r.read8();
    }
    // The writer NUL-pads "version %i" to VERSIONSIZE, so the C's strcmp
    // against a zeroed buffer is equivalent to comparing all 16 bytes.
    let expected = format!("version {}", version_code);
    let mut want = [0u8; VERSIONSIZE];
    let eb = expected.as_bytes();
    let n = eb.len().min(VERSIONSIZE - 1);
    want[..n].copy_from_slice(&eb[..n]);
    if vcheck != want {
        return None;
    }
    let skill = r.read8() as i32;
    let episode = r.read8() as i32;
    let map = r.read8() as i32;
    let mut playeringame = [false; MAXPLAYERS];
    for i in 0..MAXPLAYERS {
        playeringame[i] = r.read8() != 0;
    }
    let a = r.read8() as i32;
    let b = r.read8() as i32;
    let c = r.read8() as i32;
    let leveltime = (a << 16) + (b << 8) + c;
    Some(SaveHeader {
        skill,
        episode,
        map,
        playeringame,
        leveltime,
    })
}

/// `P_ReadSaveGameEOF` (p_saveg.c:1419): true only when the next byte is
/// [`SAVEGAME_EOF`]. An empty remainder reads as false — the C's `fgetc` at
/// EOF returns -1, which never equals the marker.
pub fn read_savegame_eof(r: &mut SaveReader) -> bool {
    if r.remaining() == 0 {
        return false;
    }
    r.read8() == SAVEGAME_EOF
}

/// `saveg_read_ticcmd_t` (p_saveg.c:557) — the inverse of [`write_ticcmd`],
/// including the 16-bit `consistancy`. The ref modifies the command in place,
/// so the four unsaved fields (`buttons2`, `inventory`, `lookfly`, `arti`)
/// keep whatever the player had; this fills an existing [`TicCmd`].
pub fn read_ticcmd(r: &mut SaveReader, cmd: &mut TicCmd) {
    cmd.forwardmove = r.read8() as i8;
    cmd.sidemove = r.read8() as i8;
    cmd.angleturn = r.read16();
    cmd.consistancy = r.read16() as u8;
    cmd.chatchar = r.read8();
    cmd.buttons = r.read8();
}

/// `saveg_read_pspdef_t` — the inverse of [`write_pspdef`]; a 0 state index
/// is NULL.
pub fn read_pspdef(r: &mut SaveReader) -> PspDef {
    let state = r.read32();
    PspDef {
        state: if state == 0 { None } else { Some(state as u16) },
        tics: r.read32(),
        sx: r.read32(),
        sy: r.read32(),
    }
}

/// `saveg_read_player_t` — the exact inverse of [`write_player`]: same order,
/// same widths. The three pointer words (`mo`, `message`, `attacker`) are
/// read and discarded here; [`unarchive_players_load`] applies the ref's
/// post-read NULLing (p_saveg.c:1470-1472), and `mo` is re-established by the
/// thinker archive. `usedown` lands on the [`Engine`] (the port's single
/// global flag, p_user.c's static).
pub fn read_player(r: &mut SaveReader, usedown: &mut bool, p: &mut Player) {
    let _mo = r.readp();
    p.playerstate = r.read_enum();
    read_ticcmd(r, &mut p.cmd);
    p.viewz = r.read32();
    p.viewheight = r.read32();
    p.deltaviewheight = r.read32();
    p.bob = r.read32();
    p.health = r.read32();
    p.armorpoints = r.read32();
    p.armortype = r.read32();
    for pw in p.powers.iter_mut() {
        *pw = r.read32();
    }
    for c in p.cards.iter_mut() {
        *c = r.read32();
    }
    p.backpack = r.read32();
    for f in p.frags.iter_mut() {
        *f = r.read32();
    }
    p.readyweapon = r.read_enum();
    p.pendingweapon = r.read_enum();
    for wo in p.weaponowned.iter_mut() {
        *wo = r.read32();
    }
    for a in p.ammo.iter_mut() {
        *a = r.read32();
    }
    for m in p.maxammo.iter_mut() {
        *m = r.read32();
    }
    p.attackdown = r.read32() != 0;
    *usedown = r.read32() != 0;
    p.cheats = r.read32();
    p.refire = r.read32();
    p.killcount = r.read32();
    p.itemcount = r.read32();
    p.secretcount = r.read32();
    let _message = r.readp();
    p.damagecount = r.read32();
    p.bonuscount = r.read32();
    let _attacker = r.readp();
    p.extralight = r.read32();
    p.fixedcolormap = r.read32();
    p.colormap = r.read32();
    for psp in p.psprites.iter_mut() {
        *psp = read_pspdef(r);
    }
    p.didsecret = r.read32();
}

/// `P_UnArchivePlayers` (p_saveg.c:1456): a 4-byte pad, then each in-game
/// player's record, then the ref's post-read NULLing — `mo` comes back with
/// the thinker archive, `message` and `attacker` are cleared here.
pub fn unarchive_players_load(r: &mut SaveReader, e: &mut Engine) {
    for i in 0..MAXPLAYERS {
        if !e.playeringame[i] {
            continue;
        }
        r.read_pad();
        if let Some(p) = e.players.get_mut(i) {
            read_player(r, &mut e.usedown, p);
            p.mo = None;
            p.message = None;
            p.attacker = None;
        }
    }
}