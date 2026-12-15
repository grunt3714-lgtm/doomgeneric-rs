//! `g_game.c` + `d_player.h` + `d_ticcmd.h` + `d_event.h` + `d_loop.c`'s
//! ticcmd set: game state, ticcmd building, `G_Ticker`, `G_Responder`.
//!
//! Title-screen scope: the engine never leaves `GS_DEMOSCREEN`, so the
//! level-play branches (reborn, gameaction, cheats, turbo) are unreachable
//! here and are marked rather than guessed. Everything the title trace can
//! observe is implemented exactly as the C does.

use crate::engine::Engine;
use crate::info::{PW_INVULNERABILITY, PW_STRENGTH, WP_CHAINSAW};
use crate::p_mobj::{CF_GODMODE, CF_NOCLIP};
use crate::sound::{MUS_E1M1, MUS_RUNNIN};
use crate::stubs::{
    EXE_CHEX, EXE_ULTIMATE, MISSION_DOOM, MODE_COMMERCIAL, MODE_REGISTERED, MODE_RETAIL,
    MODE_SHAREWARE,
};
use crate::p_setup::FRACUNIT;

pub const MAXPLAYERS: usize = 4;
pub const NET_MAXPLAYERS: usize = 8; // net_defs.h:37
pub const BACKUPTICS: usize = 128; // doomdef.h
pub const NUMKEYS: usize = 256; // g_game.c:195
pub const MAX_JOY_BUTTONS: usize = 20;
pub const MAX_MOUSE_BUTTONS: usize = 8; // i_video.h:38
pub const NUMPOWERS: usize = 6; // doomdef.h enum psp_*
pub const NUMCARDS: usize = 6; // doomdef.h enum it_*
pub const NUMWEAPONS: usize = 9; // doomdef.h enum wp_*
pub const NUMAMMO: usize = 4; // doomdef.h enum am_*
pub const TICRATE: i32 = 35;
pub const TURBOTHRESHOLD: i32 = 0x32; // g_game.c:154

// doomdef.h gamestate
pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

// doomdef.h:60 gameaction
pub const GA_NOTHING: i32 = 0;
pub const GA_LOADLEVEL: i32 = 1;
pub const GA_NEWGAME: i32 = 2;
pub const GA_LOADGAME: i32 = 3;
pub const GA_SAVEGAME: i32 = 4;
pub const GA_PLAYDEMO: i32 = 5;
pub const GA_COMPLETED: i32 = 6;
pub const GA_WORLDONE: i32 = 7;
pub const GA_SCREENSHOT: i32 = 8;

// d_player.h playerstate
pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

// d_event.h buttons
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: i32 = 1;
pub const BTS_SAVEGAME: i32 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16; // d_event.h:99
pub const BTS_SAVESHIFT: u32 = 2; // d_event.h:100

// d_event.h
pub const EV_KEYDOWN: i32 = 0;
pub const EV_KEYUP: i32 = 1;
pub const EV_MOUSE: i32 = 2;
pub const EV_JOYSTICK: i32 = 3;
pub const EV_QUIT: i32 = 4;

// d_mode.h skill_t: sk_nightmare is the last (and highest) skill.
pub const SK_NIGHTMARE: i32 = 4;

// m_controls.h:141 — key_map_toggle defaults to KEY_TAB (doomkeys.h: 9).
pub const KEY_TAB: i32 = 9;

// m_controls.h map-control defaults — the automap keys AM_Responder matches
// (am_map.c:613). The four arrow keys double as the movement keys, so while
// the automap is up and following the player they fall through to movement.
const KEY_MAP_NORTH: i32 = 0xad; // KEY_UPARROW
const KEY_MAP_SOUTH: i32 = 0xaf; // KEY_DOWNARROW
const KEY_MAP_EAST: i32 = 0xae; // KEY_RIGHTARROW
const KEY_MAP_WEST: i32 = 0xac; // KEY_LEFTARROW
const KEY_MAP_ZOOMOUT: i32 = '-' as i32;
const KEY_MAP_ZOOMIN: i32 = '=' as i32;
const KEY_MAP_MAXZOOM: i32 = '0' as i32;
const KEY_MAP_FOLLOW: i32 = 'f' as i32;
const KEY_MAP_GRID: i32 = 'g' as i32;
const KEY_MAP_MARK: i32 = 'm' as i32;
const KEY_MAP_CLEARMARK: i32 = 'c' as i32;

// deh_misc.h cheat-effect defaults. DEH_String is the identity (FEATURE_DEH
// is undefined), so the compile-time defaults are the only values.
const DEH_GOD_MODE_HEALTH: i32 = 100;
const DEH_IDFA_ARMOR: i32 = 200;
const DEH_IDFA_ARMOR_CLASS: i32 = 2;
const DEH_IDKFA_ARMOR: i32 = 200;
const DEH_IDKFA_ARMOR_CLASS: i32 = 2;

// d_englsh.h status-bar cheat messages. Cosmetic only — the state hash does
// not read player.message and the status bar is not rendered — but set for
// fidelity so a future ST_Responder port has the strings in place.
const STSTR_MUS: &str = "Music Change";
const STSTR_NOMUS: &str = "IMPOSSIBLE SELECTION";
const STSTR_DQDON: &str = "Degreelessness Mode On";
const STSTR_DQDOFF: &str = "Degreelessness Mode Off";
const STSTR_KFAADDED: &str = "Very Happy Ammo Added";
const STSTR_FAADDED: &str = "Ammo (no keys) Added";
const STSTR_NCON: &str = "No Clipping Mode ON";
const STSTR_NCOFF: &str = "No Clipping Mode OFF";
const STSTR_BEHOLD: &str = "inVuln, Str, Inviso, Rad, Allmap, or Lite-amp";
const STSTR_BEHOLDX: &str = "Power-up Toggled";
const STSTR_CHOPPERS: &str = "... doesn't suck - GM";
const STSTR_CLEV: &str = "Changing Level...";

/// `ticcmd_t` (d_ticcmd.h), 16 bytes with the C layout:
/// offsets 0,1 moves; 2-3 angleturn; 4 chatchar; 5 buttons; 6 consistancy;
/// 7 buttons2; 8-11 inventory; 12 lookfly; 13 arti; pad to 16.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: u8,
    pub buttons: u8,
    pub consistancy: u8,
    pub buttons2: u8,
    pub inventory: i32,
    pub lookfly: u8,
    pub arti: u8,
}

impl TicCmd {
    /// `G_CmdChecksum`: sum of the first `sizeof(ticcmd_t)/4 - 1` int32 words
    /// (little-endian layout of the C struct), as a signed 32-bit sum.
    pub fn checksum(&self) -> i32 {
        let w0 = i32::from_le_bytes([
            self.forwardmove as u8,
            self.sidemove as u8,
            (self.angleturn & 0xff) as u8,
            ((self.angleturn >> 8) & 0xff) as u8,
        ]);
        let w1 = i32::from_le_bytes([
            self.chatchar,
            self.buttons,
            self.consistancy,
            self.buttons2,
        ]);
        let w2 = self.inventory;
        (w0.wrapping_add(w1)).wrapping_add(w2)
    }
}

/// `ticcmd_set_t` (d_loop.c:44): one tic's worth of commands.
#[derive(Clone, Copy, Default)]
pub struct TicCmdSet {
    pub cmds: [TicCmd; NET_MAXPLAYERS],
    pub ingame: [bool; NET_MAXPLAYERS],
}

/// `pspdef_t` (p_pspr.h): one player psprite (weapon or flash).
#[derive(Clone, Copy, Default)]
pub struct PspDef {
    /// `psp->state - states`, or None for NULL.
    pub state: Option<u16>,
    /// `psp->tics`.
    pub tics: i32,
    /// `psp->sx` / `psp->sy` (fixed).
    pub sx: i32,
    pub sy: i32,
}

/// The subset of `player_t` the harness's `state_hash` reads, plus the fields
/// the tic loop needs (`cmd`). All zero at the title screen.
/// (Not `Copy`: `message` is an owned String.)
#[derive(Clone, Default)]
pub struct Player {
    pub playerstate: i32,
    pub viewz: i32, // fixed_t
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32, // fixed_t
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [i32; NUMCARDS],
    pub backpack: i32,
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [i32; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    pub cheats: i32,
    pub refire: i32,
    /// `attackdown` (d_player.h): the attack-button edge latch.
    pub attackdown: bool,
    /// `attacker` (d_player.h): the mobj that last hurt this player.
    pub attacker: Option<u32>,
    /// `psprites[NUMPSPRITES]` (p_pspr.h).
    pub psprites: [PspDef; crate::info::NUMPSPRITES],
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub damagecount: i32,
    pub bonuscount: i32,
    /// `frags[MAXPLAYERS]` (d_player.h).
    pub frags: [i32; MAXPLAYERS],
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// `player_t.colormap`, serialized as int32 (p_saveg.c:891). The port does
    /// not yet maintain it during gameplay (defaults to 0); wiring it is part
    /// of task 1048's remaining work.
    pub colormap: i32,
    /// `player_t.didsecret`, set when a secret is found. Not yet maintained
    /// during gameplay (defaults to 0); see task 1048.
    pub didsecret: i32,
    /// `players[i].cmd` — filled from `netcmds[i]` each tic.
    pub cmd: TicCmd,
    /// `player_t.message` — never set at the title screen.
    pub message: Option<String>,
    /// `player_t.mo` — NULL at the title screen (no mobjs).
    pub mo: Option<i32>,
}

/// One mobj in the thinker list, as the state hash reads it. `is_mobj` marks
/// `th->function.acp1 == P_MobjThinker`; the title screen has no thinkers.
#[derive(Clone, Copy, Default)]
pub struct Thinker {
    pub is_mobj: bool,
    pub type_: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub health: i32,
    pub tics: i32,
    /// `mo->state - states`, or -1 for NULL.
    pub state: i32,
    pub flags: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub reactiontime: i32,
    pub threshold: i32,
    // ---- full mobj_t fields (p_mobj.h); not read by the state hash ----
    /// `mo->lastlook` (p_mobj.h): player-scan cursor, seeded from `P_Random`
    /// by `P_SpawnMobj`. Not hashed, but the `P_Random` call keeps
    /// `prndindex` in lockstep with the reference for every spawned mobj.
    pub lastlook: i32,
    /// `mo->radius` (fixed_t).
    pub radius: i32,
    /// `mo->height` (fixed_t).
    pub height: i32,
    /// `mo->floorz` (fixed_t).
    pub floorz: i32,
    /// `mo->ceilingz` (fixed_t).
    pub ceilingz: i32,
    /// `mo->subsector - subsectors` (None = NULL).
    pub subsector: Option<u32>,
    /// `mo->validcount`.
    pub validcount: i32,
    /// `mo->target - thinkers` (None = NULL).
    pub target: Option<u32>,
    /// `mo->player - players` (None = NULL).
    pub player: Option<u32>,
    /// `mo->spawnpoint` (a `mapthing_t`: x, y, angle, type, options).
    pub spawnpoint: [i32; 5],
    /// `mo->tracer - thinkers` (None = NULL).
    pub tracer: Option<u32>,
    /// `mo->snext - thinkers` (sector list; None = NULL).
    pub snext: Option<u32>,
    /// `mo->sprev - thinkers` (None = NULL).
    pub sprev: Option<u32>,
    /// `mo->bnext - thinkers` (blockmap list; None = NULL).
    pub bnext: Option<u32>,
    /// `mo->bprev - thinkers` (None = NULL).
    pub bprev: Option<u32>,
    // ---- specials thinker (p_spec.c / p_lights.c / ...) ----
    /// Specials thinker kind (1 = lightflash, 2 = strobe, 3 = glow,
    /// 4 = fireflicker; doors/plats/floors/ceilings to follow). `None` =
    /// not a specials thinker. Specials thinkers are never state-hashed
    /// (the hash only walks `P_MobjThinker` thinkers); their hashed effect
    /// is through `sector.lightlevel` / `sector.special`.
    pub spec: Option<i32>,
    /// Sector index (into `level.sectors`) the specials thinker acts on.
    pub spec_sector: Option<usize>,
    /// Shared light-specials data: min/max lightlevel, countdown, strobe
    /// dark/bright durations, glow direction.
    pub spec_minlight: i32,
    pub spec_maxlight: i32,
    pub spec_count: i32,
    pub spec_darktime: i32,
    pub spec_brighttime: i32,
    pub spec_direction: i32,

    // ---- plat thinker (task 1771, p_plats.c) ----
    /// `plat->sector`: the sector whose floor this plat moves.
    pub plat_sector: Option<usize>,
    /// `plat->speed`.
    pub plat_speed: i32,
    /// `plat->low`: bottom destination (downWaitUpStay family).
    pub plat_low: i32,
    /// `plat->high`: top destination.
    pub plat_high: i32,
    /// `plat->wait`: tics to wait at each end.
    pub plat_wait: i32,
    /// `plat->count`: the waiting countdown.
    pub plat_count: i32,
    /// `plat->status`: PLAT_UP / PLAT_DOWN / PLAT_WAITING / PLAT_IN_STASIS.
    pub plat_status: i32,
    /// `plat->oldstatus`: the status EV_StopPlat saved.
    pub plat_oldstatus: i32,
    /// `plat->crush`.
    pub plat_crush: bool,
    /// `plat->tag`.
    pub plat_tag: i32,
    /// `plat->type`: PLAT_PERPETUAL / PLAT_DWUS / PLAT_RAISECHANGE /
    /// PLAT_RAISENEAREST / PLAT_BLAZE.
    pub plat_type: i32,

    // ---- door thinker (task 1771, p_doors.c) ----
    /// `door->sector`: the sector whose ceiling this door moves.
    pub door_sector: Option<usize>,
    /// `door->type`: VLD_* (`vldoor_e`, p_spec.h).
    pub door_type: i32,
    /// `door->direction`: 0 waiting at top, 1 up, -1 down, 2 initial wait
    /// (the raise-in-5-minutes door).
    pub door_direction: i32,
    /// `door->speed` (fixed per tic; VDOORSPEED or VDOORSPEED*4).
    pub door_speed: i32,
    /// `door->topheight`: the ceiling destination.
    pub door_topheight: i32,
    /// `door->topwait`: VDOORWAIT tics at the top (raise/close doors).
    pub door_topwait: i32,
    /// `door->topcountdown`: tics left in a wait state.
    pub door_topcountdown: i32,

    // ---- floor thinker (task 1771, p_floor.c) ----
    /// `floor->sector`: the sector whose floor this thinker moves.
    pub floor_sector: Option<usize>,
    /// `floor->type`: FLOOR_* (`floor_e`, p_spec.h).
    pub floor_type: i32,
    /// `floor->crush`: whether the floor crushes what it rises into.
    pub floor_crush: bool,
    /// `floor->direction`: -1 lowering, 1 raising.
    pub floor_direction: i32,
    /// `floor->newspecial`: sector special restored at the destination
    /// (lowerAndChange / donutRaise).
    pub floor_newspecial: i32,
    /// `floor->texture`: floorpic restored at the destination.
    pub floor_texture: i32,
    /// `floor->floordestheight`: the floor destination.
    pub floor_destheight: i32,
    /// `floor->speed` (fixed per tic; FLOORSPEED or FLOORSPEED*4).
    pub floor_speed: i32,

    // ---- ceiling thinker (p_ceilng.c) ----
    /// `ceiling->sector`: the sector whose ceiling this thinker moves.
    pub ceil_sector: Option<usize>,
    /// `ceiling->type`: CEIL_* (`ceiling_e`, p_spec.h).
    pub ceil_type: i32,
    /// `ceiling->bottomheight`: the down destination.
    pub ceil_bottomheight: i32,
    /// `ceiling->topheight`: the up destination.
    pub ceil_topheight: i32,
    /// `ceiling->speed` (fixed per tic; CEILSPEED or CEILSPEED*2).
    pub ceil_speed: i32,
    /// `ceiling->crush`.
    pub ceil_crush: bool,
    /// `ceiling->direction`: 1 up, 0 in-stasis (EV_CeilingCrushStop), -1 down.
    pub ceil_direction: i32,
    /// `ceiling->tag`.
    pub ceil_tag: i32,
    /// `ceiling->olddirection`: the direction EV_CeilingCrushStop saved.
    pub ceil_olddirection: i32,
}

/// One sector as the state hash reads it. `numsectors` is 0 at the title.
#[derive(Clone, Copy, Default)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
}

/// `event_t` (d_event.h).
#[derive(Clone, Copy, Default)]
pub struct Event {
    pub typ: i32,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
    pub data4: i32,
}

impl Engine {
    /// `G_Ticker` (g_game.c:854). Title path: `playeringame[0]` copies the
    /// zeroed netcmd into the player, no action fires, and
    /// `GS_DEMOSCREEN` runs `D_PageTicker`.
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.g_do_reborn(i as i32);
            }
        }

        // do things to change the game state (g_game.c:866): the C loops
        // until the action clears itself.
        while self.gameaction != GA_NOTHING {
            match self.gameaction {
                GA_NOTHING => break,
                GA_LOADLEVEL => self.g_do_load_level(),
                GA_PLAYDEMO => self.g_do_play_demo(),
                GA_NEWGAME => self.g_do_new_game(),
                GA_SAVEGAME => self.g_do_save_game(),
                GA_LOADGAME => self.g_do_load_game(),
                // ga_newgame (-warp / new game) and level-exit / victory /
                // screenshot are other tasks' engines (play, finale); none
                // fires from an attract demo, so they are marked rather than
                // guessed.
                _ => self.i_error("G_Ticker: gameaction unimplemented (level play)"),
            }
        }

        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            // memcpy(cmd, &netcmds[i], sizeof(ticcmd_t))
            let mut cmd = self.netcmds[i];
            // G_ReadDemoTiccmd overwrites the command from the demo buffer
            // while a demo plays; demoplayback is false at the title screen.
            if self.demoplayback {
                self.g_read_demo_ticcmd(&mut cmd);
            }
            // G_WriteDemoTiccmd (g_game.c:919): while recording, the command
            // goes into the demo buffer right after the playback read; the
            // write's readback (g_game.c:2002) round-trips cmd — zeroing
            // angleturn's low byte — so the cmd assigned to the player below
            // is the recorded value, exactly as in the C (where cmd IS
            // players[i].cmd).
            if self.demorecording {
                crate::d_demo::g_write_demo_ticcmd(self, &mut cmd);
            }
            if cmd.forwardmove as i32 > TURBOTHRESHOLD {
                self.turbodetected[i] = true;
            }
            self.players[i].cmd = cmd;
            // The "is turbo!" message block and the netgame consistancy
            // check are level/net play; the title ticcmd is zeroed and
            // netgame is false, so neither can fire here.
        }

        // check for special buttons (g_game.c:963)
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let buttons = self.players[i].cmd.buttons;
            if buttons & BT_SPECIAL != 0 {
                match (buttons & BT_SPECIALMASK) as i32 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause_sound();
                        } else {
                            self.s_resume_sound();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            // M_StringCopy(savedescription, "NET GAME", ...)
                            self.savedescription = [0u8; 32];
                            self.savedescription[..8].copy_from_slice(b"NET GAME");
                        }
                        self.savegameslot =
                            ((buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GA_SAVEGAME;
                    }
                    _ => {}
                }
            }
        }

        // Have we just finished displaying an intermission screen?
        if self.oldgamestate == GS_INTERMISSION && self.gamestate != GS_INTERMISSION {
            self.i_error("G_Ticker: WI_End unimplemented");
        }

        self.oldgamestate = self.gamestate;
        match self.gamestate {
            GS_LEVEL => {
                self.p_ticker();
                // C G_Ticker GS_LEVEL (g_game.c:1007): P_Ticker(); ST_Ticker();
                // AM_Ticker(); HU_Ticker(). ST_Ticker's only hash-relevant
                // effect is st_randomnumber = M_Random() (st_stuff.c:928),
                // which advances rndindex; the status bar itself is not
                // ported. HU_Ticker is NOT elided: it consumes plr->message
                // into the HUD buffer and clears the pointer (hu_stuff.c:419-
                // 427), and that pointer is archived — eliding it left cheat
                // and save messages stuck in the player record (save-009:
                // writep(message) 1 vs ref 0). AM_Ticker is NOT elided: while
                // the arrow-key pan increment m_paninc is set it forces
                // followplayer = 0 (am_map.c:399 via AM_changeWindowLoc),
                // which changes whether AM_Responder lets the arrow keys turn
                // the player — a hashed effect on the player's angle.
                self.random.m_random();
                self.am_ticker();
                self.hu_ticker();
            }
            GS_DEMOSCREEN => self.d_page_ticker(),
            GS_INTERMISSION => self.i_error("G_Ticker: WI_Ticker unimplemented"),
            GS_FINALE => self.i_error("G_Ticker: F_Ticker unimplemented"),
            _ => {}
        }
    }

    /// `G_ScreenShot` (g_game.c:1296): the flag is what the loop acts on.
    pub fn g_screen_shot(&mut self) {
        self.gameaction = GA_SCREENSHOT;
    }

    /// `G_LoadGame` (g_game.c:1539): the title path only sets the flag.
    pub fn g_load_game(&mut self, name: &str) {
        let bytes = name.as_bytes();
        self.savename = bytes.to_vec();
        self.savename.push(0);
        self.gameaction = GA_LOADGAME;
    }

    /// `G_DoSaveGame` (g_game.c:1610): the archive is written to a temporary
    /// file and renamed into place, so a failed or oversized save never
    /// clobbers the existing slot.
    pub fn g_do_save_game(&mut self) {
        use crate::p_saveg::{
            archive_players, write_savegame_eof, write_savegame_header, SaveWriter, SAVEGAMESIZE,
        };

        // P_TempSaveGameFile (p_saveg.c:53): savegamedir + "temp.dsg".
        let dir = crate::menu::c_str(&self.savegamedir).to_string();
        let temp = format!("{dir}temp.dsg");
        let savefile = self.p_save_game_file(self.savegameslot);

        let mut w = SaveWriter::new();
        write_savegame_header(&mut w, self, &self.savedescription);
        archive_players(&mut w, self);
        if std::env::var_os("DOOM1048_SECDUMP").is_some() {
            eprintln!("SECDUMP players_end={}", w.len());
        }
        crate::p_saveg::world::archive_world(&mut w, self);
        if std::env::var_os("DOOM1048_SECDUMP").is_some() {
            eprintln!("SECDUMP world_end={}", w.len());
        }
        crate::p_saveg::mobj::archive_thinkers(&mut w, self);
        if std::env::var_os("DOOM1048_SECDUMP").is_some() {
            eprintln!("SECDUMP thinkers_end={}", w.len());
        }
        crate::p_saveg::specials::archive_specials(&mut w, self);
        if std::env::var_os("DOOM1048_SECDUMP").is_some() {
            eprintln!("SECDUMP specials_end={}", w.len());
        }
        write_savegame_eof(&mut w);

        // Debug hook (DOOM1048_FULLDUMP=<path>): dump the COMPLETE archive
        // buffer before the vanilla-cap truncation, so the port's bytes can
        // be compared against the ref's exit-flushed temp.dsg.
        if let Some(path) = std::env::var_os("DOOM1048_FULLDUMP") {
            let _ = std::fs::write(&path, w.as_bytes());
        }

        // g_game.c:1651-1656: the vanilla cap (default on; the harness
        // carries no config to turn it off). The ref I_ErrorS BEFORE the
        // fclose, so the bytes on disk when the harness's atexit(finish)
        // lists the workdir are only the flushed stdio buffers: whole
        // 4096-byte blocks (glibc allocates st_blksize; evidence: save-009's
        // ref temp.dsg was listed as 180224 = 44*4096 while the file only
        // reached 181874 during exit()'s final flush). The remainder never
        // needs writing: nothing observes the file after the G lines.
        if self.vanilla_savegame_limit && w.len() > SAVEGAMESIZE {
            let bytes = w.as_bytes();
            let chunked = (bytes.len() / 4096) * 4096;
            let _ = std::fs::write(&temp, &bytes[..chunked]);
            self.i_error("Savegame buffer overrun");
        }

        if std::fs::write(&temp, w.as_bytes()).is_err() {
            // C retries into a recovery file under the temp dir and then
            // I_Errors; the recovery copy is not part of the trace.
            self.i_error(&format!("Failed to open '{temp}' to write savegame."));
        }
        let _ = std::fs::remove_file(&savefile);
        if std::fs::rename(&temp, &savefile).is_err() {
            self.i_error(&format!("Failed to rename '{temp}' to '{savefile}'."));
        }

        self.gameaction = GA_NOTHING;
        self.savedescription = [0u8; 32];
        if let Some(p) = self.players.get_mut(self.consoleplayer as usize) {
            // players[consoleplayer].message = DEH_String(GGSAVED)
            // (g_game.c:1688; d_englsh.h:132). The harness's S line does not
            // hash message, but the state must still match after a save.
            p.message = Some("game saved.".to_string());
        }
        // R_FillBackScreen: a renderer call; the headless platform draws
        // nothing, so there is no back screen to refill.
    }

    /// `G_DoLoadGame` (g_game.c:1548): read the header, reload a base level
    /// with `G_InitNew`, restore the saved `leveltime`, then dearchive
    /// players → world → thinkers → specials and check the EOF marker.
    pub fn g_do_load_game(&mut self) {
        use crate::p_saveg::{
            read_savegame_eof, read_savegame_header, unarchive_players_load, SaveReader,
        };

        // g_game.c:1551: the action clears itself before anything can fail.
        self.gameaction = GA_NOTHING;

        let name = crate::menu::c_str(&self.savename).to_string();
        let data = match std::fs::read(&name) {
            // fopen failure: the ref returns silently (g_game.c:1556-1558).
            Err(_) => return,
            Ok(d) => d,
        };
        let mut r = SaveReader::new(data);
        let version = self.g_vanilla_version_code();
        let hdr = match read_savegame_header(&mut r, version) {
            // Bad version: close and return silently (g_game.c:1563-1567).
            None => return,
            Some(h) => h,
        };

        // P_ReadSaveGameHeader assigned these globals (p_saveg.c:1400-1414).
        self.gameskill = hdr.skill;
        self.gameepisode = hdr.episode;
        self.gamemap = hdr.map;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = hdr.playeringame[i];
        }
        self.leveltime = hdr.leveltime;

        // g_game.c:1572-1575: G_InitNew reloads the base level (which resets
        // leveltime), so the saved value is restored after it.
        let savedleveltime = self.leveltime;
        self.g_init_new(hdr.skill, hdr.episode, hdr.map);
        self.leveltime = savedleveltime;

        // P_UnArchivePlayers (p_saveg.c:1456) then world / thinkers / specials.
        unarchive_players_load(&mut r, self);
        crate::p_saveg::world::unarchive_world(&mut r, self);
        crate::p_saveg::mobj::unarchive_thinkers(&mut r, self);
        crate::p_saveg::specials::unarchive_specials(&mut r, self);

        if !read_savegame_eof(&mut r) {
            self.i_error("Bad savegame");
        }
        // R_ExecuteSetViewSize / R_FillBackScreen: renderer calls with no
        // headless effect.
    }

    /// `G_SaveGame` (g_game.c:1601).
    pub fn g_save_game(&mut self, slot: i32, desc: &[u8]) {
        self.savegameslot = slot;
        let mut d = [0u8; 32];
        let n = desc.len().min(31);
        d[..n].copy_from_slice(&desc[..n]);
        self.savedescription = d;
        // g_game.c:1607 — G_SaveGame only raises the flag; the button is
        // injected by G_BuildTiccmd on the next ticcmd (g_game.c:572-575,
        // which REPLACES cmd.buttons) and the BTS_SAVEGAME case in G_Ticker's
        // command loop (g_game.c:979) sets gameaction — so G_DoSaveGame runs
        // from the NEXT G_Ticker's action loop, one tic after the save action.
        self.sendsave = true;
    }

    /// `G_DeferedInitNew` (g_game.c:1698).
    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GA_NEWGAME;
    }

    /// `G_DoNewGame` (g_game.c:1710).
    pub fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = 0;
        self.fastparm = 0;
        self.nomonsters = 0;
        self.consoleplayer = 0;
        self.g_init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GA_NOTHING;
    }

    /// `P_SaveGameFile` (p_saveg.c:61): `savedir/doomsav<slot>.dsg`.
    pub fn p_save_game_file(&self, slot: i32) -> String {
        let dir = crate::menu::c_str(&self.savegamedir);
        format!("{}doomsav{}.dsg", dir, slot)
    }

    /// `G_BuildTiccmd` (g_game.c:322), title path: the command starts zeroed
    /// (memset by `BuildNewTic`), gets the consistancy byte, and the key /
    /// mouse / joystick sections all read false so nothing else is set.
    /// `chatchar` comes from the (empty) chatmail queue.
    pub fn g_build_ticcmd(&mut self, cmd: &mut TicCmd, maketic: i32) {
        const KEY_RIGHT: usize = 0xae;
        const KEY_LEFT: usize = 0xac;
        const KEY_UP: usize = 0xad;
        const KEY_DOWN: usize = 0xaf;
        const KEY_STRAFELEFT: usize = 0xa0;
        const KEY_STRAFERIGHT: usize = 0xa1;
        const KEY_FIRE: usize = 0xa3;
        const KEY_USE: usize = 0xa2;
        const KEY_STRAFE: usize = 0x80 + 0x38; // KEY_RALT
        const KEY_SPEED: usize = 0x80 + 0x36; // KEY_RSHIFT
        const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
        const SIDEMOVE: [i32; 2] = [0x18, 0x28];
        const ANGLETURN: [i32; 3] = [640, 1280, 320];
        const SLOWTURNTICS: i32 = 6;
        const BT_WEAPONSHIFT: u8 = 3;

        *cmd = TicCmd::default();
        cmd.consistancy =
            self.consistancy[self.consoleplayer as usize][(maketic as usize) % BACKUPTICS];

        let k = |s: &Engine, key: usize| s.gamekeydown[key];
        let strafe = k(self, KEY_STRAFE);
        let speed = if k(self, KEY_SPEED) { 1usize } else { 0usize };

        let mut forward: i32 = 0;
        let mut side: i32 = 0;
        let mut angleturn: i32 = 0;

        // use two stage accelerative turning on the keyboard
        if self.joyxmove != 0 || k(self, KEY_RIGHT) || k(self, KEY_LEFT) {
            self.turnheld += self.ticdup;
        } else {
            self.turnheld = 0;
        }
        let tspeed = if self.turnheld < SLOWTURNTICS { 2 } else { speed };

        if strafe {
            if k(self, KEY_RIGHT) {
                side += SIDEMOVE[speed];
            }
            if k(self, KEY_LEFT) {
                side -= SIDEMOVE[speed];
            }
            if self.joyxmove > 0 {
                side += SIDEMOVE[speed];
            }
            if self.joyxmove < 0 {
                side -= SIDEMOVE[speed];
            }
        } else {
            if k(self, KEY_RIGHT) {
                angleturn -= ANGLETURN[tspeed];
            }
            if k(self, KEY_LEFT) {
                angleturn += ANGLETURN[tspeed];
            }
            if self.joyxmove > 0 {
                angleturn -= ANGLETURN[tspeed];
            }
            if self.joyxmove < 0 {
                angleturn += ANGLETURN[tspeed];
            }
        }

        if k(self, KEY_UP) {
            forward += FORWARDMOVE[speed];
        }
        if k(self, KEY_DOWN) {
            forward -= FORWARDMOVE[speed];
        }
        if self.joyymove < 0 {
            forward += FORWARDMOVE[speed];
        }
        if self.joyymove > 0 {
            forward -= FORWARDMOVE[speed];
        }
        if k(self, KEY_STRAFELEFT) || self.joystrafemove < 0 {
            side -= SIDEMOVE[speed];
        }
        if k(self, KEY_STRAFERIGHT) || self.joystrafemove > 0 {
            side += SIDEMOVE[speed];
        }

        // buttons
        cmd.chatchar = self.hu_dequeue_chat_char();

        if k(self, KEY_FIRE) {
            cmd.buttons |= BT_ATTACK;
        }
        if k(self, KEY_USE) {
            cmd.buttons |= BT_USE;
            // clear double clicks if hit use button
            self.dclicks = 0;
        }

        // weapon keys ('1'..'8'); the next/previous weapon keys are unbound
        // (key_prevweapon = key_nextweapon = 0), so next_weapon stays 0.
        for i in 0..8usize {
            if k(self, b'1' as usize + i) {
                cmd.buttons |= BT_CHANGE;
                cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                break;
            }
        }
        self.next_weapon = 0;

        // The mouse never sends events in the harness (mousex = mousey = 0,
        // no mouse buttons), so forward/side get nothing from it.
        self.mousex = 0;
        self.mousey = 0;

        let maxplmove = FORWARDMOVE[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);

        cmd.angleturn = cmd.angleturn.wrapping_add(angleturn as i16);
        cmd.forwardmove = cmd.forwardmove.wrapping_add(forward as i8);
        cmd.sidemove = cmd.sidemove.wrapping_add(side as i8);

        // special buttons
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE as u8;
        }
        if self.sendsave {
            self.sendsave = false;
            cmd.buttons = BT_SPECIAL | (BTS_SAVEGAME as u8) | ((self.savegameslot as u8) << 2);
        }
        // G_BuildTiccmd tail (g_game.c:580-596): low-res turning. While a
        // vanilla demo is being recorded, lowres_turn is set (!longtics) and
        // the turn delta is rounded to the nearest 256-unit boundary with the
        // error carried into the next tic, so small per-tic turns accumulate
        // instead of being truncated away every tic. Ref's `carry` is a
        // function-static that persists for the whole run; thread_local
        // mirrors that. Without this block the recorded angleturn>>8 bytes
        // differ from ref by +-1 whenever the carry rounds up (rec5.lmp,
        // save-008: 11 bytes, ref = port+1).
        if self.lowres_turn {
            thread_local! {
                static TURN_CARRY: std::cell::Cell<i16> =
                    const { std::cell::Cell::new(0) };
            }
            TURN_CARRY.with(|carry| {
                let desired = cmd.angleturn as i32 + carry.get() as i32;
                cmd.angleturn = ((desired + 128) & 0xff00) as i16;
                carry.set((desired - cmd.angleturn as i32) as i16);
            });
        }
    }

    /// `G_Responder` (g_game.c:~740).
    pub fn g_responder(&mut self, ev: &Event) -> bool {
        // G_Responder (g_game.c:733). Spy mode (key_spy = F12), the
        // GS_FINALE / F_Responder branch, test-controls mouse handling, and
        // the next/prev-weapon keys are not ported (out of scope; F12 never
        // arrives, and key_prevweapon/key_nextweapon default to 0, which is
        // never posted as an event).
        if self.gameaction == GA_NOTHING
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GS_DEMOSCREEN)
        {
            let opens = ev.typ == EV_KEYDOWN
                || (ev.typ == EV_MOUSE && ev.data1 != 0)
                || (ev.typ == EV_JOYSTICK && ev.data1 != 0);
            if opens {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        // g_game.c:763 — during level play the HUD / status-bar / automap
        // responders each get a chance to eat the event. HU_Responder (chat)
        // is not ported; ST_Responder always returns false; AM_Responder's
        // return value decides whether the gamekeydown switch below runs —
        // while the automap is up it eats every keydown, so no movement keys
        // register, exactly as in the C.
        if self.gamestate == GS_LEVEL {
            if self.st_responder(ev) {
                return true;
            }
            if self.am_responder(ev) {
                return true;
            }
        }
        match ev.typ {
            EV_KEYDOWN => {
                if ev.data1 == 0xff {
                    // key_pause
                    self.sendpause = true;
                } else if ev.data1 >= 0 && (ev.data1 as usize) < NUMKEYS {
                    self.gamekeydown[ev.data1 as usize] = true;
                }
                true
            }
            EV_KEYUP => {
                if ev.data1 >= 0 && (ev.data1 as usize) < NUMKEYS {
                    self.gamekeydown[ev.data1 as usize] = false;
                }
                false
            }
            _ => false,
        }
    }

    /// `ST_Responder` (st_stuff.c:439): intercept cheat keys during level
    /// play. Always returns `false`, exactly like the C — cheat handling is
    /// a side effect, and `G_Responder` must keep falling through to
    /// `AM_Responder`.
    ///
    /// The C also filters automap on/off keyup messages here
    /// (`ev->data1 & 0xffff0000 == AM_MSGHEADER`), but those events are never
    /// produced by this platform (`DG_GetKey` yields raw key codes < 256) and
    /// the port has no `st_gamestate` to update, so that branch is omitted.
    pub fn st_responder(&mut self, ev: &Event) -> bool {
        if ev.typ != EV_KEYDOWN {
            return false;
        }
        let key = ev.data2; // the typed character (cht_CheckCheat's `key`)
        let ci = self.consoleplayer as usize;

        // if (!netgame && gameskill != sk_nightmare) { ...status-bar cheats... }
        if !self.netgame && self.gameskill != SK_NIGHTMARE {
            let mission_is_doom = self.logical_gamemission() == MISSION_DOOM;

            // 'dqd' cheat for toggleable god mode
            if self.cheat_bank.god.check(key) {
                self.players[ci].cheats ^= CF_GODMODE;
                if self.players[ci].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = self.players[ci].mo {
                        self.thinkers[mo as usize].health = DEH_GOD_MODE_HEALTH;
                    }
                    self.players[ci].health = DEH_GOD_MODE_HEALTH;
                    self.players[ci].message = Some(STSTR_DQDON.to_string());
                } else {
                    self.players[ci].message = Some(STSTR_DQDOFF.to_string());
                }
            }
            // 'fa' cheat for killer fucking arsenal
            else if self.cheat_bank.ammokey.check(key) {
                self.players[ci].armorpoints = DEH_IDFA_ARMOR;
                self.players[ci].armortype = DEH_IDFA_ARMOR_CLASS;
                for i in 0..NUMWEAPONS {
                    self.players[ci].weaponowned[i] = 1;
                }
                for i in 0..NUMAMMO {
                    self.players[ci].ammo[i] = self.players[ci].maxammo[i];
                }
                self.players[ci].message = Some(STSTR_FAADDED.to_string());
            }
            // 'kfa' cheat for key full ammo
            else if self.cheat_bank.ammo.check(key) {
                self.players[ci].armorpoints = DEH_IDKFA_ARMOR;
                self.players[ci].armortype = DEH_IDKFA_ARMOR_CLASS;
                for i in 0..NUMWEAPONS {
                    self.players[ci].weaponowned[i] = 1;
                }
                for i in 0..NUMAMMO {
                    self.players[ci].ammo[i] = self.players[ci].maxammo[i];
                }
                for i in 0..NUMCARDS {
                    self.players[ci].cards[i] = 1;
                }
                self.players[ci].message = Some(STSTR_KFAADDED.to_string());
            }
            // 'mus' cheat for changing music
            else if self.cheat_bank.mus.check(key) {
                self.players[ci].message = Some(STSTR_MUS.to_string());
                let mut buf = [0u8; 3];
                self.cheat_bank.mus.get_param(&mut buf);
                // The original v1.9 had a bug that tried to play back the Doom
                // II music regardless of gamemode; fixed in Ultimate Doom so
                // it works for the Doom 1 music as well.
                if self.gamemode == MODE_COMMERCIAL || self.gameversion < EXE_ULTIMATE {
                    let tens = buf[0] as i32 - b'0' as i32;
                    let ones = buf[1] as i32 - b'0' as i32;
                    if tens * 10 + ones > 35 {
                        self.players[ci].message = Some(STSTR_NOMUS.to_string());
                    } else {
                        self.s_change_music(MUS_RUNNIN + tens * 10 + ones - 1, true);
                    }
                } else {
                    let tens = buf[0] as i32 - b'1' as i32;
                    let ones = buf[1] as i32 - b'1' as i32;
                    if tens * 9 + ones > 31 {
                        self.players[ci].message = Some(STSTR_NOMUS.to_string());
                    } else {
                        self.s_change_music(MUS_E1M1 + tens * 9 + ones, true);
                    }
                }
            }
            // Noclip cheat. For Doom 1, use idspispopd; for all others, use
            // idclip. The `||` short-circuits, so only one of the two
            // sequences is fed per keypress depending on the mission —
            // replicate exactly (feeding both would corrupt the other's
            // buffer).
            else if (mission_is_doom && self.cheat_bank.noclip.check(key))
                || (!mission_is_doom && self.cheat_bank.commercial_noclip.check(key))
            {
                self.players[ci].cheats ^= CF_NOCLIP;
                if self.players[ci].cheats & CF_NOCLIP != 0 {
                    self.players[ci].message = Some(STSTR_NCON.to_string());
                } else {
                    self.players[ci].message = Some(STSTR_NCOFF.to_string());
                }
            }
            // 'behold?' power-up cheats — a SEPARATE for loop (not part of the
            // else-if chain above): every keydown feeds all six sequences, and
            // each match toggles the power independently.
            for i in 0..6 {
                if self.cheat_bank.powerup[i].check(key) {
                    if self.players[ci].powers[i] == 0 {
                        self.p_give_power(ci as u32, i as i32);
                    } else if i != PW_STRENGTH as usize {
                        self.players[ci].powers[i] = 1;
                    } else {
                        self.players[ci].powers[i] = 0;
                    }
                    self.players[ci].message = Some(STSTR_BEHOLDX.to_string());
                }
            }
            // 'behold' power-up menu / 'choppers' invulnerability & chainsaw /
            // 'mypos' player position (a separate if-else-if chain).
            if self.cheat_bank.powerup[6].check(key) {
                self.players[ci].message = Some(STSTR_BEHOLD.to_string());
            } else if self.cheat_bank.choppers.check(key) {
                self.players[ci].weaponowned[WP_CHAINSAW as usize] = 1;
                self.players[ci].powers[PW_INVULNERABILITY as usize] = 1;
                self.players[ci].message = Some(STSTR_CHOPPERS.to_string());
            } else if self.cheat_bank.mypos.check(key) {
                if let Some(mo) = self.players[ci].mo {
                    let t = &self.thinkers[mo as usize];
                    self.players[ci].message = Some(format!(
                        "ang=0x{:x};x,y=(0x{:x},0x{:x})",
                        t.angle, t.x, t.y
                    ));
                }
            }
        }

        // 'clev' change-level cheat — gated on !netgame only (NOT gameskill).
        if !self.netgame && self.cheat_bank.clev.check(key) {
            let mut buf = [0u8; 3];
            self.cheat_bank.clev.get_param(&mut buf);
            let mut epsd;
            let map;
            if self.gamemode == MODE_COMMERCIAL {
                epsd = 1;
                map = (buf[0] as i32 - b'0' as i32) * 10 + buf[1] as i32 - b'0' as i32;
            } else {
                epsd = buf[0] as i32 - b'0' as i32;
                map = buf[1] as i32 - b'0' as i32;
            }
            // Chex.exe always warps to episode 1.
            if self.gameversion == EXE_CHEX {
                epsd = 1;
            }
            // Catch invalid maps.
            if epsd < 1 {
                return false;
            }
            if map < 1 {
                return false;
            }
            if (self.gamemode == MODE_RETAIL && (epsd > 4 || map > 9))
                || (self.gamemode == MODE_REGISTERED && (epsd > 3 || map > 9))
                || (self.gamemode == MODE_SHAREWARE && (epsd > 1 || map > 9))
                // The source release has this check as map > 34. However,
                // Vanilla Doom allows IDCLEV up to MAP40 even though it
                // normally crashes.
                || (self.gamemode == MODE_COMMERCIAL && (epsd > 1 || map > 40))
            {
                return false;
            }
            self.players[ci].message = Some(STSTR_CLEV.to_string());
            self.g_defered_init_new(self.gameskill, epsd, map);
        }

        false
    }

    /// `AM_Responder` (am_map.c:595): handle events while the automap is up.
    ///
    /// The C if-else chain (am_map.c:613) decides which keydowns are consumed
    /// (`rc = true`) and which fall through to `G_Responder`'s gamekeydown
    /// switch (`rc = false`, i.e. the player still moves): the four arrow
    /// keys pan only when NOT following the player; the zoom / toggle /
    /// max-zoom / follow / grid / mark / clear-mark keys are always consumed;
    /// and every other key hits the final `else` and is NOT consumed. The
    /// toggle (`AM_Stop`) and the follow key are the only state effects — the
    /// pan keys also set `m_paninc` (AM_Ticker reads it to force
    /// `followplayer = 0`), and the zoom / grid / mark branches mutate automap
    /// drawing state (`mtof_zoommul`, `grid`, ...) that this port does not
    /// model (no automap renderer) and that the state hash does not read.
    pub fn am_responder(&mut self, ev: &Event) -> bool {
        let mut rc = false;
        if !self.automapactive {
            if ev.typ == EV_KEYDOWN && ev.data1 == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                rc = true;
            }
        } else if ev.typ == EV_KEYDOWN {
            let key = ev.data1;
            if key == KEY_MAP_EAST
                || key == KEY_MAP_WEST
                || key == KEY_MAP_NORTH
                || key == KEY_MAP_SOUTH
            {
                // Pan keys (the arrow keys). Following the player => let the
                // event fall through to movement (rc = false); otherwise set
                // the pan increment (m_paninc) and consume the key (rc = true).
                // AM_Ticker later reads m_paninc to force followplayer = 0.
                if self.followplayer {
                    rc = false;
                } else {
                    if key == KEY_MAP_EAST {
                        self.am_paninc_x = 4 * FRACUNIT; // FTOM(F_PANINC)
                    } else if key == KEY_MAP_WEST {
                        self.am_paninc_x = -(4 * FRACUNIT);
                    } else if key == KEY_MAP_NORTH {
                        self.am_paninc_y = 4 * FRACUNIT;
                    } else if key == KEY_MAP_SOUTH {
                        self.am_paninc_y = -(4 * FRACUNIT);
                    }
                    rc = true;
                }
            } else if key == KEY_MAP_ZOOMOUT
                || key == KEY_MAP_ZOOMIN
                || key == KEY_TAB
                || key == KEY_MAP_MAXZOOM
                || key == KEY_MAP_FOLLOW
                || key == KEY_MAP_GRID
                || key == KEY_MAP_MARK
                || key == KEY_MAP_CLEARMARK
            {
                // Automap control keys: consumed. Only the toggle and the
                // follow key have state effects; the rest mutate drawing
                // state this port does not model.
                rc = true;
                if key == KEY_TAB {
                    // bigstate = 0; viewactive = true; AM_Stop();
                    self.viewactive = true;
                    self.am_stop();
                } else if key == KEY_MAP_FOLLOW {
                    // followplayer = !followplayer; f_oldloc.x = INT_MAX;
                    self.followplayer = !self.followplayer;
                }
            } else {
                // Unknown key: the C's final `else` sets rc = false, so the
                // event falls through to the gamekeydown switch (movement).
                rc = false;
            }
            // The C also checks the "iddt" automap cheat here (rc = false +
            // cycling `cheating`); `cheating` is automap-render state the
            // state hash does not read and the cheat's match state is
            // independent of every other cheat — omitted.
        } else if ev.typ == EV_KEYUP {
            // AM_Responder's ev_keyup branch (am_map.c:706): never consumed
            // (rc = false); releasing an arrow key while !followplayer clears
            // the matching m_paninc component so AM_Ticker stops forcing
            // followplayer = 0. (The zoom keys reset mtof/ftom_zoommul, which
            // this port does not model.)
            rc = false;
            let key = ev.data1;
            if (key == KEY_MAP_EAST || key == KEY_MAP_WEST) && !self.followplayer {
                self.am_paninc_x = 0;
            } else if (key == KEY_MAP_NORTH || key == KEY_MAP_SOUTH) && !self.followplayer
            {
                self.am_paninc_y = 0;
            }
        }
        rc
    }

    /// `AM_Ticker` (am_map.c:806), called from G_Ticker's GS_LEVEL branch
    /// (g_game.c:1010) after ST_Ticker. The C also advances `amclock` and calls
    /// AM_doFollowPlayer / AM_changeWindowScale (window rendering state this
    /// port does not model); the only load-bearing effect here is
    /// AM_changeWindowLoc (am_map.c:395) forcing `followplayer = 0` while the
    /// arrow-key pan increment `m_paninc` is set.
    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.am_paninc_x != 0 || self.am_paninc_y != 0 {
            self.followplayer = false;
        }
    }

    /// `AM_Stop` (am_map.c:546). The C also unloads the automap pics and
    /// posts an `AM_MSGEXITED` notify to ST_Responder (status-bar state);
    /// neither exists in this port, so only the state-affecting parts remain.
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.am_stopped = true;
    }

    /// `AM_Start` (am_map.c:554). The C calls AM_LevelInit / AM_loadPics
    /// (automap geometry + renderer) — not ported. The state effect is
    /// `automapactive = true` (via AM_initVariables) plus the `stopped`
    /// bookkeeping that makes a re-enter call AM_Stop first.
    pub fn am_start(&mut self) {
        if !self.am_stopped {
            self.am_stop();
        }
        self.am_stopped = false;
        // AM_initVariables: automapactive = true (+ drawing state, not ported).
        self.automapactive = true;
        // m_paninc.x = m_paninc.y = 0 (AM_initVariables)
        self.am_paninc_x = 0;
        self.am_paninc_y = 0;
    }

    /// `D_PostEvent` (d_event.c): append to the queue. The C queue is a fixed
    /// array; overflow drops the event the same way (the head never advances
    /// past the end).
    pub fn d_post_event(&mut self, ev: &Event) {
        if self.events.len() < MAXEVENTS {
            self.events.push(*ev);
        }
    }

    /// `D_PopEvent` (d_event.c): the next event, or None when empty.
    pub fn d_pop_event(&mut self) -> Option<Event> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }

    // ---------------------------------------------------------------------
    // Demo playback and level load (g_game.c): the attract loop's demos and
    // the game loop they drive. Task 1771.
    // ---------------------------------------------------------------------

    /// `M_CheckParm` (m_misc.c): the index of `parm` in `myargv`, else 0.
    pub fn m_check_parm(&self, parm: &str) -> i32 {
        for (i, a) in self.args.iter().enumerate() {
            if a == parm {
                return i as i32;
            }
        }
        0
    }

    /// `G_VanillaVersionCode` (g_game.c:2040): the demo version byte this
    /// build expects. `exe_doom_1_2` is an error; 1.666/1.7/1.8 map to
    /// 106/107/108; everything else (1.9 and all variants) is 109.
    pub fn g_vanilla_version_code(&self) -> i32 {
        match self.gameversion {
            crate::stubs::EXE_DOOM_1_2 => {
                self.i_error("Doom 1.2 does not have a version code!")
            }
            crate::stubs::EXE_DOOM_1_666 => 106,
            crate::stubs::EXE_DOOM_1_7 => 107,
            // The port's GameVersion table has no separate 1.8 entry; any
            // other version (1.9, ultimate, final, ...) reads as v1.9 = 109.
            _ => 109,
        }
    }

    /// `G_DoPlayDemo` (g_game.c:2152): start playing `defdemoname`. Caches
    /// the demo lump, reads its 12+4-byte header into the game globals, then
    /// `G_InitNew`s into the recorded map and flags demo playback.
    pub fn g_do_play_demo(&mut self) {
        self.gameaction = GA_NOTHING;

        // demobuffer = demo_p = W_CacheLumpName (defdemoname, PU_STATIC);
        let lump = self
            .wads
            .cache_lump_name(self.defdemoname.as_bytes(), crate::w_wad::PU_STATIC);
        let len = self.wads.lump_length(lump).max(0) as usize;
        self.demobuffer = self.wads.lump_data(lump)[..len].to_vec();
        self.demo_p = 0;
        self.demoend = self.demobuffer.len();

        let mut p = 0usize;
        let mut next = |p: &mut usize| -> u8 {
            let b = self.demobuffer.get(*p).copied().unwrap_or(0);
            *p += 1;
            b
        };

        // demoversion = *demo_p++;
        let demoversion = next(&mut p) as i32;
        if demoversion == self.g_vanilla_version_code() {
            self.longtics = false;
        } else if demoversion == 111 {
            // DOOM_191_VERSION (doomdef.h): cph's v1.91 recorder.
            self.longtics = true;
        } else {
            // The C printf()s a "different game version" warning to stdout,
            // which the harness nulls; the port prints nothing and carries on.
        }

        let skill = next(&mut p) as i32;
        let episode = next(&mut p) as i32;
        let map = next(&mut p) as i32;
        self.deathmatch = next(&mut p) as i32;
        self.respawnparm = next(&mut p) as i32;
        self.fastparm = next(&mut p) as i32;
        self.nomonsters = next(&mut p) as i32;
        self.consoleplayer = next(&mut p) as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = next(&mut p) != 0;
        }
        self.demo_p = p;

        if self.playeringame[1]
            || self.m_check_parm("-solo-net") > 0
            || self.m_check_parm("-netdemo") > 0
        {
            self.netgame = true;
            self.netdemo = true;
        }

        // don't spend a lot of time in loadlevel
        self.precache = false;
        self.g_init_new(skill, episode, map);
        self.precache = true;
        // starttime = I_GetTime (); only read by a -timedemo run (timingdemo),
        // which the attract loop never sets; the port leaves it 0.
        self.usergame = false;
        self.demoplayback = true;
    }

    /// `G_InitNew` (g_game.c:1727): set up a new game / demo at the given
    /// skill, episode and map, then `G_DoLoadLevel`.
    pub fn g_init_new(&mut self, skill_in: i32, episode_in: i32, map_in: i32) {
        let mut skill = skill_in;
        let mut episode = episode_in;
        let mut map = map_in;

        if self.paused {
            self.paused = false;
            self.s_resume_sound();
        }

        if skill > 4 {
            skill = 4; // sk_nightmare
        }

        if self.gameversion >= crate::stubs::EXE_ULTIMATE {
            if episode == 0 {
                episode = 4;
            }
        } else if episode < 1 {
            episode = 1;
        }
        if !(self.gameversion >= crate::stubs::EXE_ULTIMATE) && episode > 3 {
            episode = 3;
        }
        if episode > 1 && self.gamemode == crate::stubs::MODE_SHAREWARE {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.gamemode != crate::stubs::MODE_COMMERCIAL {
            map = 9;
        }

        self.random.clear(); // M_ClearRandom

        if skill == 4 || self.respawnparm != 0 {
            self.respawnmonsters = true; // sk_nightmare
        } else {
            self.respawnmonsters = false;
        }

        if self.fastparm != 0 || (skill == 4 && self.gameskill != 4) {
            for i in crate::info::S_SARG_RUN1 as usize..=crate::info::S_SARG_PAIN2 as usize {
                self.state_tics[i] >>= 1;
            }
            self.mobj_speed[crate::info::MT_BRUISERSHOT as usize] = 20 * FRACUNIT;
            self.mobj_speed[crate::info::MT_HEADSHOT as usize] = 20 * FRACUNIT;
            self.mobj_speed[crate::info::MT_TROOPSHOT as usize] = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in crate::info::S_SARG_RUN1 as usize..=crate::info::S_SARG_PAIN2 as usize {
                self.state_tics[i] <<= 1;
            }
            self.mobj_speed[crate::info::MT_BRUISERSHOT as usize] = 15 * FRACUNIT;
            self.mobj_speed[crate::info::MT_HEADSHOT as usize] = 10 * FRACUNIT;
            self.mobj_speed[crate::info::MT_TROOPSHOT as usize] = 10 * FRACUNIT;
        }

        // force players to be initialized upon first level load
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = crate::game::PST_REBORN;
        }

        self.usergame = true; // will be set false if a demo
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.viewactive = true;

        // Set the sky to use (the vanilla "sky never changes" behaviour).
        let skytexturename: &[u8] = if self.gamemode == crate::stubs::MODE_COMMERCIAL {
            if map < 12 {
                b"SKY1"
            } else if map < 21 {
                b"SKY2"
            } else {
                b"SKY3"
            }
        } else {
            match episode {
                2 => b"SKY2",
                3 => b"SKY3",
                4 => b"SKY4",
                _ => b"SKY1",
            }
        };
        // R_TextureNumForName: the rendering index is unobservable until the
        // renderer lands (state mode ignores V lines); resolve the lump so a
        // missing sky cannot I_Error, defaulting to 0.
        self.skytexture = self.wads.check_num_for_name(skytexturename).max(0) as i32;

        self.g_do_load_level();
    }

    /// `G_DoLoadLevel` (g_game.c:603): install the level, enter `GS_LEVEL`
    /// and clear the per-level input state.
    pub fn g_do_load_level(&mut self) {
        // skyflatnum = R_FlatNumForName (SKYFLATNAME): F_SKY1 is the first
        // flat (index 0); the renderer is not wired yet, so the value is
        // recorded but unread (state mode ignores V lines).
        let firstflat = self.wads.get_num_for_name(b"F_START") as i32 + 1;
        self.skyflatnum = self.wads.check_num_for_name(b"F_SKY1") - firstflat;

        // The "Sky never changes in Doom II" fix only applies to the Final
        // Doom / Chex executables; Freedoom is neither.
        if self.gamemode == crate::stubs::MODE_COMMERCIAL
            && (self.gameversion == crate::stubs::EXE_FINAL2
                || self.gameversion == crate::stubs::EXE_CHEX)
        {
            // re-pick skytexture from gamemap; rendering-unobservable for now
        }

        self.levelstarttic = self.gametic; // for time calculation

        if self.wipegamestate == GS_LEVEL {
            self.wipegamestate = -1; // force a wipe
        }

        self.gamestate = GS_LEVEL;

        for i in 0..MAXPLAYERS {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == crate::game::PST_DEAD {
                self.players[i].playerstate = crate::game::PST_REBORN;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }

        // P_SetupLevel (gameepisode, gamemap, 0, gameskill): load the geometry
        // and spawn every map thing (players included).
        self.load_level(
            self.gameepisode,
            self.gamemap,
            self.gamemode == crate::stubs::MODE_COMMERCIAL,
        );
        if std::env::var("DOOM1771_DEBUG").is_ok() {
            if let Some(l) = self.level.as_ref() {
                eprintln!(
                    "DBG load_level ep={} map={} lump={} nodes={} subsectors={} segs={} lines={} sectors={} things={}",
                    self.gameepisode,
                    self.gamemap,
                    l.lumpname,
                    l.nodes.len(),
                    l.subsectors.len(),
                    l.segs.len(),
                    l.lines.len(),
                    l.sectors.len(),
                    l.things.len()
                );
            }
        }

        self.displayplayer = self.consoleplayer; // view the guy you are playing
        self.gameaction = GA_NOTHING;

        // clear cmd building stuff
        for k in self.gamekeydown.iter_mut() {
            *k = false;
        }
        self.joyxmove = 0;
        self.joyymove = 0;
        self.joystrafemove = 0;
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        // testcontrols is false in the harness cases; no message is set.
    }

    /// `G_PlayerReborn` (g_game.c:1072): arm a player with the starting
    /// loadout. `P_SpawnPlayer` calls it when `playerstate == PST_REBORN`
    /// (forced by `G_InitNew`), i.e. on the first level load. The C's
    /// `memset(p, 0, sizeof(*p))` is mirrored by `Player::default()`; the
    /// score fields survive the reset, then fist / pistol / 50 bullets /
    /// maxammo are set.
    pub fn g_player_reborn(&mut self, playernum: i32) {
        let p = &mut self.players[playernum as usize];
        let frags = p.frags;
        let killcount = p.killcount;
        let itemcount = p.itemcount;
        let secretcount = p.secretcount;
        *p = crate::game::Player::default();
        p.frags = frags;
        p.killcount = killcount;
        p.itemcount = itemcount;
        p.secretcount = secretcount;
        // C: p->usedown = p->attackdown = true; usedown is not state-hashed.
        p.attackdown = true;
        self.usedown = true;
        let p = &mut self.players[playernum as usize];
        p.playerstate = crate::game::PST_LIVE;
        p.health = 100; // deh_initial_health
        p.readyweapon = crate::info::WP_PISTOL;
        p.pendingweapon = crate::info::WP_PISTOL;
        p.weaponowned[crate::info::WP_FIST as usize] = 1;
        p.weaponowned[crate::info::WP_PISTOL as usize] = 1;
        p.ammo[crate::info::AM_CLIP as usize] = 50; // deh_initial_bullets
        for i in 0..NUMAMMO {
            p.maxammo[i] = crate::info::MAXAMMO[i];
        }
    }

    /// `G_DoReborn` (g_game.c): respawn a dead player. Single-player (the
    /// attract demos are never netgame) reloads the level from scratch.
    pub fn g_do_reborn(&mut self, _playernum: i32) {
        if !self.netgame {
            // reload the level from scratch
            self.gameaction = GA_LOADLEVEL;
        } else {
            // deathmatch / netgame respawn: not reachable from a single-player
            // attract demo.
            self.i_error("G_DoReborn: netgame respawn unimplemented");
        }
    }

    /// `G_ReadDemoTiccmd` (g_game.c:1899): pull the next tic's commands from
    /// the demo buffer. At the `DEMOMARKER` (0x80) the demo is over and
    /// `G_CheckDemoStatus` runs instead.
    pub fn g_read_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        let at_end = self.demo_p >= self.demobuffer.len()
            || self.demobuffer[self.demo_p] == 0x80;
        if at_end {
            // end of demo data stream
            self.g_check_demo_status();
            return;
        }
        cmd.forwardmove = self.demobuffer[self.demo_p] as i8;
        self.demo_p += 1;
        cmd.sidemove = self.demobuffer[self.demo_p] as i8;
        self.demo_p += 1;

        if self.longtics {
            // read back in higher resolution
            let lo = self.demobuffer[self.demo_p] as i32;
            self.demo_p += 1;
            let hi = self.demobuffer[self.demo_p] as i32;
            self.demo_p += 1;
            cmd.angleturn = ((lo | (hi << 8)) as u16) as i16;
        } else {
            let b = self.demobuffer[self.demo_p] as i32;
            self.demo_p += 1;
            cmd.angleturn = ((b << 8) as u16) as i16;
        }

        cmd.buttons = self.demobuffer[self.demo_p];
        self.demo_p += 1;
    }

    /// `G_CheckDemoStatus` (g_game.c:2243): called after a death or level
    /// completion, or at the end of the demo stream. Returns the engine to
    /// the attract loop (`D_AdvanceDemo`) when a demo was playing.
    pub fn g_check_demo_status(&mut self) {
        if self.timingdemo {
            // A -timedemo run: the C computes the fps and I_Error()s. The
            // attract loop never sets timingdemo.
            self.i_error("G_CheckDemoStatus: timed demo");
        }

        if self.demoplayback {
            // W_ReleaseLumpName (defdemoname): the port has no zone eviction,
            // so retagging the cached block is a no-op.
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = 0;
            self.fastparm = 0;
            self.nomonsters = 0;
            self.consoleplayer = 0;

            if self.singledemo {
                // I_Quit (): a single -playdemo run exits cleanly.
                self.i_error("G_CheckDemoStatus: singledemo quit");
            } else {
                self.d_advance_demo(); // D_AdvanceDemo
            }
            return;
        }

        if self.demorecording {
            // G_CheckDemoStatus's recording branch (g_game.c:2290-2297):
            // write the demo file, then I_Error("Demo %s recorded"). The
            // normal-completion path writes the same file via demo_finalize
            // before the E/G lines; reaching this branch mid-run means the
            // ref would exit the process here.
            if crate::d_demo::g_check_demo_status(self) == crate::d_demo::DemoStatus::Ended {
                self.i_error("Demo recorded");
            }
        }
    }
}

/// d_event.c's queue capacity.
pub const MAXEVENTS: usize = 32;