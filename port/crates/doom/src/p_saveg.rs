//! `p_saveg.c` plus `G_DoSaveGame` / `G_DoLoadGame` (g_game.c): save games.
//!
//! The file layout is the C's, byte for byte, including the harness
//! normalisation (`ref/harness/wrap_p_saveg.c`): every pointer field is
//! written as 1 (non-null) or 0 (null). The port keeps the thinker list as
//! a `Vec<Thinker>` with one flat struct per thinker, so each C structure
//! below is assembled from / scattered into those fields.
//!
//! Wall textures: the port stores sidedef textures as 8-byte names, while
//! the save file holds texture numbers (`R_TextureNumForName`). The number
//! is the index into TEXTURE1 followed by TEXTURE2; "-" and index 0 are the
//! "no texture" marker, exactly as in the C.

use crate::engine::Engine;
use crate::game::{
    Player, PspDef, Thinker, GA_NOTHING, GS_LEVEL, MAXPLAYERS, NUMAMMO, NUMCARDS, NUMPOWERS,
    NUMWEAPONS,
};
use crate::info::{NUMPSPRITES, STATES};
use crate::p_spec::{
    SPEC_CEILING, SPEC_DOOR, SPEC_FIREFLICKER, SPEC_FLOOR, SPEC_GLOW, SPEC_LIGHTFLASH, SPEC_PLAT,
    SPEC_STROBE,
};

const SAVEGAME_EOF: u8 = 0x1d;
const VERSIONSIZE: usize = 16;
const SAVESTRINGSIZE: usize = 24;
/// `SAVEGAMESIZE` (g_game.c:76).
const SAVEGAMESIZE: usize = 0x2c000;
/// `GGSAVED` (d_englsh.h).
const GGSAVED: &str = "game saved.";

// thinkerclass_t / specials_e
const TC_END: u8 = 0;
const TC_MOBJ: u8 = 1;
const TC_CEILING: u8 = 0;
const TC_DOOR: u8 = 1;
const TC_FLOOR: u8 = 2;
const TC_PLAT: u8 = 3;
const TC_FLASH: u8 = 4;
const TC_STROBE: u8 = 5;
const TC_GLOW: u8 = 6;
const TC_ENDSPECIALS: u8 = 7;

/// `PLAT_IN_STASIS` (p_spec.h plat status).
const PLAT_IN_STASIS: i32 = 3;

/// The output side of `save_stream`.
struct SaveW {
    buf: Vec<u8>,
}

impl SaveW {
    fn w8(&mut self, v: u8) {
        self.buf.push(v);
    }
    fn w16(&mut self, v: i16) {
        self.w8((v & 0xff) as u8);
        self.w8(((v >> 8) & 0xff) as u8);
    }
    fn w32(&mut self, v: i32) {
        self.w8((v & 0xff) as u8);
        self.w8(((v >> 8) & 0xff) as u8);
        self.w8(((v >> 16) & 0xff) as u8);
        self.w8(((v >> 24) & 0xff) as u8);
    }
    /// A pointer field: the harness writes 1 for non-null, 0 for null.
    fn wp(&mut self, nonnull: bool) {
        self.w32(nonnull as i32);
    }
    /// Pad to a 4-byte boundary.
    fn pad(&mut self) {
        let padding = (4 - (self.buf.len() & 3)) & 3;
        for _ in 0..padding {
            self.w8(0);
        }
    }
    /// `saveg_write_thinker_t`: prev, next (always linked in the circular
    /// list) and the function pointer.
    fn thinker(&mut self, function_nonnull: bool) {
        self.wp(true);
        self.wp(true);
        self.wp(function_nonnull);
    }
}

/// The input side of `save_stream`. Reads past the end return 0 and set
/// `error` (the C prints a message and returns an indeterminate byte).
struct SaveR {
    data: Vec<u8>,
    pos: usize,
    error: bool,
}

impl SaveR {
    fn r8(&mut self) -> u8 {
        match self.data.get(self.pos) {
            Some(&b) => {
                self.pos += 1;
                b
            }
            None => {
                self.error = true;
                0
            }
        }
    }
    fn r16(&mut self) -> i16 {
        let mut result = self.r8() as i32;
        result |= (self.r8() as i32) << 8;
        result as i16
    }
    fn r32(&mut self) -> i32 {
        let mut result = self.r8() as i32;
        result |= (self.r8() as i32) << 8;
        result |= (self.r8() as i32) << 16;
        result |= (self.r8() as i32) << 24;
        result
    }
    fn pad(&mut self) {
        let padding = (4 - (self.pos & 3)) & 3;
        for _ in 0..padding {
            self.r8();
        }
    }
}

/// `strncasecmp(a, b, 8) == 0` on two NUL-padded 8-byte names.
fn name_eq(a: &[u8; 8], b: &[u8; 8]) -> bool {
    for i in 0..8 {
        let (x, y) = (a[i].to_ascii_uppercase(), b[i].to_ascii_uppercase());
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
    }
    true
}

impl Engine {
    /// `P_TempSaveGameFile` (p_saveg.c:41).
    fn p_temp_save_game_file(&self) -> String {
        format!("{}temp.dsg", crate::menu::c_str(&self.savegamedir))
    }

    /// The names of the textures in `R_InitTextures` order (TEXTURE1, then
    /// TEXTURE2 if present): what the C's `textures[i]->name` holds.
    fn texture_names(&self) -> Vec<[u8; 8]> {
        let mut out = Vec::new();
        for lumpname in [&b"TEXTURE1"[..], &b"TEXTURE2"[..]] {
            let lump = self.wads.check_num_for_name(lumpname);
            if lump < 0 {
                continue;
            }
            let data = match self.wads.read_lump(lump as usize) {
                Ok(d) => d,
                Err(_) => continue,
            };
            if data.len() < 4 {
                continue;
            }
            let n = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
            for i in 0..n.max(0) as usize {
                let at = 4 + 4 * i;
                if at + 4 > data.len() {
                    break;
                }
                let off =
                    i32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
                let off = off as usize;
                let mut name = [0u8; 8];
                if off + 8 <= data.len() {
                    name.copy_from_slice(&data[off..off + 8]);
                }
                // M_StringCopy into char[9]: stop at the first NUL.
                if let Some(z) = name.iter().position(|&b| b == 0) {
                    for b in name.iter_mut().skip(z) {
                        *b = 0;
                    }
                }
                out.push(name);
            }
        }
        out
    }

    /// `R_TextureNumForName`: "-" is 0; else the first texture of that name.
    fn texture_num(&self, names: &[[u8; 8]], name: &[u8; 8]) -> i16 {
        if name[0] == b'-' {
            return 0;
        }
        for (i, n) in names.iter().enumerate() {
            if name_eq(n, name) {
                return i as i16;
            }
        }
        let shown: String = name.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
        self.i_error(&format!("R_TextureNumForName: {shown} not found"))
    }

    // ---------------------------------------------------------------
    // Writing
    // ---------------------------------------------------------------

    /// `P_WriteSaveGameHeader` (p_saveg.c:1001).
    fn p_write_save_game_header(&self, w: &mut SaveW, description: &[u8]) {
        let desc: Vec<u8> = description.iter().copied().take_while(|&b| b != 0).collect();
        for &b in &desc {
            w.w8(b);
        }
        for _ in desc.len()..SAVESTRINGSIZE {
            w.w8(0);
        }
        let mut name = [0u8; VERSIONSIZE];
        let v = format!("version {}", self.g_vanilla_version_code());
        for (i, b) in v.bytes().take(VERSIONSIZE - 1).enumerate() {
            name[i] = b;
        }
        for b in name {
            w.w8(b);
        }
        w.w8(self.gameskill as u8);
        w.w8(self.gameepisode as u8);
        w.w8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.w8(self.playeringame[i] as u8);
        }
        w.w8(((self.leveltime >> 16) & 0xff) as u8);
        w.w8(((self.leveltime >> 8) & 0xff) as u8);
        w.w8((self.leveltime & 0xff) as u8);
    }

    /// `saveg_write_player_t` (p_saveg.c:607).
    fn saveg_write_player(&self, w: &mut SaveW, p: &Player) {
        w.wp(p.mo.is_some());
        w.w32(p.playerstate);
        // ticcmd_t
        w.w8(p.cmd.forwardmove as u8);
        w.w8(p.cmd.sidemove as u8);
        w.w16(p.cmd.angleturn);
        w.w16(p.cmd.consistancy as i16);
        w.w8(p.cmd.chatchar);
        w.w8(p.cmd.buttons);
        w.w32(p.viewz);
        w.w32(p.viewheight);
        w.w32(p.deltaviewheight);
        w.w32(p.bob);
        w.w32(p.health);
        w.w32(p.armorpoints);
        w.w32(p.armortype);
        for i in 0..NUMPOWERS {
            w.w32(p.powers[i]);
        }
        for i in 0..NUMCARDS {
            w.w32(p.cards[i]);
        }
        w.w32(p.backpack);
        for i in 0..MAXPLAYERS {
            w.w32(p.frags[i]);
        }
        w.w32(p.readyweapon);
        w.w32(p.pendingweapon);
        for i in 0..NUMWEAPONS {
            w.w32(p.weaponowned[i]);
        }
        for i in 0..NUMAMMO {
            w.w32(p.ammo[i]);
        }
        for i in 0..NUMAMMO {
            w.w32(p.maxammo[i]);
        }
        w.w32(p.attackdown as i32);
        w.w32(self.usedown as i32);
        w.w32(p.cheats);
        w.w32(p.refire);
        w.w32(p.killcount);
        w.w32(p.itemcount);
        w.w32(p.secretcount);
        w.wp(p.message.is_some());
        w.w32(p.damagecount);
        w.w32(p.bonuscount);
        w.wp(p.attacker.is_some());
        w.w32(p.extralight);
        w.w32(p.fixedcolormap);
        w.w32(0); // colormap: never set by the engine
        for i in 0..NUMPSPRITES {
            let ps = &p.psprites[i];
            match ps.state {
                Some(s) => w.w32(s as i32),
                None => w.w32(0),
            }
            w.w32(ps.tics);
            w.w32(ps.sx);
            w.w32(ps.sy);
        }
        w.w32(p.didsecret);
    }

    /// `P_ArchivePlayers` (p_saveg.c:1105).
    fn p_archive_players(&self, w: &mut SaveW) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            self.saveg_write_player(w, &self.players[i]);
        }
    }

    /// `P_ArchiveWorld` (p_saveg.c:1147).
    fn p_archive_world(&self, w: &mut SaveW) {
        let names = self.texture_names();
        let lvl = match self.level.as_ref() {
            Some(l) => l,
            None => return,
        };
        for sec in &lvl.sectors {
            w.w16((sec.floorheight >> 16) as i16);
            w.w16((sec.ceilingheight >> 16) as i16);
            w.w16(sec.floorpic);
            w.w16(sec.ceilingpic);
            w.w16(sec.lightlevel);
            w.w16(sec.special);
            w.w16(sec.tag);
        }
        for li in &lvl.lines {
            w.w16(li.flags);
            w.w16(li.special);
            w.w16(li.tag);
            for j in 0..2 {
                if li.sidenum[j] == -1 {
                    continue;
                }
                let si = &lvl.sides[li.sidenum[j] as usize];
                w.w16((si.textureoffset >> 16) as i16);
                w.w16((si.rowoffset >> 16) as i16);
                w.w16(self.texture_num(&names, &si.toptexture));
                w.w16(self.texture_num(&names, &si.bottomtexture));
                w.w16(self.texture_num(&names, &si.midtexture));
            }
        }
    }

    /// `saveg_write_mobj_t` (p_saveg.c:420).
    fn saveg_write_mobj(&self, w: &mut SaveW, m: &Thinker) {
        w.thinker(true);
        w.w32(m.x);
        w.w32(m.y);
        w.w32(m.z);
        w.wp(m.snext.is_some());
        w.wp(m.sprev.is_some());
        w.w32(m.angle);
        let st = if m.state >= 0 { Some(&STATES[m.state as usize]) } else { None };
        w.w32(st.map_or(0, |s| s.sprite as i32));
        w.w32(st.map_or(0, |s| s.frame));
        w.wp(m.bnext.is_some());
        w.wp(m.bprev.is_some());
        w.wp(m.subsector.is_some());
        w.w32(m.floorz);
        w.w32(m.ceilingz);
        w.w32(m.radius);
        w.w32(m.height);
        w.w32(m.momx);
        w.w32(m.momy);
        w.w32(m.momz);
        w.w32(m.validcount);
        w.w32(m.type_);
        w.wp(true); // info
        w.w32(m.tics);
        w.w32(m.state);
        w.w32(m.flags);
        w.w32(m.health);
        w.w32(m.movedir);
        w.w32(m.movecount);
        w.wp(m.target.is_some());
        w.w32(m.reactiontime);
        w.w32(m.threshold);
        match m.player {
            Some(p) => w.w32(p as i32 + 1),
            None => w.w32(0),
        }
        w.w32(m.lastlook);
        for k in 0..5 {
            w.w16(m.spawnpoint[k] as i16);
        }
        w.wp(m.tracer.is_some());
    }

    /// `P_ArchiveThinkers` (p_saveg.c:1252).
    fn p_archive_thinkers(&self, w: &mut SaveW) {
        for th in &self.thinkers {
            if th.is_mobj {
                w.w8(TC_MOBJ);
                w.pad();
                self.saveg_write_mobj(w, th);
            }
        }
        w.w8(TC_END);
    }

    /// `P_ArchiveSpecials` (p_saveg.c:1331).
    fn p_archive_specials(&self, w: &mut SaveW) {
        for th in &self.thinkers {
            if th.is_mobj {
                continue;
            }
            let kind = match th.spec {
                Some(k) => k,
                None => continue,
            };
            let sec = |s: Option<usize>| s.unwrap_or(0) as i32;
            match kind {
                SPEC_CEILING => {
                    // direction 0 is the C's NULL function (EV_CeilingCrushStop);
                    // such a ceiling is still in activeceilings, so it is saved.
                    w.w8(TC_CEILING);
                    w.pad();
                    w.thinker(th.ceil_direction != 0);
                    w.w32(th.ceil_type);
                    w.w32(sec(th.ceil_sector));
                    w.w32(th.ceil_bottomheight);
                    w.w32(th.ceil_topheight);
                    w.w32(th.ceil_speed);
                    w.w32(th.ceil_crush as i32);
                    w.w32(th.ceil_direction);
                    w.w32(th.ceil_tag);
                    w.w32(th.ceil_olddirection);
                }
                SPEC_DOOR => {
                    w.w8(TC_DOOR);
                    w.pad();
                    w.thinker(true);
                    w.w32(th.door_type);
                    w.w32(sec(th.door_sector));
                    w.w32(th.door_topheight);
                    w.w32(th.door_speed);
                    w.w32(th.door_direction);
                    w.w32(th.door_topwait);
                    w.w32(th.door_topcountdown);
                }
                SPEC_FLOOR => {
                    w.w8(TC_FLOOR);
                    w.pad();
                    w.thinker(true);
                    w.w32(th.floor_type);
                    w.w32(th.floor_crush as i32);
                    w.w32(sec(th.floor_sector));
                    w.w32(th.floor_direction);
                    w.w32(th.floor_newspecial);
                    w.w16(th.floor_texture as i16);
                    w.w32(th.floor_destheight);
                    w.w32(th.floor_speed);
                }
                SPEC_PLAT => {
                    // A plat in stasis has a NULL function and is not in
                    // activeceilings: the C skips it.
                    if th.plat_status == PLAT_IN_STASIS {
                        continue;
                    }
                    w.w8(TC_PLAT);
                    w.pad();
                    w.thinker(true);
                    w.w32(sec(th.plat_sector));
                    w.w32(th.plat_speed);
                    w.w32(th.plat_low);
                    w.w32(th.plat_high);
                    w.w32(th.plat_wait);
                    w.w32(th.plat_count);
                    w.w32(th.plat_status);
                    w.w32(th.plat_oldstatus);
                    w.w32(th.plat_crush as i32);
                    w.w32(th.plat_tag);
                    w.w32(th.plat_type);
                }
                SPEC_LIGHTFLASH => {
                    w.w8(TC_FLASH);
                    w.pad();
                    w.thinker(true);
                    w.w32(sec(th.spec_sector));
                    w.w32(th.spec_count);
                    w.w32(th.spec_maxlight);
                    w.w32(th.spec_minlight);
                    w.w32(64); // maxtime (P_SpawnLightFlash)
                    w.w32(7); // mintime
                }
                SPEC_STROBE => {
                    w.w8(TC_STROBE);
                    w.pad();
                    w.thinker(true);
                    w.w32(sec(th.spec_sector));
                    w.w32(th.spec_count);
                    w.w32(th.spec_minlight);
                    w.w32(th.spec_maxlight);
                    w.w32(th.spec_darktime);
                    w.w32(th.spec_brighttime);
                }
                SPEC_GLOW => {
                    w.w8(TC_GLOW);
                    w.pad();
                    w.thinker(true);
                    w.w32(sec(th.spec_sector));
                    w.w32(th.spec_minlight);
                    w.w32(th.spec_maxlight);
                    w.w32(th.spec_direction);
                }
                // T_FireFlicker is not archived by the C either.
                SPEC_FIREFLICKER => {}
                _ => {}
            }
        }
        w.w8(TC_ENDSPECIALS);
    }

    /// `G_DoSaveGame` (g_game.c:1610).
    pub fn g_do_save_game(&mut self) {
        let temp = self.p_temp_save_game_file();
        let file = self.p_save_game_file(self.savegameslot);

        let mut w = SaveW { buf: Vec::new() };
        let desc = self.savedescription;
        self.p_write_save_game_header(&mut w, &desc);
        self.p_archive_players(&mut w);
        self.p_archive_world(&mut w);
        self.p_archive_thinkers(&mut w);
        self.p_archive_specials(&mut w);
        w.w8(SAVEGAME_EOF);

        if std::fs::write(&temp, &w.buf).is_err() {
            self.i_error(&format!(
                "Failed to open either '{temp}' or 'recovery.dsg' to write savegame."
            ));
        }

        // vanilla_savegame_limit is 1 by default.
        if w.buf.len() > SAVEGAMESIZE {
            self.i_error("Savegame buffer overrun");
        }

        let _ = std::fs::remove_file(&file);
        let _ = std::fs::rename(&temp, &file);

        self.gameaction = GA_NOTHING;
        self.savedescription = [0u8; 32];

        let cp = self.consoleplayer as usize;
        self.players[cp].message = Some(GGSAVED.to_string());
        // R_FillBackScreen: rendering only.
    }

    // ---------------------------------------------------------------
    // Reading
    // ---------------------------------------------------------------

    /// `P_ReadSaveGameHeader` (p_saveg.c:1041).
    fn p_read_save_game_header(&mut self, r: &mut SaveR) -> bool {
        for _ in 0..SAVESTRINGSIZE {
            r.r8();
        }
        let mut read_vcheck = [0u8; VERSIONSIZE];
        for b in read_vcheck.iter_mut() {
            *b = r.r8();
        }
        let mut vcheck = [0u8; VERSIONSIZE];
        let v = format!("version {}", self.g_vanilla_version_code());
        for (i, b) in v.bytes().take(VERSIONSIZE - 1).enumerate() {
            vcheck[i] = b;
        }
        // strcmp: compare up to the first NUL.
        let cut = |a: &[u8; VERSIONSIZE]| {
            a.iter().position(|&b| b == 0).unwrap_or(VERSIONSIZE)
        };
        if read_vcheck[..cut(&read_vcheck)] != vcheck[..cut(&vcheck)] {
            return false;
        }
        self.gameskill = r.r8() as i32;
        self.gameepisode = r.r8() as i32;
        self.gamemap = r.r8() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.r8() != 0;
        }
        let a = r.r8() as i32;
        let b = r.r8() as i32;
        let c = r.r8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        true
    }

    /// `saveg_read_player_t` (p_saveg.c:497) into `players[i]`.
    fn saveg_read_player(&mut self, r: &mut SaveR, i: usize) {
        let mut p = std::mem::take(&mut self.players[i]);
        r.r32(); // mo (set again when the mobj is read)
        p.playerstate = r.r32();
        p.cmd.forwardmove = r.r8() as i8;
        p.cmd.sidemove = r.r8() as i8;
        p.cmd.angleturn = r.r16();
        p.cmd.consistancy = r.r16() as u8;
        p.cmd.chatchar = r.r8();
        p.cmd.buttons = r.r8();
        p.viewz = r.r32();
        p.viewheight = r.r32();
        p.deltaviewheight = r.r32();
        p.bob = r.r32();
        p.health = r.r32();
        p.armorpoints = r.r32();
        p.armortype = r.r32();
        for k in 0..NUMPOWERS {
            p.powers[k] = r.r32();
        }
        for k in 0..NUMCARDS {
            p.cards[k] = r.r32();
        }
        p.backpack = r.r32();
        for k in 0..MAXPLAYERS {
            p.frags[k] = r.r32();
        }
        p.readyweapon = r.r32();
        p.pendingweapon = r.r32();
        for k in 0..NUMWEAPONS {
            p.weaponowned[k] = r.r32();
        }
        for k in 0..NUMAMMO {
            p.ammo[k] = r.r32();
        }
        for k in 0..NUMAMMO {
            p.maxammo[k] = r.r32();
        }
        p.attackdown = r.r32() != 0;
        let usedown = r.r32() != 0;
        if i == 0 {
            self.usedown = usedown;
        }
        p.cheats = r.r32();
        p.refire = r.r32();
        p.killcount = r.r32();
        p.itemcount = r.r32();
        p.secretcount = r.r32();
        r.r32(); // message
        p.damagecount = r.r32();
        p.bonuscount = r.r32();
        r.r32(); // attacker
        p.extralight = r.r32();
        p.fixedcolormap = r.r32();
        r.r32(); // colormap
        for k in 0..NUMPSPRITES {
            let state = r.r32();
            let tics = r.r32();
            let sx = r.r32();
            let sy = r.r32();
            p.psprites[k] = PspDef {
                state: if state > 0 { Some(state as u16) } else { None },
                tics,
                sx,
                sy,
            };
        }
        p.didsecret = r.r32();
        // will be set when unarc thinker
        p.mo = None;
        p.message = None;
        p.attacker = None;
        self.players[i] = p;
    }

    /// `P_UnArchivePlayers` (p_saveg.c:1126).
    fn p_unarchive_players(&mut self, r: &mut SaveR) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            self.saveg_read_player(r, i);
        }
    }

    /// `P_UnArchiveWorld` (p_saveg.c:1203).
    fn p_unarchive_world(&mut self, r: &mut SaveR) {
        let names = self.texture_names();
        let lvl = match self.level.as_mut() {
            Some(l) => l,
            None => return,
        };
        for sec in lvl.sectors.iter_mut() {
            sec.floorheight = (r.r16() as i32) << 16;
            sec.ceilingheight = (r.r16() as i32) << 16;
            sec.floorpic = r.r16();
            sec.ceilingpic = r.r16();
            sec.lightlevel = r.r16();
            sec.special = r.r16();
            sec.tag = r.r16();
            sec.specialdata = None;
            sec.soundtarget = None;
        }
        // "-" for number 0 (the C's "no texture"), else the texture's name.
        let name_of = |n: i16| -> [u8; 8] {
            if n <= 0 {
                let mut d = [0u8; 8];
                d[0] = b'-';
                d
            } else {
                names.get(n as usize).copied().unwrap_or([0u8; 8])
            }
        };
        for li in 0..lvl.lines.len() {
            lvl.lines[li].flags = r.r16();
            lvl.lines[li].special = r.r16();
            lvl.lines[li].tag = r.r16();
            for j in 0..2 {
                let sn = lvl.lines[li].sidenum[j];
                if sn == -1 {
                    continue;
                }
                let si = &mut lvl.sides[sn as usize];
                si.textureoffset = (r.r16() as i32) << 16;
                si.rowoffset = (r.r16() as i32) << 16;
                si.toptexture = name_of(r.r16());
                si.bottomtexture = name_of(r.r16());
                si.midtexture = name_of(r.r16());
            }
        }
    }

    /// `P_UnArchiveThinkers` (p_saveg.c:1279).
    fn p_unarchive_thinkers(&mut self, r: &mut SaveR) {
        // Remove all the current thinkers (mobjs go through P_RemoveMobj;
        // everything else is freed), then P_InitThinkers.
        for i in 0..self.thinkers.len() {
            if self.thinkers[i].is_mobj {
                self.p_remove_mobj(i as u32);
            }
        }
        self.thinkers.clear();
        for c in self.blocklinks.iter_mut() {
            *c = -1;
        }
        for c in self.sector_thinglist.iter_mut() {
            *c = -1;
        }
        // activeplats / activeceilings were reset by P_SpawnSpecials.
        for s in self.activeplats.iter_mut() {
            *s = None;
        }
        for s in self.activeceilings.iter_mut() {
            *s = None;
        }

        loop {
            let tclass = r.r8();
            match tclass {
                TC_END => return,
                TC_MOBJ => {
                    r.pad();
                    let mut m = Thinker::default();
                    m.is_mobj = true;
                    r.r32(); // thinker prev
                    r.r32(); // next
                    r.r32(); // function
                    m.x = r.r32();
                    m.y = r.r32();
                    m.z = r.r32();
                    r.r32(); // snext
                    r.r32(); // sprev
                    m.angle = r.r32();
                    r.r32(); // sprite
                    r.r32(); // frame
                    r.r32(); // bnext
                    r.r32(); // bprev
                    r.r32(); // subsector
                    m.floorz = r.r32();
                    m.ceilingz = r.r32();
                    m.radius = r.r32();
                    m.height = r.r32();
                    m.momx = r.r32();
                    m.momy = r.r32();
                    m.momz = r.r32();
                    m.validcount = r.r32();
                    m.type_ = r.r32();
                    r.r32(); // info
                    m.tics = r.r32();
                    m.state = r.r32();
                    m.flags = r.r32();
                    m.health = r.r32();
                    m.movedir = r.r32();
                    m.movecount = r.r32();
                    r.r32(); // target
                    m.reactiontime = r.r32();
                    m.threshold = r.r32();
                    let pl = r.r32();
                    m.lastlook = r.r32();
                    for k in 0..5 {
                        m.spawnpoint[k] = r.r16() as i32;
                    }
                    r.r32(); // tracer
                    m.target = None;
                    m.tracer = None;
                    m.snext = None;
                    m.sprev = None;
                    m.bnext = None;
                    m.bprev = None;
                    m.player = if pl > 0 { Some(pl as u32 - 1) } else { None };
                    let idx = self.thinkers.len() as u32;
                    if pl > 0 {
                        self.players[pl as usize - 1].mo = Some(idx as i32);
                    }
                    self.thinkers.push(m);
                    self.p_set_thing_position(idx);
                    let (floorz, ceilingz) = {
                        let lvl = self.level.as_ref().unwrap();
                        let ss = self.thinkers[idx as usize].subsector.unwrap() as usize;
                        let sec = lvl.subsectors[ss].sector.unwrap();
                        (lvl.sectors[sec].floorheight, lvl.sectors[sec].ceilingheight)
                    };
                    self.thinkers[idx as usize].floorz = floorz;
                    self.thinkers[idx as usize].ceilingz = ceilingz;
                }
                other => self.i_error(&format!("Unknown tclass {other} in savegame")),
            }
        }
    }

    /// Set `sectors[s].specialdata` to the thinker `idx`.
    fn set_specialdata(&mut self, s: usize, idx: u32) {
        if let Some(lvl) = self.level.as_mut() {
            if s < lvl.sectors.len() {
                lvl.sectors[s].specialdata = Some(idx);
            }
        }
    }

    /// `P_UnArchiveSpecials` (p_saveg.c:1470).
    fn p_unarchive_specials(&mut self, r: &mut SaveR) {
        loop {
            let tclass = r.r8();
            let mut t = Thinker::default();
            t.is_mobj = false;
            match tclass {
                TC_ENDSPECIALS => return,
                TC_CEILING => {
                    r.pad();
                    r.r32();
                    r.r32();
                    let function = r.r32();
                    t.ceil_type = r.r32();
                    let s = r.r32() as usize;
                    t.ceil_sector = Some(s);
                    t.ceil_bottomheight = r.r32();
                    t.ceil_topheight = r.r32();
                    t.ceil_speed = r.r32();
                    t.ceil_crush = r.r32() != 0;
                    t.ceil_direction = r.r32();
                    t.ceil_tag = r.r32();
                    t.ceil_olddirection = r.r32();
                    t.spec = Some(SPEC_CEILING);
                    let _ = function; // NULL function == direction 0 (stasis)
                    let idx = self.thinkers.len() as u32;
                    self.thinkers.push(t);
                    self.set_specialdata(s, idx);
                    self.p_add_active_ceiling(idx);
                }
                TC_DOOR => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    t.door_type = r.r32();
                    let s = r.r32() as usize;
                    t.door_sector = Some(s);
                    t.door_topheight = r.r32();
                    t.door_speed = r.r32();
                    t.door_direction = r.r32();
                    t.door_topwait = r.r32();
                    t.door_topcountdown = r.r32();
                    t.spec = Some(SPEC_DOOR);
                    let idx = self.thinkers.len() as u32;
                    self.thinkers.push(t);
                    self.set_specialdata(s, idx);
                }
                TC_FLOOR => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    t.floor_type = r.r32();
                    t.floor_crush = r.r32() != 0;
                    let s = r.r32() as usize;
                    t.floor_sector = Some(s);
                    t.floor_direction = r.r32();
                    t.floor_newspecial = r.r32();
                    t.floor_texture = r.r16() as i32;
                    t.floor_destheight = r.r32();
                    t.floor_speed = r.r32();
                    t.spec = Some(SPEC_FLOOR);
                    let idx = self.thinkers.len() as u32;
                    self.thinkers.push(t);
                    self.set_specialdata(s, idx);
                }
                TC_PLAT => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    let s = r.r32() as usize;
                    t.plat_sector = Some(s);
                    t.plat_speed = r.r32();
                    t.plat_low = r.r32();
                    t.plat_high = r.r32();
                    t.plat_wait = r.r32();
                    t.plat_count = r.r32();
                    t.plat_status = r.r32();
                    t.plat_oldstatus = r.r32();
                    t.plat_crush = r.r32() != 0;
                    t.plat_tag = r.r32();
                    t.plat_type = r.r32();
                    t.spec = Some(SPEC_PLAT);
                    let idx = self.thinkers.len() as u32;
                    self.thinkers.push(t);
                    self.set_specialdata(s, idx);
                    self.p_add_active_plat(idx);
                }
                TC_FLASH => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    t.spec_sector = Some(r.r32() as usize);
                    t.spec_count = r.r32();
                    t.spec_maxlight = r.r32();
                    t.spec_minlight = r.r32();
                    r.r32(); // maxtime
                    r.r32(); // mintime
                    t.spec = Some(SPEC_LIGHTFLASH);
                    self.thinkers.push(t);
                }
                TC_STROBE => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    t.spec_sector = Some(r.r32() as usize);
                    t.spec_count = r.r32();
                    t.spec_minlight = r.r32();
                    t.spec_maxlight = r.r32();
                    t.spec_darktime = r.r32();
                    t.spec_brighttime = r.r32();
                    t.spec = Some(SPEC_STROBE);
                    self.thinkers.push(t);
                }
                TC_GLOW => {
                    r.pad();
                    r.r32();
                    r.r32();
                    r.r32();
                    t.spec_sector = Some(r.r32() as usize);
                    t.spec_minlight = r.r32();
                    t.spec_maxlight = r.r32();
                    t.spec_direction = r.r32();
                    t.spec = Some(SPEC_GLOW);
                    self.thinkers.push(t);
                }
                other => self.i_error(&format!(
                    "P_UnarchiveSpecials:Unknown tclass {other} in savegame"
                )),
            }
        }
    }

    /// `G_DoLoadGame` (g_game.c:1548).
    pub fn g_do_load_game(&mut self) {
        self.gameaction = GA_NOTHING;

        let name = crate::menu::c_str(&self.savename);
        let data = match std::fs::read(&name) {
            Ok(d) => d,
            Err(_) => return,
        };
        let mut r = SaveR { data, pos: 0, error: false };

        if !self.p_read_save_game_header(&mut r) {
            return;
        }

        let savedleveltime = self.leveltime;

        // load a base level
        self.g_init_new(self.gameskill, self.gameepisode, self.gamemap);

        self.leveltime = savedleveltime;

        // dearchive all the modifications
        self.p_unarchive_players(&mut r);
        self.p_unarchive_world(&mut r);
        self.p_unarchive_thinkers(&mut r);
        self.p_unarchive_specials(&mut r);

        if r.r8() != SAVEGAME_EOF {
            self.i_error("Bad savegame");
        }

        self.sync_sector_state();

        if self.setsizeneeded {
            self.r_execute_set_view_size();
        }
        // R_FillBackScreen: rendering only.
        let _ = GS_LEVEL;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> SaveW {
        SaveW { buf: Vec::new() }
    }

    #[test]
    fn primitives_are_little_endian() {
        let mut s = w();
        s.w8(0xab);
        s.w16(-2);
        s.w32(0x0102_0304);
        s.w32(-1);
        assert_eq!(
            s.buf,
            [0xab, 0xfe, 0xff, 0x04, 0x03, 0x02, 0x01, 0xff, 0xff, 0xff, 0xff]
        );
    }

    #[test]
    fn pointers_are_one_or_zero() {
        let mut s = w();
        s.wp(true);
        s.wp(false);
        assert_eq!(s.buf, [1, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn thinker_is_prev_next_function() {
        let mut s = w();
        s.thinker(true);
        assert_eq!(s.buf, [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]);
        let mut s = w();
        s.thinker(false);
        assert_eq!(s.buf, [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn pad_aligns_to_four_from_stream_start() {
        for n in 0..8usize {
            let mut s = w();
            for _ in 0..n {
                s.w8(7);
            }
            s.pad();
            assert_eq!(s.buf.len() % 4, 0);
            assert_eq!(s.buf.len(), (n + 3) & !3);
            assert!(s.buf[n..].iter().all(|&b| b == 0));
        }
    }

    #[test]
    fn reader_round_trips_and_flags_overrun() {
        let mut s = w();
        s.w8(0xfe);
        s.w16(-12345);
        s.w32(i32::MIN + 7);
        s.pad();
        let len = s.buf.len();
        let mut r = SaveR { data: s.buf, pos: 0, error: false };
        assert_eq!(r.r8(), 0xfe);
        assert_eq!(r.r16(), -12345);
        assert_eq!(r.r32(), i32::MIN + 7);
        r.pad();
        assert_eq!(r.pos, len);
        assert!(!r.error);
        assert_eq!(r.r8(), 0);
        assert!(r.error);
    }

    #[test]
    fn format_constants_match_c() {
        assert_eq!(SAVEGAME_EOF, 0x1d);
        assert_eq!(VERSIONSIZE, 16);
        assert_eq!(SAVESTRINGSIZE, 24);
        assert_eq!(SAVEGAMESIZE, 0x2c000);
    }

    #[test]
    fn names_compare_case_insensitively_to_nul() {
        assert!(name_eq(b"STARTAN2", b"startan2"));
        assert!(name_eq(b"DOOR\0\0\0\0", b"door\0xyz"));
        assert!(!name_eq(b"DOOR1\0\0\0", b"DOOR2\0\0\0"));
    }
}
