//! `d_main.c` + `d_iwad.c` + `d_mode.c` + `w_main.c`: the engine
//! orchestration — `D_DoomMain`'s title path, `D_DoomLoop`,
//! `doomgeneric_Tick`, `D_Display`, the title-page flow, IWAD identification
//! and the game description. The `Engine` struct also carries the state the
//! harness's `state_hash` reads (gametic, gamestate, players, thinkers,
//! sectors, the random indexes), so the runner can hash it directly.
//!
//! The boot order below is the C's, in the C's order; steps that are silent
//! at the title screen are stubbed in `stubs.rs` with a note about what the
//! C really does.

use crate::game::*;
use crate::hu::Hu;
use crate::m_random::Random;
use crate::p_maputl::{DivLine, Intercept, MAXINTERCEPTS};
use crate::p_setup::Level;
use crate::r_bsp::{ClipRange, DrawSeg};
use crate::r_data::RData;
use crate::sound::{Channel, MusicInfo, NUMMUSIC, NUMSFX, SNDDEVICE_SB};
use crate::stubs::*;
use crate::w_wad::Wads;
use crate::video::Video;
use crate::Platform;

// `Wads` and the sound module call this as a free function (the C's
// I_Error is one too).
pub use crate::stubs::i_error;

/// The attached platform, as a `&mut dyn Platform`. A macro rather than a
/// method so the borrow is of the `plat` field alone: a method taking
/// `&mut self` would block every other field access in the same expression.
#[macro_export]
macro_rules! plat {
    ($e:expr) => {
        $e.plat.as_mut().expect("Engine: no platform attached").as_mut()
    };
}

/// Every global the title path touches, in one struct. Field comments give
/// the C declaration they mirror.
pub struct Engine {
    // ---- m_argv.c ----
    /// `myargv` (the case's argv: ["doom", "-iwad", <path>, ...]).
    pub args: Vec<String>,

    // ---- w_wad.c / v_video.c / m_random.c ----
    pub wads: Wads,
    pub video: Video,
    pub random: Random,

    // ---- the machine ----
    /// The platform the engine drives itself through, installed by
    /// [`Engine::attach_platform`] before `doom_main`. Every `DG_*` /
    /// `Snd_*` / `Mus_*` call goes through it, so level-play code that has
    /// no platform parameter of its own (`p_mobj`, `p_map`, `hu`) can still
    /// reach sound. [`plat!`] is the accessor.
    pub plat: Option<Box<dyn Platform>>,

    // ---- i_timer.c ----
    /// `basetime` — latched by the first I_GetTimeMS.
    pub basetime: u32,
    pub timer_started: bool,

    // ---- d_loop.c ----
    /// `new_sync` (false: D_StartNetGame's non-ORIGCODE branch).
    pub new_sync: bool,
    /// `ticdup` (1).
    pub ticdup: i32,
    /// `lasttime` — NetUpdate's high-water mark.
    pub lasttime: i32,
    /// `skiptics` — NetUpdate's catch-down counter (static in the C).
    pub skiptics: i32,
    /// TryRunTics' `entertic` high-water mark (static in the C).
    pub oldentertics: i32,
    /// `singletics` (false).
    pub singletics: bool,
    /// `drone` (false — never a network drone here).
    pub drone: bool,
    /// `local_playeringame[NET_MAXPLAYERS]`.
    pub local_playeringame: [bool; NET_MAXPLAYERS],
    /// `player_class` (PLAYER_FIST? — set by D_StartNetGame's settings;
    /// unobservable at the title screen).
    pub player_class: i32,

    // ---- d_net.c ----
    /// `netcmds[MAXPLAYERS]` — RunTic publishes the tic's commands here.
    pub netcmds: [TicCmd; MAXPLAYERS],

    // ---- g_game.c globals ----
    /// `gamestate` — GS_LEVEL (0) until D_DoAdvanceDemo sets GS_DEMOSCREEN.
    pub gamestate: i32,
    pub gameaction: i32,
    pub gameskill: i32,
    /// `fastparm` (g_game.c): the -fast cheat / skill default.
    pub fastparm: bool,
    /// `states[].tics` and `mobjinfo[].speed` as G_InitNew's -fast / nightmare
    /// adjustment mutates them (the const tables hold the initial values).
    pub state_tics: Vec<i32>,
    pub mobj_speed: Vec<i32>,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub paused: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub usergame: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub viewactive: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub playeringame: [bool; MAXPLAYERS],
    pub players: Vec<Player>,
    pub turbodetected: [bool; MAXPLAYERS],
    /// `forwardmove` / `sidemove` (g_game.c:156): the per-speed movement
    /// tables; the -turbo parm scales them at start-up (d_main.c:1333).
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub consoleplayer: i32,
    pub displayplayer: i32,
    /// `localplayer` (0).
    pub localplayer: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    /// `numlinespecials` / `linespeciallist` (p_spec.c): linedefs with
    /// special 48 (firstcol scroll+), collected by `P_SpawnSpecials`.
    pub numlinespecials: i32,
    pub linespeciallist: Vec<usize>,
    pub demoname: String,
    pub demorecording: bool,
    pub longtics: bool,
    pub lowres_turn: bool,
    /// g_game.c G_BuildTiccmd's `static signed short carry`.
    pub lowres_carry: i16,
    pub demoplayback: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    /// `defdemoname` (g_game.c): the demo queued by `G_DeferedPlayDemo`.
    pub defdemoname: String,
    /// `demolumpname` (d_main.c): the `-playdemo`/`-timedemo` selection —
    /// the last lump name of the added demo file, or the bare argv name
    /// when the file could not be added (the vanilla "-playdemo demo1"
    /// trick then resolves the IWAD's own DEMO1 lump).
    pub demolumpname: String,
    /// `demobuffer` / `demo_p` / `demoend` (g_game.c): the cached demo lump
    /// and the read cursor. `demobuffer` is empty when no demo is loaded.
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoend: usize,
    /// `vanilla_demo_limit` (g_game.c, init false here): the 128-tic demo cap.
    pub vanilla_demo_limit: bool,
    /// `respawnparm` / `nomonsters` (g_game.c): set from the demo header.
    pub respawnparm: bool,
    pub nomonsters: bool,
    /// `skyflatnum` / `skytexture` (r_main.c): set by `G_DoLoadLevel` /
    /// `G_InitNew`.
    pub skyflatnum: i32,
    pub skytexture: i32,
    /// `starttime` (g_game.c): `I_GetTime()` when a timing demo began.
    pub starttime: i32,
    /// `precache` (g_game.c:141): "if true, load all graphics at start" —
    /// the C global defaults to TRUE. Demo init toggles it false around
    /// `G_InitNew` (g_game.c:2208-2210, mirrored in game.rs); when true,
    /// `P_SetupLevel` calls `R_PrecacheLevel` (p_setup.c:835).
    pub precache: bool,
    pub testcontrols: bool,
    pub testcontrols_mousespeed: i32,
    /// `gametic` / `maketic` (d_loop.c's static `maketic`).
    pub gametic: i32,
    pub maketic: i32,
    /// `ticdata[BACKUPTICS]` (d_loop.c's static).
    pub ticdata: Vec<TicCmdSet>,
    /// `consistancy[MAXPLAYERS][BACKUPTICS]`.
    pub consistancy: Vec<Vec<u8>>,
    /// g_game.c's `oldgamestate` (init 0 = GS_LEVEL) — distinct from
    /// D_Display's static `oldgamestate` (-1).
    pub oldgamestate: i32,
    /// `gamekeydown[NUMKEYS]`.
    pub gamekeydown: Vec<bool>,
    pub turnheld: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub joybuttons: Vec<bool>,
    pub savegameslot: i32,
    /// `savedescription[32]`.
    pub savedescription: [u8; 32],
    pub next_weapon: i32,
    pub timelimit: i32,

    // ---- i_input.c ----
    /// `shiftdown`.
    pub shiftdown: i32,

    // ---- d_event.c ----
    /// The event queue.
    pub events: Vec<Event>,

    // ---- m_menu.c ----
    pub menuactive: bool,
    pub item_on: i16,
    pub last_on: i16,
    pub which_skull: i16,
    pub skull_anim_counter: i16,
    pub screen_size: i32,
    pub message_to_print: i32,
    pub message_string: Option<String>,
    pub quick_save_slot: i32,
    pub inhelpscreens: bool,
    pub message_last_menu_active: bool,
    /// `screenblocks` (m_menu.c:78 init 10; M_Init reads it).
    pub screenblocks: i32,
    /// `currentMenu` — an index into [`Engine::menus`] (the C's pointer).
    pub current_menu: usize,
    /// The nine `menu_t` tables. `M_Init` mutates MainDef/EpiDef/NewDef,
    /// `M_DrawReadThis1` mutates ReadDef1's x/y, and every routine writes
    /// `lastOn`, so they live here rather than in a const table.
    pub menus: Vec<crate::menu::MenuDef>,
    /// `messageRoutine` — the C's `void (*)(int)`.
    pub message_routine: Option<crate::menu::MessageRoutine>,
    /// `messageNeedsInput`.
    pub message_needs_input: bool,
    /// `saveStringEnter` / `saveSlot` / `saveCharIndex` / `saveOldString`.
    pub save_string_enter: i32,
    pub save_slot: i32,
    pub save_char_index: i32,
    pub save_old_string: [u8; crate::menu::SAVESTRINGSIZE],
    /// `savegamestrings[10][SAVESTRINGSIZE]`.
    pub savegamestrings: Vec<[u8; crate::menu::SAVESTRINGSIZE]>,
    /// `epi` (M_Episode's episode index).
    pub epi: i32,
    /// `usegamma` (M_Responder's gamma toggle).
    pub usegamma: i32,
    /// `mouseSensitivity` (init 5, m_controls.c).
    pub mouse_sensitivity: i32,
    /// `detailLevel` (init 0).
    pub detail_level: i32,
    /// `devparm` (W_ParseCommandLine sets it from -devparm).
    pub devparm: bool,
    /// `vanilla_keyboard_mapping` (init true).
    pub vanilla_keyboard_mapping: bool,
    /// `endstring[160]` / `tempstring[80]`.
    pub endstring: Vec<u8>,
    pub tempstring: Vec<u8>,
    /// `d_skill` / `d_episode` / `d_map` (G_DeferedInitNew).
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    /// `savename[256]` (G_LoadGame's destination).
    pub savename: Vec<u8>,
    /// `savegamedir` (d_main.c; M_GetSaveGameDir's result).
    pub savegamedir: Vec<u8>,
    /// M_Responder's statics: `joywait`, `mousewait`, `mousey`, `lasty`,
    /// `mousex`, `lastx`. Prefixed `menu_` because i_input.c already owns
    /// `mousex`/`mousey`.
    pub joy_wait: i32,
    pub mouse_wait: i32,
    pub menu_mousey: i32,
    pub lasty: i32,
    pub menu_mousex: i32,
    pub lastx: i32,

    // ---- s_sound.c / i_sound.c ----
    /// s_sound.c's `sfxVolume` / `musicVolume` globals (init 8) — D_DoomMain
    /// passes `sfxVolume*8, musicVolume*8` to S_Init.
    pub sfx_volume: i32,
    pub music_volume: i32,
    /// `snd_SfxVolume` (set by S_SetSfxVolume).
    pub snd_sfx_volume: i32,
    /// `snd_musicdevice` / `snd_sfxdevice` (init SNDDEVICE_SB).
    pub snd_musicdevice: i32,
    pub snd_sfxdevice: i32,
    /// The selected modules (i_sound.c's static pointers).
    pub sound_module: bool,
    pub music_module: bool,
    /// `mus_playing` (index into S_music, None = NULL).
    pub mus_playing: Option<usize>,
    /// `mus_paused` (static in s_sound.c).
    pub mus_paused: bool,
    /// `channels[snd_channels]` (Z_Malloc'd in S_Init).
    pub channels: Vec<Channel>,
    /// `S_sfx[NUMSFX]`'s runtime half (`usefulness`, `lumpnum`); the static
    /// half is [`S_SFX`](crate::sound::S_SFX).
    pub s_sfx: Vec<crate::sound::SfxRuntime>,
    /// `sfx_prefix` — the harness's `Snd_Init` flag, kept so
    /// `I_GetSfxLumpNum` can build the same lump name.
    pub sfx_prefix: bool,
    /// `S_music[NUMMUSIC]` (static table; lumpnum/data/handle cache).
    pub s_music: Vec<MusicInfo>,

    // ---- d_main.c ----
    /// `gamemode` / `gamemission` (d_mode.h enums).
    pub gamemode: i32,
    pub gamemission: i32,
    /// `gameversion` (set by InitGameVersion).
    pub gameversion: i32,
    /// `gamedescription` (char* in the C; the **T** line's title).
    pub gamedescription: String,
    /// `pagetic` / `pagename` (d_main.c's page flow).
    pub pagetic: i32,
    pub pagename: &'static str,
    pub demosequence: i32,
    pub advancedemo: bool,
    /// f_wipe.c's `wipegamestate` (init GS_DEMOSCREEN).
    pub wipegamestate: i32,
    /// f_wipe.c's `wipe_scr_start` / `wipe_scr_end` (I_ReadScreen copies of
    /// the outgoing and incoming screens, SCREENWIDTH*SCREENHEIGHT indices).
    /// Empty until the first wipe; the melt's pixel shuffling reads them.
    /// Rendering-only: not part of the state hash.
    pub wipe_scr_start: Vec<u8>,
    pub wipe_scr_end: Vec<u8>,
    /// `bfgedition` (false).
    pub bfgedition: bool,
    /// am_map.c's `automapactive` (false) — read by the state hash.
    pub automapactive: bool,
    /// am_map.c's `stopped` (AM_Start/AM_Stop) — tracks whether the automap
    /// was torn down, so a re-enter can call AM_Stop first (am_map.c:554).
    pub am_stopped: bool,
    /// am_map.c's `followplayer` (init 1, am_map.c:264): whether the automap
    /// follows the player. Toggled by the follow key; it decides whether the
    /// arrow keys pan the map (false) or fall through to player movement
    /// (true), so it changes which keydowns AM_Responder consumes.
    pub followplayer: bool,
    /// am_map.c's `m_paninc` (am_map.c:262): the automap pan increment set by
    /// the arrow keys while `!followplayer`. Only its zero/nonzero state is
    /// load-bearing here — AM_Ticker calls AM_changeWindowLoc while it is set,
    /// forcing `followplayer = 0` (am_map.c:399). The window offset it also
    /// updates (m_x/m_y) is rendering state this port does not model.
    pub am_paninc_x: i32,
    pub am_paninc_y: i32,
    /// The `st_stuff.c` cheat sequences (cht_CheckCheat match state), the
    /// port's equivalent of the C file-scope `cheatseq_t` globals.
    pub cheat_bank: crate::m_cheat::CheatBank,
    pub storedemo: bool,
    pub startloadgame: i32,
    pub autostart: bool,
    pub startskill: i32,
    pub startepisode: i32,
    pub startmap: i32,
    /// r_main.c's `setsizeneeded`.
    pub setsizeneeded: bool,
    /// D_Display's static `borderdrawcount`.
    pub borderdrawcount: i32,
    /// D_Display's static `oldgamestate` (init -1) — distinct from g_game's.
    pub display_oldgamestate: i32,
    /// i_system.c's `screensaver_mode`.
    pub screensaver_mode: bool,
    /// d_loop.c's `net_client_connected`.
    pub net_client_connected: bool,

    // ---- hu_stuff.c / hu_lib.c ----
    /// The heads-up display: STCFN font, widgets, message state and the
    /// chatmail queue (hu_stuff.c's statics).
    pub hu: Hu,
    /// r_main.c's view-window globals — `HUlib_eraseTextLine` reads them;
    /// `R_ExecuteSetViewSize` sets them (level play), so they are zero
    /// until then, matching the C's zero-initialised globals.
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    /// m_menu.c's `showMessages` (init 1) — `HU_Ticker` reads it.
    pub show_messages: bool,

    // ---- level state (empty at the title screen; the state hash reads it) ----
    /// The thinker list (thinkercap in the C). Empty: P_Init spawns none.
    pub thinkers: Vec<Thinker>,
    /// `activeplats[]` (p_local.h): thinker indices of the live plats, C's
    /// `MAXPLATS` slots (task 1771). `None` = free slot.
    pub activeplats: Vec<Option<u32>>,
    /// `activeceilings[]` (p_ceilng.c): thinker indices of the live
    /// ceilings, C's `MAXCEILINGS` slots. `None` = free slot.
    pub activeceilings: Vec<Option<u32>>,
    /// The sector list. Empty: no level is ever loaded.
    pub sectors: Vec<Sector>,
    /// `numsectors` (0).
    pub numsectors: i32,
    /// `leveltime` (0 at the title screen — only P_Ticker advances it).
    pub leveltime: i32,

    // ---- p_mobj.c / p_map.c / p_maputl.c / r_main.c (movement + view) ----
    /// The loaded level (`P_SetupLevel`). `None` at the title screen.
    pub level: Option<Level>,
    /// `blocklinks[bmapwidth*bmapheight]`: head of each blockmap cell's thing
    /// list (index into `thinkers`, -1 = NULL).
    pub blocklinks: Vec<i32>,
    /// `sector->thinglist` per sector (index into `thinkers`, -1 = NULL).
    pub sector_thinglist: Vec<i32>,
    /// `validcount` (p_maputl.c).
    pub validcount: i32,
    /// `onground` (p_user.c).
    pub onground: bool,
    /// `intercepts[MAXINTERCEPTS]` (p_maputl.c).
    pub intercepts: Vec<Intercept>,
    /// `intercept_p` (p_maputl.c).
    pub intercept_p: usize,
    /// `trace` (p_maputl.c's divline_t).
    pub trace: DivLine,
    /// `earlyout` (PT_EARLYOUT, p_maputl.c).
    pub earlyout: bool,
    /// `opentop`/`openbottom`/`openrange`/`lowfloor` (P_LineOpening).
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    /// P_CheckPosition / P_TryMove scratch (p_map.c).
    pub tmbbox: [i32; 4],
    pub tmthing: Option<u32>,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub floatok: bool,
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    /// P_SlideMove scratch (p_map.c).
    pub leadx: i32,
    pub leady: i32,
    pub trailx: i32,
    pub traily: i32,
    pub bestslidefrac: i32,
    pub secondslidefrac: i32,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: Option<u32>,
    pub tmxmove: i32,
    pub tmymove: i32,
    /// P_AimLineAttack / P_LineAttack scratch (p_map.c).
    pub linetarget: Option<u32>,
    pub shootthing: Option<u32>,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    /// P_UseLines (p_map.c).
    pub usething: Option<u32>,
    /// P_RadiusAttack (p_map.c).
    pub bombspot: Option<u32>,
    pub bombsource: Option<u32>,
    /// `buttonlist[MAXBUTTONS]` (p_switch.c): running wall-switch timers.
    pub buttonlist: [crate::p_spec::Button; crate::p_spec::MAXBUTTONS],
    pub bombdamage: i32,
    /// P_ChangeSector (p_map.c).
    pub crushchange: bool,
    pub nofit: bool,
    /// r_main.c view globals (R_SetupFrame / R_ExecuteSetViewSize).
    pub viewangleoffset: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    pub framecount: i32,
    pub viewx: i32,
    pub viewy: i32,
    pub viewz: i32,
    pub viewangle: i32,
    pub viewcos: i32,
    pub viewsin: i32,
    pub viewplayer: Option<u32>,
    pub detailshift: i32,
    pub clipangle: i32,
    pub setblocks: i32,
    pub setdetail: i32,
    pub scaledviewwidth: i32,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<i32>,
    // ---- renderer per-frame state (task 1908 M1) ----
    // C keeps these as file-scope globals (r_bsp.c:41-85, r_segs.c:39-72);
    // the port's convention is Engine fields.
    /// `curline`/`sidedef`/`linedef`/`frontsector`/`backsector`
    /// (r_bsp.c:41-45): traversal cursors — level indices.
    pub curline: Option<usize>,
    pub sidedef: Option<usize>,
    pub linedef: Option<usize>,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    /// `drawsegs[MAXDRAWSEGS]` / `ds_p` (r_bsp.c:47-48).
    pub drawsegs: Vec<DrawSeg>,
    pub ds_p: usize,
    /// `solidsegs[MAXSEGS]` / `newend` (r_bsp.c:75-77).
    pub solidsegs: Vec<ClipRange>,
    pub newend: usize,
    /// `rw_angle1` (r_bsp.c:53): the seg's first-vertex angle.
    pub rw_angle1: u32,
    /// `sscount` (r_state.h:117): subsectors visited this frame.
    pub sscount: i32,
    /// `extralight` (r_state.h:113): the viewed player's extralight (M3).
    pub extralight: i32,
    /// The `rw_*` scratch and world heights (r_segs.c:39-72).
    pub rw_x: i32,
    pub rw_stopx: i32,
    pub rw_scale: i32,
    pub rw_scalestep: i32,
    pub rw_distance: i32,
    pub rw_normalangle: u32,
    pub rw_offset: i32,
    pub rw_centerangle: u32,
    pub rw_midtexturemid: i32,
    pub rw_toptexturemid: i32,
    pub rw_bottomtexturemid: i32,
    pub worldtop: i32,
    pub worldbottom: i32,
    pub worldhigh: i32,
    pub worldlow: i32,
    pub markfloor: bool,
    pub markceiling: bool,
    pub segtextured: bool,
    /// `midtexture`/`toptexture`/`bottomtexture` (r_segs.c:46-48):
    /// translated texture indices (0 = none); `maskedtexture` is a
    /// boolean (r_segs.c:45).
    pub midtexture: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub maskedtexture: bool,
    // ---- renderer plane/span state (task 1908 M2) ----
    // C keeps these as file-scope globals (r_plane.c:37-86, r_draw.c's
    // ds_* state); the port's convention is Engine fields.
    /// `visplanes[MAXVISPLANES]` / `lastvisplane` (r_plane.c:45-47).
    pub visplanes: Vec<crate::r_plane::VisPlane>,
    pub lastvisplane: usize,
    /// `floorplane` / `ceilingplane` (r_plane.c:48-49): the visplane the
    /// traversal is currently marking — level indices into `visplanes`.
    pub floorplane: Option<usize>,
    pub ceilingplane: Option<usize>,
    /// `openings[MAXOPENINGS]` / `lastopening` (r_plane.c:52-54):
    /// MAXOPENINGS = SCREENWIDTH*64 = 20480.
    pub openings: Vec<i16>,
    pub lastopening: usize,
    /// `floorclip` / `ceilingclip` (r_plane.c:62-63): per-column clip,
    /// C `short[SCREENWIDTH]`.
    pub floorclip: Vec<i16>,
    pub ceilingclip: Vec<i16>,
    /// `spanstart` / `spanstop` (r_plane.c:69-70).
    pub spanstart: Vec<i32>,
    pub spanstop: Vec<i32>,
    /// `planeheight` (r_plane.c:76).
    pub planeheight: i32,
    /// `yslope[SCREENHEIGHT]` / `distscale[SCREENWIDTH]` (r_plane.c:78-79),
    /// built by `R_ExecuteSetViewSize`.
    pub yslope: Vec<i32>,
    pub distscale: Vec<i32>,
    /// `basexscale` / `baseyscale` (r_plane.c:80-81).
    pub basexscale: i32,
    pub baseyscale: i32,
    /// `cachedheight`/`cacheddistance`/`cachedxstep`/`cachedystep`
    /// (r_plane.c:83-86): R_MapPlane's per-row cache.
    pub cachedheight: Vec<i32>,
    pub cacheddistance: Vec<i32>,
    pub cachedxstep: Vec<i32>,
    pub cachedystep: Vec<i32>,
    /// `planezlight` (r_plane.c:75): C is a `lighttable_t**` row pointer;
    /// the port stores the row index into `zlight` (None = unset).
    pub planezlight: Option<usize>,
    /// `zlight[LIGHTLEVELS][MAXLIGHTZ]` (r_main.c:102), built by
    /// `R_InitLightTables`. C stores `colormaps + level*256` pointers;
    /// the port stores the byte offset `level*256` into the cached
    /// COLORMAP lump (the draw layer adds the base).
    pub zlight: Vec<Vec<i32>>,
    /// `scalelight[LIGHTLEVELS][MAXLIGHTSCALE]` (r_main.c:100), built by
    /// `R_ExecuteSetViewSize`; same offset representation as `zlight`.
    pub scalelight: Vec<Vec<i32>>,
    /// `spritelights` (r_things.c:33): the light-table row `R_AddSprites`
    /// picks per sector (a `scalelight` row — same offset representation);
    /// `R_ProjectSprite` indexes it by `xscale >> (LIGHTSCALESHIFT -
    /// detailshift)`. Empty until the first `R_AddSprites` of a frame.
    pub spritelights: Vec<i32>,
    /// `pspritescale` / `pspriteiscale` (r_main.c:718-719).
    pub pspritescale: i32,
    pub pspriteiscale: i32,
    /// `skytexturemid` (r_sky.c:39): `R_InitSkyMap` sets 100*FRACUNIT.
    pub skytexturemid: i32,
    /// `fixedcolormap` (r_main.c): a `lighttable_t*` override (invul);
    /// the port stores the colormap byte offset (None = NULL). The setter
    /// block lives in `R_SetupFrame` (M3).
    pub fixedcolormap: Option<i32>,
    /// The span-drawer state `R_MapPlane`/`R_DrawPlanes` fill and
    /// `R_DrawSpan` consumes (r_draw.c's `ds_*` globals). M2 computes
    /// them faithfully; the drawer itself lands with M3.
    pub ds_xfrac: i32,
    pub ds_yfrac: i32,
    pub ds_xstep: i32,
    pub ds_ystep: i32,
    /// `ds_colormap` (r_draw.c): byte offset into the cached COLORMAP
    /// lump (C: `lighttable_t*`).
    pub ds_colormap: i32,
    /// `mfloorclip[SCREENWIDTH]` (r_things.c file-scope):
    /// per-column floor clip for the masked draw (M4).
    pub mfloorclip: Vec<i32>,
    /// `mceilingclip[SCREENWIDTH]` (r_things.c file-scope) (M4).
    pub mceilingclip: Vec<i32>,
    /// `spryscale` (r_things.c): sprite vertical scale, fixed point (M4).
    pub spryscale: i32,
    /// `sprtopscreen` (r_things.c): fixed-point y of the sprite top (M4).
    pub sprtopscreen: i32,
    pub ds_y: i32,
    pub ds_x1: i32,
    pub ds_x2: i32,
    /// `dc_iscale` / `dc_texturemid` / `dc_x` / `dc_yl` / `dc_yh`
    /// (r_draw.c's column-drawer state): the sky path of `R_DrawPlanes`
    /// sets iscale/texturemid per plane and the column per pixel in M3.
    pub ds_iscale: i32,
    pub ds_texturemid: i32,
    pub ds_x: i32,
    pub ds_yl: i32,
    pub ds_yh: i32,
    /// `ds_source` (r_draw.c): C is `byte*` into a cached lump; the port
    /// stores the lump index.
    pub ds_source: Option<usize>,
    /// `dc_source` (r_draw.c): the resolved column bytes, copied at the
    /// colfunc call site (C holds a `byte*` into the texture lump; the
    /// port copies — same bytes, no lifetime tangle).
    pub dc_column: Vec<u8>,
    /// `walllights` (r_main.c): the `lighttable_t*` row the seg loop
    /// indexes — C holds a pointer into `scalelight[]` or
    /// `scalelightfixed[]`; the port holds a copy of the chosen row
    /// (read-only by index).
    pub walllights: Vec<i32>,
    /// `scalelightfixed[MAXLIGHTSCALE]` (r_main.c): the fixedcolormap row
    /// `R_SetupFrame` fills when the player has invulnerability/infrared.
    pub scalelightfixed: Vec<i32>,
    /// The seg loop's stepping state (r_segs.c:676-700 ->
    /// `R_RenderSegLoop`): `topfrac`/`bottomfrac` + per-row steps, and
    /// the two-sided wall's `pixhigh`/`pixlow` + steps.
    pub topfrac: i32,
    pub bottomfrac: i32,
    pub topstep: i32,
    pub bottomstep: i32,
    pub pixhigh: i32,
    pub pixhighstep: i32,
    pub pixlow: i32,
    pub pixlowstep: i32,
    /// r_data.c's caches (`R_InitData`) plus the render working state that
    /// exists for the renderer lane (tasks 1906-1908). Nothing reads it yet.
    pub rdata: RData,
    /// `itemrespawnque[ITEMQUESIZE]` / `itemrespawntime[ITEMQUESIZE]` /
    /// `iquehead` / `iquetail` (p_mobj.c): the dropped-item respawn queue.
    pub itemrespawnque: Vec<[i32; 5]>,
    pub itemrespawntime: Vec<i32>,
    pub iquehead: i32,
    pub iquetail: i32,
    /// `respawnmonsters` (g_game.c; nightmare respawns).
    pub respawnmonsters: bool,
    /// `modifiedgame` (w_main.c:32): set by `W_ParseCommandLine` when the
    /// command line carries `-file`/`-merge` options (d_main.c:1454). The
    /// port's `w_parse_command_line` rejects those options (`unimplemented`),
    /// so this stays false — the `R_InitSpriteDefs` branch that reads it
    /// (r_things.c:207) always takes the `patched = l` path, as it does on
    /// every check run.
    pub modifiedgame: bool,
    // ---- p_sight.c / p_enemy.c / p_pspr.c globals (task 1770) ----
    /// `sightzstart` (p_sight.c).
    pub sightzstart: i32,
    /// `strace` (p_sight.c's divline_t).
    pub strace: DivLine,
    /// `t2x` / `t2y` (p_sight.c).
    pub t2x: i32,
    pub t2y: i32,
    /// `sightcounts[2]` (p_sight.c): rejected / traced sight checks.
    pub sightcounts: [i32; 2],
    /// `swingx` / `swingy` (p_pspr.c): the weapon-swing offsets.
    pub swingx: i32,
    pub swingy: i32,
    /// `bulletslope` (p_pspr.c).
    pub bulletslope: i32,
    /// `soundtarget` (p_enemy.c): the mobj that made the noise.
    pub soundtarget: Option<u32>,
    /// `corpsehit` / `vileobj` / `viletryx` / `viletryy` (p_enemy.c).
    pub corpsehit: Option<u32>,
    pub vileobj: Option<u32>,
    pub viletryx: i32,
    pub viletryy: i32,
    /// `lastlook` (p_enemy.c): the player-scan cursor.
    pub lastlook: i32,
    /// `braintargets[32]` / `numbraintargets` / `braintargeton` (p_enemy.c).
    pub braintargets: Vec<u32>,
    pub numbraintargets: i32,
    pub braintargeton: i32,
    /// `A_BrainSpit`'s static `easy` toggle.
    pub brain_easy: bool,
}

impl Engine {
    /// Build the engine with every global at its C initial value.
    pub fn new(args: Vec<String>) -> Self {
        Self {
            args,
            wads: Wads::new(),
            video: Video::new(),
            random: Random::new(),
            plat: None,
            basetime: 0,
            timer_started: false,
            new_sync: false,
            ticdup: 1,
            lasttime: 0,
            skiptics: 0,
            oldentertics: 0,
            singletics: false,
            drone: false,
            local_playeringame: [false; NET_MAXPLAYERS],
            player_class: 0,
            netcmds: [TicCmd::default(); MAXPLAYERS],
            gamestate: GS_LEVEL,
            gameaction: GA_NOTHING,
            gameskill: 0,
            fastparm: false,
            state_tics: crate::info::STATES.iter().map(|s| s.tics).collect(),
            mobj_speed: crate::info::MOBJINFO.iter().map(|m| m.speed).collect(),
            gameepisode: 0,
            gamemap: 0,
            paused: false,
            sendpause: false,
            sendsave: false,
            usergame: false,
            timingdemo: false,
            nodrawers: false,
            viewactive: false,
            deathmatch: 0,
            netgame: false,
            playeringame: [false; MAXPLAYERS],
            players: vec![Player::default(); MAXPLAYERS],
            turbodetected: [false; MAXPLAYERS],
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
            consoleplayer: 0,
            displayplayer: 0,
            localplayer: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            numlinespecials: 0,
            linespeciallist: Vec::new(),
            demoname: String::new(),
            demorecording: false,
            longtics: false,
            lowres_turn: false,
            lowres_carry: 0,
            demoplayback: false,
            netdemo: false,
            singledemo: false,
            defdemoname: String::new(),
            demolumpname: String::new(),
            demobuffer: Vec::new(),
            demo_p: 0,
            demoend: 0,
            vanilla_demo_limit: false,
            respawnparm: false,
            nomonsters: false,
            skyflatnum: 0,
            skytexture: 0,
            starttime: 0,
            precache: true,
            testcontrols: false,
            testcontrols_mousespeed: 0,
            gametic: 0,
            maketic: 0,
            ticdata: vec![TicCmdSet::default(); BACKUPTICS],
            consistancy: vec![vec![0u8; BACKUPTICS]; MAXPLAYERS],
            oldgamestate: GS_LEVEL,
            gamekeydown: vec![false; NUMKEYS],
            turnheld: 0,
            mousex: 0,
            mousey: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            joybuttons: vec![false; MAX_JOY_BUTTONS],
            savegameslot: 0,
            savedescription: [0u8; 32],
            next_weapon: 0,
            timelimit: 0,
            shiftdown: 0,
            events: Vec::new(),
            menuactive: false,
            item_on: 0,
            last_on: 0,
            which_skull: 0,
            skull_anim_counter: 0,
            screen_size: 0,
            message_to_print: 0,
            message_string: None,
            quick_save_slot: 0,
            inhelpscreens: false,
            message_last_menu_active: false,
            screenblocks: 10,
            current_menu: 0,
            menus: Vec::new(),
            message_routine: None,
            message_needs_input: false,
            save_string_enter: 0,
            save_slot: 0,
            save_char_index: 0,
            save_old_string: [0u8; crate::menu::SAVESTRINGSIZE],
            savegamestrings: vec![[0u8; crate::menu::SAVESTRINGSIZE]; 10],
            epi: 0,
            usegamma: 0,
            mouse_sensitivity: 5,
            detail_level: 0,
            devparm: false,
            vanilla_keyboard_mapping: true,
            endstring: Vec::new(),
            tempstring: Vec::new(),
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            savename: Vec::new(),
            savegamedir: Vec::new(),
            joy_wait: 0,
            mouse_wait: 0,
            menu_mousey: 0,
            lasty: 0,
            menu_mousex: 0,
            lastx: 0,
            sfx_volume: 8,
            music_volume: 8,
            snd_sfx_volume: 0,
            snd_musicdevice: SNDDEVICE_SB,
            snd_sfxdevice: SNDDEVICE_SB,
            sound_module: false,
            music_module: false,
            mus_playing: None,
            mus_paused: false,
            channels: Vec::new(),
            s_sfx: vec![crate::sound::SfxRuntime::default(); NUMSFX as usize],
            sfx_prefix: false,
            s_music: vec![MusicInfo::default(); NUMMUSIC as usize],
            gamemode: MODE_INDETERMINED,
            gamemission: MISSION_NONE,
            gameversion: 0,
            gamedescription: String::new(),
            pagetic: 0,
            pagename: TITLEPIC,
            demosequence: 0,
            advancedemo: false,
            wipegamestate: GS_DEMOSCREEN,
            wipe_scr_start: Vec::new(),
            wipe_scr_end: Vec::new(),
            bfgedition: false,
            automapactive: false,
            am_stopped: false,
            followplayer: true,
            am_paninc_x: 0,
            am_paninc_y: 0,
            cheat_bank: crate::m_cheat::CheatBank::new(),
            storedemo: false,
            startloadgame: 0,
            autostart: false,
            startskill: 0,
            startepisode: 0,
            startmap: 0,
            setsizeneeded: false,
            borderdrawcount: 0,
            display_oldgamestate: -1,
            screensaver_mode: false,
            net_client_connected: false,
            hu: Hu::new(),
            viewwindowx: 0,
            viewwindowy: 0,
            viewwidth: 0,
            viewheight: 0,
            show_messages: true, // m_menu.c: showMessages = 1
            thinkers: Vec::new(),
            activeplats: vec![None; crate::p_plats::MAXPLATS],
            activeceilings: vec![None; crate::p_ceil::MAXCEILINGS],
            sectors: Vec::new(),
            numsectors: 0,
            leveltime: 0,
            level: None,
            blocklinks: Vec::new(),
            sector_thinglist: Vec::new(),
            spritelights: Vec::new(),
            validcount: 1,
            onground: false,
            // vanilla's static `intercept_t intercepts[MAXINTERCEPTS]` is always
            // allocated and zero-initialised; PIT_Add*Intercepts index into it
            // directly, so pre-fill it here rather than leaving it empty.
            intercepts: vec![Intercept::default(); MAXINTERCEPTS],
            intercept_p: 0,
            trace: DivLine::default(),
            earlyout: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            tmbbox: [0; 4],
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            floatok: false,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            // Ref: `line_t* spechit[MAXSPECIALCROSS]` (p_map.c:85, size 20).
            // Was `Vec::new()` (len 0), so pit_check_line's
            // `numspechit < spechit.len()` guard never stored anything while
            // numspechit still incremented; p_move/p_try_move then indexed an
            // empty vec and panicked. Size it to MAXSPECIALCROSS like the ref.
            spechit: vec![0; crate::p_map::MAXSPECIALCROSS],
            numspechit: 0,
            leadx: 0,
            leady: 0,
            trailx: 0,
            traily: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: None,
            tmxmove: 0,
            tmymove: 0,
            linetarget: None,
            shootthing: None,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            usething: None,
            bombspot: None,
            bombsource: None,
            buttonlist: [crate::p_spec::Button::default(); crate::p_spec::MAXBUTTONS],
            bombdamage: 0,
            crushchange: false,
            nofit: false,
            viewangleoffset: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            framecount: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewcos: 0,
            viewsin: 0,
            viewplayer: None,
            detailshift: 0,
            clipangle: 0,
            setblocks: 0,
            setdetail: 0,
            scaledviewwidth: 0,
            viewangletox: Vec::new(),
            xtoviewangle: Vec::new(),
            curline: None,
            sidedef: None,
            linedef: None,
            frontsector: None,
            backsector: None,
            drawsegs: vec![DrawSeg::default(); crate::r_bsp::MAXDRAWSEGS],
            ds_p: 0,
            solidsegs: vec![ClipRange::default(); crate::r_bsp::MAXSEGS],
            newend: 0,
            rw_angle1: 0,
            sscount: 0,
            extralight: 0,
            rw_x: 0,
            rw_stopx: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_distance: 0,
            rw_normalangle: 0,
            rw_offset: 0,
            rw_centerangle: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            worldtop: 0,
            worldbottom: 0,
            worldhigh: 0,
            worldlow: 0,
            markfloor: false,
            markceiling: false,
            segtextured: false,
            midtexture: 0,
            toptexture: 0,
            bottomtexture: 0,
            maskedtexture: false,
            visplanes: Vec::new(),
            lastvisplane: 0,
            floorplane: None,
            ceilingplane: None,
            openings: Vec::new(),
            lastopening: 0,
            floorclip: Vec::new(),
            ceilingclip: Vec::new(),
            spanstart: Vec::new(),
            spanstop: Vec::new(),
            planeheight: 0,
            yslope: Vec::new(),
            distscale: Vec::new(),
            basexscale: 0,
            baseyscale: 0,
            cachedheight: Vec::new(),
            cacheddistance: Vec::new(),
            cachedxstep: Vec::new(),
            cachedystep: Vec::new(),
            planezlight: None,
            zlight: Vec::new(),
            scalelight: Vec::new(),
            pspritescale: 0,
            pspriteiscale: 0,
            skytexturemid: 0,
            fixedcolormap: None,
            ds_xfrac: 0,
            ds_yfrac: 0,
            ds_xstep: 0,
            ds_ystep: 0,
            ds_colormap: 0,
            mfloorclip: vec![0; crate::r_main::SCREENWIDTH as usize],
            mceilingclip: vec![0; crate::r_main::SCREENWIDTH as usize],
            spryscale: 0,
            sprtopscreen: 0,
            ds_y: 0,
            ds_x1: 0,
            ds_x2: 0,
            ds_iscale: 0,
            ds_texturemid: 0,
            ds_x: 0,
            ds_yl: 0,
            ds_yh: 0,
            ds_source: None,
            dc_column: Vec::new(),
            walllights: Vec::new(),
            scalelightfixed: Vec::new(),
            topfrac: 0,
            bottomfrac: 0,
            topstep: 0,
            bottomstep: 0,
            pixhigh: 0,
            pixhighstep: 0,
            pixlow: 0,
            pixlowstep: 0,
            rdata: RData::new(),
            itemrespawnque: Vec::new(),
            itemrespawntime: Vec::new(),
            iquehead: 0,
            iquetail: 0,
            respawnmonsters: false,
            modifiedgame: false,
            sightzstart: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightcounts: [0; 2],
            swingx: 0,
            swingy: 0,
            bulletslope: 0,
            soundtarget: None,
            corpsehit: None,
            vileobj: None,
            viletryx: 0,
            viletryy: 0,
            lastlook: 0,
            braintargets: Vec::new(),
            numbraintargets: 0,
            braintargeton: 0,
            brain_easy: false,
        }
    }

    // ---- D_DoomMain (d_main.c:1163), title path ----

    /// `P_SetupLevel`'s map-load + thing-spawn core (p_setup.c / p_mobj.c):
    /// load `episode`/`map`, size the blockmap / sector-thinglist arrays, then
    /// spawn every map thing. Returns the loaded [`Level`].
    pub fn load_level(&mut self, episode: i32, map: i32, commercial: bool) {
        self.gamemap = map;
        self.gameepisode = episode;
        // P_SetupLevel (p_setup.c:757-765): reset the per-level totals and the
        // per-player kill / item / secret counts, and the console player's
        // initial point of view height. A level change (e.g. the idclev cheat)
        // must clear these exactly as the C does before it loads the new map;
        // leveltime (p_setup.c:786) restarts with the map too (gametic keeps
        // running, leveltime does not). All of these feed the state hash.
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for i in 0..MAXPLAYERS {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        self.players[self.consoleplayer as usize].viewz = 1;
        self.leveltime = 0;
        // S_Start (p_setup.c:767): stop all sounds + change to the level's
        // music before the map is loaded ("Make sure all sounds are stopped
        // before Z_FreeTags"). gameepisode/gamemap must be set first; S_Start
        // reads them to select the level's music. The real game flow sets these
        // globals before calling in (g_game.c:1838), so this is a no-op there;
        // it keeps load_level self-contained for direct callers (tests).
        self.s_start();
        // P_InitThinkers (p_tick.c:46), called from P_SetupLevel
        // (p_setup.c:769) right after S_Start / Z_FreeTags and before the map
        // is loaded: reset the thinker list so that NOTHING from the previous
        // level survives into the new one. The C re-initialises the thinkercap
        // linked list; the port's thinker list is a Vec. Without this, a level
        // change (e.g. the idclev cheat, which is gated on !netgame only and so
        // fires even on nightmare) leaves the old level's specials thinkers
        // alive: their spec_sector / subsector sector indices refer to the old
        // level's arrays and run out of bounds on the new one (t_glow
        // sectors[381] on a 380-sector map, P_CheckSight rejectmatrix OOB).
        self.thinkers.clear();
        let lvl = crate::p_setup::Level::load(&mut self.wads, episode, map, commercial);
        // blocklinks: one i32 per blockmap cell, -1 = NULL.
        let cells = (lvl.blockmap.width * lvl.blockmap.height) as usize;
        self.blocklinks = vec![-1i32; cells];
        // sector_thinglist: one i32 per sector, -1 = NULL.
        self.sector_thinglist = vec![-1i32; lvl.sectors.len()];
        self.level = Some(lvl);

        // P_LoadSideDefs (p_setup.c:491-493) resolves each sidedef's texture
        // names to texture numbers at load time. The port's `Side` keeps the
        // names (`p_spec`'s switch list and `p_saveg` index by them) and
        // carries the resolved numbers alongside for `R_PrecacheLevel` and
        // the renderer lane (task 1907).
        {
            let rdata = &self.rdata;
            let lvl = self.level.as_mut().unwrap();
            for side in lvl.sides.iter_mut() {
                side.toptexture_num = rdata.r_texture_num_for_name(&side.toptexture);
                side.midtexture_num = rdata.r_texture_num_for_name(&side.midtexture);
                side.bottomtexture_num = rdata.r_texture_num_for_name(&side.bottomtexture);
            }
        }
        // The C's global `numsectors` / `sectors` ARE the live map and are
        // updated by P_LoadSectors the moment the new map is loaded, so any
        // code that runs later in the same tic (P_CheckSight indexes
        // rejectmatrix with `s1*numsectors+s2`) sees the new count. The port
        // mirrors those globals in Engine::numsectors / Engine::sectors, but
        // sync_sector_state only runs once per frame AFTER the tics — so right
        // after a level change (idclev) they would still hold the PREVIOUS
        // level's count for the rest of the tic, and P_CheckSight would index
        // the new (smaller) rejectmatrix with the old (larger) numsectors and
        // run off the end. Refresh the mirror now, at load time, like the C.
        self.sync_sector_state();
        // Spawn everything. p_spawn_map_thing derives the level from
        // self.level, so keep it installed and iterate over a copy.
        let things = self.level.as_ref().unwrap().things.clone();
        if std::env::var("DOOM1771_TH").is_ok() {
            eprintln!(
                "THLOAD ep={} map={} commercial={} gamemode={} things={}",
                episode, map, commercial, self.gamemode, things.len()
            );
            if let Some((idx, t)) = things.iter().enumerate().find(|(_, mt)| {
                !commercial && matches!(mt.type_, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89)
            }) {
                eprintln!("THLOAD first-cool idx={} type={}", idx, t.type_);
            }
        }
        for mt in &things {
            // P_LoadThings (p_setup.c:349): in a non-commercial game the
            // doom-II-era monsters are not present in the map, and doomgeneric
            // stops the ENTIRE thing loop at the first such thing (a `break`,
            // not a `continue`), so nothing after it ever spawns. Mirror that
            // exactly; `commercial` here is (gamemode == MODE_COMMERCIAL), so
            // `!commercial` is the C's `gamemode != commercial`.
            if !commercial
                && matches!(mt.type_, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89)
            {
                break;
            }
            self.p_spawn_map_thing(mt);
        }
        if std::env::var("DOOM1771_PRND").is_ok() {
            eprintln!(
                "PRTLOAD map={} things={} prnd_total={} lastlook={} ticsr={}",
                map,
                things.len(),
                self.random.total,
                self.random.lastlook,
                self.random.ticsr
            );
        }
        // P_SetupLevel (p_setup.c:767): make sure all sounds are stopped
        // and the level music starts before the world specials spawn.
        self.s_start();
        // P_SetupLevel (p_setup.c:827-829): clear the special respawn que,
        // then set up world state (sector/line specials).
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();

        // P_SetupLevel (p_setup.c:835): precache the level's graphics behind
        // the `precache` flag. Demo-playback initialization runs with
        // precache=false (g_game.c:2208) and `R_PrecacheLevel` returns early
        // on demoplayback anyway — timing-demo cases never reach it.
        if self.precache {
            self.r_precache_level();
        }
    }

    /// Install the platform. Must happen before [`Engine::doom_main`];
    /// every platform call in the engine goes through [`crate::plat!`].
    pub fn attach_platform(&mut self, plat: Box<dyn Platform>) {
        self.plat = Some(plat);
    }

    /// The boot sequence, in the C's order. Every step that is silent at the
    /// title screen is a documented stub in `stubs.rs`.
    pub fn doom_main(&mut self) {
        // Z_Init: the zone allocator. The port owns its state directly;
        // there is nothing to initialise.
        self.m_check_parms();
        self.m_set_config_dir();
        self.v_init();
        self.m_set_config_filenames();
        self.d_bind_variables();
        self.m_load_defaults();
        // I_AtExit(M_SaveDefaults): registered, but the harness _exit()s
        // before atexit and the port's M_SaveDefaults is a no-op anyway.

        // Find and add the IWAD.
        let iwad = self.d_find_iwad();
        // D_AddFile is the printf wrapper around W_AddFile.
        self.d_add_file(&iwad);
        self.w_check_correct_iwad();
        self.d_identify_version();
        self.init_game_version();
        // d_main.c:1454: `modifiedgame = W_ParseCommandLine();` — the port's
        // parser rejects -file/-merge, so this stays false (see the field).
        self.modifiedgame = self.w_parse_command_line();
        // Demo selection (d_main.c:1467) runs before W_GenerateHashTable in
        // the C, so an added demo file is inside the hash table.
        self.d_check_demo_parms();
        self.wads.generate_hash_table();
        self.d_set_game_description();
        self.m_get_save_game_dir();

        self.i_check_is_screensaver();
        self.i_init_timer();
        self.i_init_joystick();
        self.i_init_sound();
        self.i_init_music();
        self.d_connect_net_game();

        // Parameter parsing: -skill/-episode/-map/-timer/... The title
        // cases carry none; the parsed values only feed level play.
        self.parse_params();

        self.m_init();
        self.r_init();
        self.p_init();
        // S_Init(sfxVolume*8, musicVolume*8) — the globals are 8, 8.
        let sfx = self.sfx_volume * 8;
        let music = self.music_volume * 8;
        self.s_init(sfx, music);

        // D_CheckNetGame: register the loop callbacks (direct calls in the
        // port) and D_StartNetGame.
        self.d_start_net_game();
        self.print_game_version();
        self.hu_init();
        self.st_init();

        // storedemo / -warped / startloadgame: none apply.
        self.storedemo = false;
        self.startloadgame = -1;

        // The -playdemo / -timedemo tails (d_main.c:1812-1830): both enter
        // the demo directly and hand the loop to the harness.
        use crate::argv::check_parm_with_args;
        let p = check_parm_with_args(&self.args, "-playdemo", 1);
        if p > 0 {
            self.singledemo = true;
            let demo = self.demolumpname.clone();
            self.g_deferred_play_demo(&demo);
            self.d_doom_loop();
            return;
        }
        let p = check_parm_with_args(&self.args, "-timedemo", 1);
        if p > 0 {
            let demo = self.demolumpname.clone();
            self.g_time_demo(&demo);
            self.d_doom_loop();
            return;
        }

        if self.autostart || self.netgame {
            self.g_init_new(self.startskill, self.startepisode, self.startmap);
        } else {
            self.d_start_title();
        }
        self.d_doom_loop();
    }

    /// D_DoomMain's parameter section (d_main.c:~1500): the level/skill/
    /// demo parms. All absent in the title cases; each one only feeds level
    /// play, so the parser records nothing observable here.
    fn parse_params(&mut self) {
        use crate::argv::{check_parm, check_parm_with_args};
        self.nomonsters = check_parm(&self.args, "-nomonsters") > 0;
        self.respawnparm = check_parm(&self.args, "-respawn") > 0;
        self.fastparm = check_parm(&self.args, "-fast") > 0;

        // get skill / episode / map from parms
        self.startskill = 2; // sk_medium
        self.startepisode = 1;
        self.startmap = 1;
        self.autostart = false;

        let first = |s: &str| s.bytes().next().map_or(0, |b| b as i32);
        let p = check_parm_with_args(&self.args, "-skill", 1);
        if p > 0 {
            self.startskill = first(&self.args[p as usize + 1]) - '1' as i32;
            self.autostart = true;
        }
        let p = check_parm_with_args(&self.args, "-episode", 1);
        if p > 0 {
            self.startepisode = first(&self.args[p as usize + 1]) - '0' as i32;
            self.startmap = 1;
            self.autostart = true;
        }
        let p = check_parm_with_args(&self.args, "-record", 1);
        if p > 0 {
            let name = self.args[p as usize + 1].clone();
            self.g_record_demo(&name);
            self.autostart = true;
        }
        let p = check_parm_with_args(&self.args, "-warp", 1);
        if p > 0 {
            let p = p as usize;
            if self.gamemode == crate::stubs::MODE_COMMERCIAL {
                self.startmap = atoi(&self.args[p + 1]);
            } else {
                self.startepisode = first(&self.args[p + 1]) - '0' as i32;
                self.startmap = if p + 2 < self.args.len() {
                    first(&self.args[p + 2]) - '0' as i32
                } else {
                    1
                };
            }
            self.autostart = true;
        }

        // -turbo (d_main.c:1333): scale the movement tables. The C uses plain
        // M_CheckParm and then its own `p<myargc-1` guard, so a trailing
        // -turbo still parses with the default 200. The DEH_printf line goes
        // to stdout only (no trace).
        let p = check_parm(&self.args, "-turbo");
        if p > 0 {
            let mut scale = 200;
            if (p as usize + 1) < self.args.len() {
                // C: if (p<myargc-1) scale = atoi(myargv[p+1]);
                scale = atoi(&self.args[p as usize + 1]);
            }
            if scale < 10 {
                scale = 10;
            }
            if scale > 400 {
                scale = 400;
            }
            for i in 0..2 {
                self.forwardmove[i] = self.forwardmove[i] * scale / 100;
                self.sidemove[i] = self.sidemove[i] * scale / 100;
            }
        }

        // -testcontrols (d_main.c:1727): autostart on E1M1; the function keys
        // do nothing while it is set (M_Responder, m_menu.c:1428).
        if check_parm(&self.args, "-testcontrols") > 0 {
            self.startepisode = 1;
            self.startmap = 1;
            self.autostart = true;
            self.testcontrols = true;
        }

        // -devparm (d_main.c:1271): developer mode; F1 (key_menu_help) takes
        // a screenshot instead of opening the control panel (m_menu.c:1646).
        // I_DisplayFPSDots is an empty stub in doomgeneric, and the DEH_printf
        // of D_DEVSTR goes to stdout only.
        self.devparm = check_parm(&self.args, "-devparm") > 0;
    }

    /// `D_FindIWAD(IWAD_MASK_DOOM, &gamemission)` (d_iwad.c:702). The title
    /// cases always pass `-iwad <absolute path>`; `D_FindWADByName` returns
    /// an existing path unchanged, else it would search the IWAD dirs (the
    /// port checks the environment's DOOMWADDIR/DOOMWADPATH, then errors —
    /// the C's compiled-in defaults are not reachable from the harness).
    fn d_find_iwad(&mut self) -> String {
        let p = crate::argv::check_parm_with_args(&self.args, "-iwad", 1);
        let result;
        if p > 0 {
            let iwadfile = self.args[p + 1].clone();
            result = self.d_find_wad_by_name(&iwadfile).unwrap_or_else(|| {
                i_error(&format!("IWAD file '{iwadfile}' not found!"))
            });
        } else {
            // No -iwad: search the dirs for any masked IWAD. The harness
            // always passes -iwad, so this path is unreachable in tests.
            let dirs = self.build_iwad_dir_list();
            let mut found: Option<String> = None;
            for dir in dirs {
                if let Some(name) = self.search_directory_for_iwad(&dir) {
                    found = Some(name);
                    break;
                }
            }
            result = found.unwrap_or_else(|| i_error("-iwad not specified and no IWAD found"));
        }
        self.gamemission = self.identify_iwad_by_name(&result, IWAD_MASK_DOOM);
        result
    }

    /// `D_FindWADByName` (d_iwad.c:628): absolute existing path → itself;
    /// else search the IWAD dir list (with the DirIsFile special case).
    fn d_find_wad_by_name(&self, name: &str) -> Option<String> {
        if crate::argv::file_exists(name) {
            return Some(name.to_string());
        }
        for dir in self.build_iwad_dir_list() {
            // DirIsFile: the "directory" may itself be the IWAD file.
            if std::path::Path::new(&dir).is_file() && crate::argv::file_exists(&dir) {
                return Some(dir);
            }
            let path = format!("{dir}/{}", name);
            if crate::argv::file_exists(&path) {
                return Some(path);
            }
        }
        None
    }

    /// `BuildIWADDirList` (d_iwad.c): DOOMWADDIR, DOOMWADPATH, then the
    /// compiled-in defaults (which the harness environment does not have).
    fn build_iwad_dir_list(&self) -> Vec<String> {
        let mut dirs = Vec::new();
        if let Ok(d) = std::env::var("DOOMWADDIR") {
            dirs.push(d);
        }
        if let Ok(p) = std::env::var("DOOMWADPATH") {
            for d in p.split(':') {
                if !d.is_empty() {
                    dirs.push(d.to_string());
                }
            }
        }
        dirs
    }

    /// `SearchDirectoryForIWAD` (d_iwad.c): a masked IWAD in the directory.
    fn search_directory_for_iwad(&self, dir: &str) -> Option<String> {
        let entries = std::fs::read_dir(dir).ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let mission = self.identify_iwad_by_name(&name, IWAD_MASK_DOOM);
            if mission != MISSION_NONE {
                return Some(entry.path().to_string_lossy().into_owned());
            }
        }
        None
    }

    /// `IdentifyIWADByName` (d_iwad.c): basename, case-insensitive exact
    /// match against the iwads table, masked to the supported missions.
    fn identify_iwad_by_name(&self, name: &str, mask: i32) -> i32 {
        let base = match name.rfind('/') {
            Some(i) => &name[i + 1..],
            None => name,
        };
        for entry in IWADS {
            if (1 << entry.1) & mask == 0 {
                continue;
            }
            if base.eq_ignore_ascii_case(entry.0) {
                return entry.1;
            }
        }
        MISSION_NONE
    }

    /// `D_IdentifyVersion` (d_main.c:722): the mission fallback scan, then
    /// the doom-1 lump checks (E4M1 → retail, E3M1 → registered, else
    /// shareware); every non-doom-1 mission is commercial (with the -pack
    /// override, absent here).
    fn d_identify_version(&mut self) {
        if self.gamemission == MISSION_NONE {
            // Identify by contents: MAP01 → doom2, E1M1 → doom. The C's
            // strncasecmp over the 8-byte name is an exact case-insensitive
            // name match, which check_num_for_name already is.
            if self.wads.check_num_for_name(b"MAP01") >= 0 {
                self.gamemission = MISSION_DOOM2;
            } else if self.wads.check_num_for_name(b"E1M1") >= 0 {
                self.gamemission = MISSION_DOOM;
            }
            if self.gamemission == MISSION_NONE {
                i_error("Unknown or invalid IWAD file.");
            }
        }

        if self.logical_gamemission() == MISSION_DOOM {
            // W_CheckNumForName > 0 — note the C's strict >.
            if self.wads.check_num_for_name(b"E4M1") > 0 {
                self.gamemode = MODE_RETAIL;
            } else if self.wads.check_num_for_name(b"E3M1") > 0 {
                self.gamemode = MODE_REGISTERED;
            } else {
                self.gamemode = MODE_SHAREWARE;
            }
        } else {
            // Doom 2 of some kind.
            self.gamemode = MODE_COMMERCIAL;
            let p = crate::argv::check_parm_with_args(&self.args, "-pack", 1);
            if p > 0 {
                self.set_mission_for_pack_name(&self.args[p + 1].clone());
            }
        }
    }

    /// doomstat.h:69's `logical_gamemission` macro.
    pub fn logical_gamemission(&self) -> i32 {
        if self.gamemission == MISSION_PACK_CHEX {
            MISSION_DOOM
        } else if self.gamemission == MISSION_PACK_HACX {
            MISSION_DOOM2
        } else {
            self.gamemission
        }
    }

    /// `SetMissionForPackName` (d_iwad.c), the -pack override.
    fn set_mission_for_pack_name(&mut self, name: &str) {
        if name.eq_ignore_ascii_case("doom2") {
            self.gamemission = MISSION_DOOM2;
        } else if name.eq_ignore_ascii_case("tnt") {
            self.gamemission = MISSION_PACK_TNT;
        } else if name.eq_ignore_ascii_case("plutonia") {
            self.gamemission = MISSION_PACK_PLUT;
        }
    }

    /// `InitGameVersion` (d_main.c:948): the -gameversion parm (absent),
    /// then the automatic determination and the two executable-cap fixes.
    fn init_game_version(&mut self) {
        let p = crate::argv::check_parm_with_args(&self.args, "-gameversion", 1);
        if p > 0 {
            // The gameversions table maps cmdline names; unknown → I_Error.
            let v = self.args[p + 1].as_str();
            self.gameversion = match v {
                "1.9" => EXE_DOOM_1_9,
                "ultimate" => EXE_ULTIMATE,
                "final" => EXE_FINAL,
                "final2" => EXE_FINAL2,
                "hacx" => EXE_HACX,
                "chex" => EXE_CHEX,
                _ => i_error(&format!("Unknown game version '{v}'")),
            };
        } else {
            if self.gamemission == MISSION_PACK_CHEX {
                self.gameversion = EXE_CHEX;
            } else if self.gamemission == MISSION_PACK_HACX {
                self.gameversion = EXE_HACX;
            } else if self.gamemode == MODE_SHAREWARE || self.gamemode == MODE_REGISTERED {
                self.gameversion = EXE_DOOM_1_9;
            } else if self.gamemode == MODE_RETAIL {
                self.gameversion = EXE_ULTIMATE;
            } else if self.gamemode == MODE_COMMERCIAL {
                if self.gamemission == MISSION_DOOM2 {
                    self.gameversion = EXE_DOOM_1_9;
                } else {
                    // Final Doom: tnt or plutonia.
                    self.gameversion = EXE_FINAL;
                }
            }
        }

        // The original exe does not support retail.
        if self.gameversion < EXE_ULTIMATE && self.gamemode == MODE_RETAIL {
            self.gamemode = MODE_REGISTERED;
        }
        // EXEs prior to Final Doom do not support Final Doom.
        if self.gameversion < EXE_FINAL
            && self.gamemode == MODE_COMMERCIAL
            && (self.gamemission == MISSION_PACK_TNT || self.gamemission == MISSION_PACK_PLUT)
        {
            self.gamemission = MISSION_DOOM2;
        }
    }

    /// `D_SetGameDescription` (d_main.c:806): the FREEDOOM/FREEDM lump
    /// checks decide the description; `GetGameName` applies DEH substitutions
    /// (the identity with FEATURE_DEHACKED undefined).
    fn d_set_game_description(&mut self) {
        let is_freedoom = self.wads.check_num_for_name(b"FREEDOOM") >= 0;
        let is_freedm = self.wads.check_num_for_name(b"FREEDM") >= 0;

        let mut desc = "Unknown".to_string();

        if self.logical_gamemission() == MISSION_DOOM {
            if is_freedoom {
                desc = self.get_game_name("Freedoom: Phase 1");
            } else if self.gamemode == MODE_RETAIL {
                desc = self.get_game_name("The Ultimate DOOM");
            } else if self.gamemode == MODE_REGISTERED {
                desc = self.get_game_name("DOOM Registered");
            } else if self.gamemode == MODE_SHAREWARE {
                desc = self.get_game_name("DOOM Shareware");
            }
        } else {
            if is_freedoom {
                if is_freedm {
                    desc = self.get_game_name("FreeDM");
                } else {
                    desc = self.get_game_name("Freedoom: Phase 2");
                }
            } else if self.logical_gamemission() == MISSION_DOOM2 {
                desc = self.get_game_name("DOOM 2: Hell on Earth");
            } else if self.logical_gamemission() == MISSION_PACK_PLUT {
                desc = self.get_game_name("DOOM 2: Plutonia Experiment");
            } else if self.logical_gamemission() == MISSION_PACK_TNT {
                desc = self.get_game_name("DOOM 2: TNT - Evilution");
            }
        }
        self.gamedescription = desc;
    }

    /// `GetGameName` (d_main.c:~790): DEH_String substitution — the identity
    /// without a dehacked file.
    fn get_game_name(&self, name: &str) -> String {
        name.to_string()
    }

    /// `W_ParseCommandLine` (w_main.c): the -file/-deh/-devparm scanning.
    /// The title cases carry none, so it returns false (no homebrew added);
    /// a -file/-deh would need the patch loader — marked for its own task.
    fn w_parse_command_line(&mut self) -> bool {
        if crate::argv::parm_exists(&self.args, "-file")
            || crate::argv::parm_exists(&self.args, "-deh")
        {
            self.i_error("W_ParseCommandLine: -file/-deh unimplemented (patch task)");
        }
        false
    }

    // ---- D_StartTitle / D_DoomLoop / doomgeneric_Tick ----

    /// `D_StartTitle` (d_main.c:~640).
    pub fn d_start_title(&mut self) {
        self.gameaction = GA_NOTHING;
        self.demosequence = -1;
        self.d_advance_demo();
    }

    /// `D_AdvanceDemo` (d_main.c): flag the next RunTic.
    pub fn d_advance_demo(&mut self) {
        self.advancedemo = true;
    }

    /// `D_DoomLoop` (d_main.c:424): one TryRunTics (which sleeps the clock
    /// forward ~29 ms without a tic), the window title, the graphics init,
    /// the view setup, the loop start — then frame 0's single Tick. The
    /// harness drives every later frame.
    fn d_doom_loop(&mut self) {
        if self.demorecording {
            self.g_begin_recording();
        }
        self.try_run_tics();

        // I_SetWindowTitle(gamedescription) — the T line.
        let title = self.gamedescription.clone();
        self.i_set_window_title(&title);

        self.i_graphic_check_command_line();
        self.i_set_grab_mouse_callback();
        self.i_init_graphics();
        self.i_enable_loading_disk();
        self.v_restore_buffer();
        self.r_execute_set_view_size();
        self.d_start_game_loop();

        // d_main.c:453: `-testcontrols` pins wipegamestate to the current
        // gamestate, which suppresses the startup melt wipe in D_Display.
        // That wipe is not rendering-only here: its loop burns harness clock
        // through I_Sleep (d_main.c:311-320), so without this the first
        // frames run catch-up tics on a shifted clock. With it, the tic
        // phase stays on the clean period-2 schedule.
        if self.testcontrols {
            self.wipegamestate = self.gamestate;
        }

        // The main game loop: the harness calls doomgeneric_Tick per frame.
        self.doomgeneric_tick();
    }

    /// `doomgeneric_Tick` (doomgeneric.c): start the frame, run the tics,
    /// update the sounds, and draw when the screen is visible.
    pub fn doomgeneric_tick(&mut self) {
        self.i_start_frame();
        self.try_run_tics();
        // S_UpdateSounds(players[consoleplayer].mo) — the listener mobj is
        // NULL at the title screen; the call is silent.
        self.s_update_sounds();
        if self.video.screenvisible {
            self.d_display();
        }
        self.sync_sector_state();
    }

    /// Mirror the loaded level's sectors into the state-hash view
    /// (`Engine::sectors` / `Engine::numsectors`), the way the C's global
    /// `sectors`/`numsectors` **are** the live map sectors. The gameplay code
    /// mutates `Level::sectors`; the state hash reads these Engine fields, so
    /// refresh them once per frame after the tics run. `numsectors` is 0 at the
    /// title screen (no level loaded), matching the C.
    pub(crate) fn sync_sector_state(&mut self) {
        let view: Vec<Sector> = match self.level.as_ref() {
            Some(lvl) => lvl
                .sectors
                .iter()
                .map(|s| Sector {
                    floorheight: s.floorheight,
                    ceilingheight: s.ceilingheight,
                    lightlevel: s.lightlevel as i32,
                    special: s.special as i32,
                    floorpic: s.floorpic as i32,
                    ceilingpic: s.ceilingpic as i32,
                })
                .collect(),
            None => Vec::new(),
        };
        self.numsectors = view.len() as i32;
        self.sectors = view;
    }

    /// `D_Display` (d_main.c:169), title path: no wipe (gamestate equals
    /// wipegamestate), the page drawer paints TITLEPIC, the palette is set
    /// once (gamestate != oldgamestate), the menu drawer is a no-op, then
    /// NetUpdate and the finished frame (**the V line**).
    fn d_display(&mut self) {
        // d_main.c:185: `if (nodrawers) return;` — a -timedemo -nodraw run
        // draws nothing, so no V line is ever emitted.
        if self.nodrawers {
            return;
        }

        if self.setsizeneeded {
            self.r_execute_set_view_size();
            self.display_oldgamestate = -1;
            self.borderdrawcount = 3;
        }

        // The wipe check: gamestate == wipegamestate at the title screen
        // (both GS_DEMOSCREEN from D_DoAdvanceDemo / f_wipe's init), so no
        // wipe ever starts and the drawer runs directly.
        let wipe = self.gamestate != self.wipegamestate;
        if wipe {
            // f_wipe.c:231 wipe_StartScreen (called from d_main.c:202):
            // snapshot the outgoing screen before the drawer paints the
            // incoming one over it.
            self.wipe_scr_start = self.video.screen.clone();
            // WI_StartWipe + the melt: the animation is d_wipe_melt below —
            // it burns harness clock (I_Sleep) and M_Random, both visible to
            // the state hash. The normal finish_update gate is skipped while
            // a wipe is pending.
        }

        // `HU_Erase` (d_main.c:208): the HUD is only erased during a level,
        // and only once a tic has been drawn. The title screen
        // (GS_DEMOSCREEN) never passes the gate.
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_erase();
        }

        match self.gamestate {
            GS_DEMOSCREEN => self.d_page_drawer(),
            // R_RenderPlayerView (d_main.c:243-244): the level view — the
            // BSP traversal builds the clip/draw lists (M1); plane and
            // masked drawing land with M2/M4. Rendering only: no S/E/G
            // lines and no random numbers, so the state comparison is
            // unaffected.
            GS_LEVEL => {
                if !self.automapactive && self.gametic != 0 {
                    let player = self.displayplayer as u32;
                    // The renderer threads the level through as a parameter
                    // (R_StoreWallRange sets ML_MAPPED on linedefs), so it
                    // is taken out of self for the duration of the frame.
                    if let Some(mut lvl) = self.level.take() {
                        self.r_render_player_view(&mut lvl, player);
                        self.level = Some(lvl);
                    }
                }
            }
            _ => {}
        }

        // I_UpdateNoBlit: empty in the C.

        // `HU_Drawer` (d_main.c:247): the same gate as HU_Erase — a level,
        // and a tic drawn. In the C it follows R_RenderPlayerView, which is
        // the port's GS_LEVEL branch of the match above.
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_drawer();
        }

        // Set the palette when the gamestate changes and we are not in a
        // level (the level path uses its own colormaps).
        if self.gamestate != self.display_oldgamestate && self.gamestate != GS_LEVEL {
            let lump = self.wads.cache_lump_name(PLAYPAL.as_bytes(), crate::w_wad::PU_CACHE);
            let len = self.wads.lump_length(lump);
            let palette = self.wads.lump_data(lump)[..len.max(0) as usize].to_vec();
            self.video.set_palette(&palette, self.usegamma);
        }
        self.display_oldgamestate = self.wipegamestate;
        self.wipegamestate = self.gamestate;

        // M_Drawer: inhelpscreens=false, no message, menu inactive.
        self.m_drawer();

        // NetUpdate: may build tics (the harness clock only moves in sleeps,
        // so this is usually a no-op inside D_Display).
        self.net_update();

        if !wipe {
            // I_FinishUpdate: scale 2x into the framebuffer and hand it to
            // DG_DrawFrame — the V line.
            self.video.finish_update(crate::plat!(self));
            return;
        }

        // wipe update (d_main.c:301-327): melt the outgoing screen out. The
        // loop burns harness clock through I_Sleep and consumes M_Random in
        // wipe_initMelt — both are visible to the state hash — and the
        // pixel shuffling (f_wipe.c) moves indices inside the screen buffer.
        self.d_wipe_melt();
    }

    /// The melt-wipe loop of `D_Display` (d_main.c) driving `f_wipe.c`.
    ///
    /// `wipe_initMelt` draws its column schedule from `M_Random` (320 draws
    /// for the 320-wide screen) and the loop sleeps through `I_Sleep` until
    /// the melt finishes, so both `rndindex` and the harness clock move here.
    /// The pixel shuffling (f_wipe.c:133-207) now runs too, on the 320x200
    /// index buffer: C reinterprets the screen as 160 `short` columns — the
    /// byte pair `2i,2i+1` of every row — and the copies below move those
    /// pairs. C's column-major xform of start/end is a layout trick for the
    /// same access pattern; indexing row-major with stride SCREENWIDTH is
    /// content-identical.
    fn d_wipe_melt(&mut self) {
        const SCREENWIDTH: i32 = 320;
        const SCREENHEIGHT: i32 = 200;
        // f_wipe.c:243 wipe_EndScreen (d_main.c:309): the drawer has just
        // painted the incoming screen; snapshot it, then restore the outgoing
        // one (V_DrawBlock of the full screen is a copy).
        self.wipe_scr_end = self.video.screen.clone();
        self.video.screen.copy_from_slice(&self.wipe_scr_start);
        // y = Z_Malloc(width*sizeof(int)) in wipe_initMelt; width = SCREENWIDTH.
        let mut y = [0i32; SCREENWIDTH as usize];
        let mut go = false;
        let mut wipestart = self.i_get_time() - 1;
        loop {
            let mut nowtime;
            let mut tics;
            loop {
                nowtime = self.i_get_time();
                tics = nowtime - wipestart;
                self.i_sleep(1);
                if tics > 0 {
                    break;
                }
            }
            wipestart = nowtime;
            // wipe_ScreenWipe(wipe_Melt, 0, 0, SCREENWIDTH, SCREENHEIGHT, tics).
            if !go {
                go = true;
                // wipe_initMelt: the column schedule is a M_Random walk.
                y[0] = -(self.random.m_random() % 16);
                for i in 1..SCREENWIDTH as usize {
                    let r = (self.random.m_random() % 3) - 1;
                    y[i] = y[i - 1] + r;
                    if y[i] > 0 {
                        y[i] = 0;
                    } else if y[i] == -16 {
                        y[i] = -15;
                    }
                }
                // wipe_initMelt's `memcpy(wipe_scr, wipe_scr_start, ...)`:
                // the live buffer starts as the start screen. EndScreen
                // already restored it; C memcpys again, so we do.
                self.video.screen.copy_from_slice(&self.wipe_scr_start);
            }
            // wipe_doMelt: advance the columns, report whether the melt done.
            let mut done = true;
            let mut ticks = tics;
            while ticks > 0 {
                ticks -= 1;
                // The pixel shuffling borrows the screen and the two snapshot
                // buffers at once — disjoint fields, so the borrow checker
                // allows it.
                {
                    let screen = &mut self.video.screen[..];
                    let end = &self.wipe_scr_end[..];
                    let start = &self.wipe_scr_start[..];
                    for i in 0..(SCREENWIDTH / 2) as usize {
                        if y[i] < 0 {
                            y[i] += 1;
                            done = false;
                        } else if y[i] < SCREENHEIGHT {
                            let mut dy = if y[i] < 16 { y[i] + 1 } else { 8 };
                            if y[i] + dy >= SCREENHEIGHT {
                                dy = SCREENHEIGHT - y[i];
                            }
                            // Copy 1 (f_wipe.c:186-193): the end screen's
                            // rows y0..y0+dy-1 land at the SAME rows of the
                            // live screen — C's column-major source and
                            // row-major dest meet at identical indices.
                            let y0 = y[i];
                            for j in 0..dy {
                                let at = ((y0 + j) * SCREENWIDTH) as usize;
                                let c = 2 * i;
                                screen[at + c] = end[at + c];
                                screen[at + c + 1] = end[at + c + 1];
                            }
                            y[i] += dy;
                            // Copy 2 (f_wipe.c:194-201): the start screen's
                            // top fills the rows below.
                            let y1 = y[i];
                            for j in 0..(SCREENHEIGHT - y1) {
                                let d_at = ((y1 + j) * SCREENWIDTH) as usize;
                                let s_at = (j * SCREENWIDTH) as usize;
                                let c = 2 * i;
                                screen[d_at + c] = start[s_at + c];
                                screen[d_at + c + 1] = start[s_at + c + 1];
                            }
                            done = false;
                        }
                    }
                }
            }
            if done {
                go = false;
            }
            // I_UpdateNoBlit (empty), M_Drawer, I_FinishUpdate.
            self.m_drawer();
            self.video.finish_update(crate::plat!(self));
            if done {
                break;
            }
        }
    }

    /// `D_PageDrawer` (d_main.c): paint the current page.
    fn d_page_drawer(&mut self) {
        let lump = self.wads.cache_lump_name(self.pagename.as_bytes(), crate::w_wad::PU_CACHE);
        let data = self.wads.lump_data(lump);
        self.video.draw_patch(0, 0, data);
    }

    /// `D_PageTicker` (d_main.c): count the page down; expiry advances.
    pub fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.d_advance_demo();
        }
    }

    /// `D_DoAdvanceDemo` (d_main.c:505): the demo-sequence cycle. Case 0 is
    /// the title screen: the page timer (385 tics commercial, 170 otherwise),
    /// GS_DEMOSCREEN, TITLEPIC, and the intro music (the SB swap makes it
    /// d_introa) or dm2ttl. Cases 1–6 are demo playback / credit pages —
    /// unreachable within the title category's frame bound, and marked.
    pub fn d_do_advance_demo(&mut self) {
        self.players[self.consoleplayer as usize].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GA_NOTHING;

        if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL {
            self.demosequence = (self.demosequence + 1) % 7;
        } else {
            self.demosequence = (self.demosequence + 1) % 6;
        }

        match self.demosequence {
            0 => {
                if self.gamemode == MODE_COMMERCIAL {
                    self.pagetic = TICRATE * 11;
                } else {
                    self.pagetic = 170;
                }
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = TITLEPIC;
                if self.gamemode == MODE_COMMERCIAL {
                    self.s_start_music(crate::sound::MUS_DM2TTL);
                } else {
                    self.s_start_music(crate::sound::MUS_INTRO);
                }
            }
            1 => self.g_deferred_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = "CREDIT";
            }
            3 => self.g_deferred_play_demo("demo2"),
            4 => {
                self.gamestate = GS_DEMOSCREEN;
                if self.gamemode == MODE_COMMERCIAL {
                    self.pagetic = TICRATE * 11;
                    self.pagename = TITLEPIC;
                    self.s_start_music(crate::sound::MUS_DM2TTL);
                } else {
                    self.pagetic = 200;
                    if self.gamemode == MODE_RETAIL {
                        self.pagename = "CREDIT";
                    } else {
                        self.pagename = "HELP2";
                    }
                }
            }
            5 => self.g_deferred_play_demo("demo3"),
            6 => self.g_deferred_play_demo("demo4"),
            _ => {}
        }

        // The BFG Edition workaround: no TITLEPIC → INTERPIC.
        if self.bfgedition
            && self.pagename.eq_ignore_ascii_case("TITLEPIC")
            && self.wads.check_num_for_name(b"titlepic") < 0
        {
            self.pagename = "INTERPIC";
        }
    }

    /// `G_DeferedPlayDemo` (g_game.c:2107): queue `demo` for playback. The
    /// next `G_Ticker` runs `G_DoPlayDemo`, which loads the lump and enters
    /// the level (task 1771).
    fn g_deferred_play_demo(&mut self, demo: &str) {
        self.defdemoname = demo.to_string();
        self.gameaction = GA_PLAYDEMO;
    }

    /// `G_TimeDemo` (g_game.c:2220): the -timedemo entry point. `-nodraw`
    /// is read here and only here; `nodrawers` is then read by D_Display
    /// (d_main.c:185) to suppress every frame.
    fn g_time_demo(&mut self, name: &str) {
        self.nodrawers = crate::argv::check_parm(&self.args, "-nodraw") > 0;
        self.timingdemo = true;
        self.singletics = true;
        self.defdemoname = name.to_string();
        self.gameaction = GA_PLAYDEMO;
    }

    /// The demo selection block (d_main.c:1467-1512): `-playdemo` first,
    /// else `-timedemo`; the argument gains a `.lmp` unless it already ends
    /// in one, `D_AddFile` tries to add it, and `demolumpname` becomes the
    /// last lump's name on success or the bare argv name on failure — the
    /// vanilla "-playdemo demo1" trick, which resolves a lump inside the
    /// IWAD. The C's `printf("Playing demo %s.\n", file)` and D_AddFile's
    /// `printf(" adding %s\n", ...)` go to stdout, which the harness nulls
    /// (run.py discards stdout); like `print_game_version` the port prints
    /// nothing.
    fn d_check_demo_parms(&mut self) {
        use crate::argv::check_parm_with_args;
        let mut p = check_parm_with_args(&self.args, "-playdemo", 1);
        if p == 0 {
            p = check_parm_with_args(&self.args, "-timedemo", 1);
        }
        if p == 0 {
            return;
        }
        let arg = self.args[p as usize + 1].clone();
        // Vanilla wants the name without an extension; make that optional.
        let file = if arg.ends_with(".lmp") {
            arg.clone()
        } else {
            format!("{arg}.lmp")
        };
        if self.wads.add_file(&file).is_ok() {
            // demolumpname = lumpinfo[numlumps - 1].name (M_StringCopy:
            // bytes up to the first NUL).
            let name = self.wads.lump_name(self.wads.num_lumps() - 1);
            let end = name.iter().position(|&b| b == 0).unwrap_or(8);
            self.demolumpname = String::from_utf8_lossy(&name[..end]).into_owned();
        } else {
            // D_AddFile failed: keep the bare name and try anyway, as the C
            // does (d_main.c:1505).
            self.demolumpname = arg;
        }
    }
}

/// d_iwad.c:36's `iwads[]` table: (filename, mission). The mode/description
/// columns are not needed — `D_IdentifyVersion` recomputes the mode from
/// lumps, and `D_SetGameDescription` builds its own strings.
const IWADS: [(&str, i32); 14] = [
    ("doom2.wad", MISSION_DOOM2),
    ("plutonia.wad", MISSION_PACK_PLUT),
    ("tnt.wad", MISSION_PACK_TNT),
    ("doom.wad", MISSION_DOOM),
    ("doom1.wad", MISSION_DOOM),
    ("chex.wad", MISSION_PACK_CHEX),
    ("hacx.wad", MISSION_PACK_HACX),
    ("freedm.wad", MISSION_DOOM2),
    ("freedoom2.wad", MISSION_DOOM2),
    ("freedoom1.wad", MISSION_DOOM),
    ("heretic.wad", MISSION_HERETIC),
    ("heretic1.wad", MISSION_HERETIC),
    ("hexen.wad", MISSION_HEXEN),
    ("strife1.wad", MISSION_STRIFE),
];
/// C `atoi`: optional leading whitespace and sign, then decimal digits.
pub(crate) fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let (neg, t) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let mut v: i32 = 0;
    for b in t.bytes() {
        if !b.is_ascii_digit() {
            break;
        }
        v = v.wrapping_mul(10).wrapping_add((b - b'0') as i32);
    }
    if neg { v.wrapping_neg() } else { v }
}
