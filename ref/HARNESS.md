# The test harness: how the port is compared with doomgeneric

The original is **doomgeneric** at commit `e257a09527062bfb986b6e5e0780839b6cbd5b71`
(`ref/doomgeneric/`, unmodified), built by `ref/harness/Makefile` with
`gcc -O2 -fwrapv -fno-strict-aliasing` and `-DFEATURE_SOUND`, linked with
`ref/harness/harness.c` instead of a screen frontend. The result is `doomref`.

The port's runner, `port/crates/doom-headless`, must take the same arguments,
read the same case files and write the same trace, byte for byte:

    doomref run  CASE OUT WORKDIR      doom-headless run  CASE OUT WORKDIR
    doomref wad  CASE OUT              doom-headless wad  CASE OUT
    doomref math CASE OUT              doom-headless math CASE OUT

IWAD names in cases are file names in `$DOOM_IWAD_DIR` (`/opt/freedoom` in the
image: Freedoom 0.13.0 `freedoom1.wad` and `freedoom2.wad`). Exit code 3 means
"mode not implemented"; the checks treat it as a mismatch.

`harness.c` is the precise definition. This file explains it.

## Two things the harness normalises in the original

doomgeneric itself is not reproducible from run to run in two places, so no
port could match it there. `ref/harness/wrap_*.c` change exactly these, and
nothing else, without editing `ref/doomgeneric/`:

1. **Save files** (`wrap_p_saveg.c`): pointer fields are written as `1`
   (non-null) or `0` (null) instead of memory addresses. On loading,
   doomgeneric only tests them for null or overwrites them.
2. **Zone memory** (`wrap_z_zone.c`): every `Z_Malloc` block is
   zero-filled and followed by 256 zero bytes. doomgeneric reads
   uninitialised zone memory (the screen before the first wipe after
   `-warp`, gaps in composite textures) and draws columns a little past the
   end of texture and patch data. Without this those reads hit leftover
   memory and zone block headers holding addresses. For the port this
   means: memory the original never wrote reads as 0, and a column read
   that runs past the end of a lump or composite texture (by up to 256
   bytes) reads 0, while one that runs into the next column of the same
   lump or composite reads that column's bytes.

## Case files

Text, one item per line, `#` starts a comment line. `mode run|wad|math` is
informational (the mode is the first argument).

### run mode

    iwad freedoom2.wad
    arg -warp                 one command-line argument per line (rest of line)
    arg 13
    frames 1042               number of frames after start-up
    key 2 down 0x2e           key event: frame, down|up, doom key code (doomkeys.h)
    save 300 3 SAVE17         at the start of frame 300: G_SaveGame(3, "SAVE17")
    load 500 3                at the start of frame 500: G_LoadGame(P_SaveGameFile(3))
    exitlevel 40              at the start of frame 40: G_ExitLevel() if gamestate is GS_LEVEL

The engine is started as `doom -iwad $DOOM_IWAD_DIR/<iwad> <args...>` with
the current directory set to WORKDIR (empty at start; config and saves go
there).

## The platform the engine sees

* **Clock.** A virtual millisecond clock that starts at **1** (not 0:
  `I_GetTime` treats 0 as "not started"). `DG_GetTicksMs` returns it;
  `DG_SleepMs(ms)` adds `ms` to it. Nothing else moves it.
* **Frames.** Frame 0 is `doomgeneric_Create` (which runs `D_DoomMain`,
  including its one `doomgeneric_Tick`). Frames 1..N are one
  `doomgeneric_Tick()` call each. Before each frame the harness runs the
  `save`/`load`/`exitlevel` actions for that frame, in file order.
* **Keys.** `DG_GetKey` returns the next key event whose frame is less than
  or equal to the current frame, in file order, else "no key".
* **Screen.** `DOOMGENERIC_RESX`×`RESY` = 640×400, 32-bit `0x00RRGGBB`
  (doomgeneric's default `rgba8888`; 320×200 scaled ×2, alpha byte 0).
* **Sound effects** (`DG_sound_module`): 16 channels. `GetSfxLumpNum` is the
  lump named `ds<name>` (or `<name>` without the prefix), following `link`.
  `StartSound` logs and records the channel's end time = clock +
  `count*1000/rate` ms from the lump's DMX header (format 3; bytes 2-3 rate,
  4-7 sample count, little-endian; 0 if the lump is shorter than 8 bytes,
  not format 3, or rate 0). `SoundIsPlaying(ch)` is `clock < end[ch]`.
  `StopSound` logs and sets end to 0. Device list: SB, PAS, GUS,
  WaveBlaster, SoundCanvas, AWE32.
* **Music** (`DG_music_module`): logs every call; `MusicIsPlaying` is true
  between `PlaySong` and `StopSong`.
* **End.** After frame N, or if the engine exits on its own (`I_Quit`,
  `I_Error`): if a demo is being recorded (`-record`), the harness appends
  the end marker 0x80 and writes it with `M_WriteFile(demoname, ...)`; then
  it writes the `E` line and the `G` lines.

## Trace lines

Numbers are decimal; hashes are 64-bit FNV-1a (offset `0xcbf29ce484222325`,
prime `0x100000001b3`) printed as 16 lowercase hex digits.

    T <frame> <title>                     DG_SetWindowTitle
    V <frame> <i> <hash>                  i-th DG_DrawFrame in this frame; hash of the
                                          640*400 pixels, each as 4 little-endian bytes
    A <frame> start <sfx name> <ch> <vol> <sep>
    A <frame> param <ch> <vol> <sep>
    A <frame> stop <ch>
    A <frame> mvol <volume> | mpause | mresume | munreg | mstop
    A <frame> mreg <len> <hash of song data>
    A <frame> mplay <looping 0|1>
    S <frame> <hash>                      game state after the frame (below)
    E <frame>                             end of run
    G <path> <size> <hash>                every file in WORKDIR afterwards, sorted
                                          bytewise by path ('/' separated)

### The game state hash (`S`)

FNV-1a over 32-bit little-endian integers, in this order:

1. `gametic, leveltime, gamestate, gameaction, gameskill, gameepisode,
   gamemap, paused, menuactive, automapactive, prndindex, rndindex`
2. the console player: `playerstate, viewz, viewheight, deltaviewheight, bob,
   health, armorpoints, armortype, powers[0..6), cards[0..6), backpack,
   readyweapon, pendingweapon, weaponowned[0..9), (ammo[i], maxammo[i]) for
   i in 0..4, cheats, refire, killcount, itemcount, secretcount, damagecount,
   bonuscount, extralight, fixedcolormap`
3. every thinker whose function is `P_MobjThinker`, in thinker-list order
   (skipped if the list was never initialised): `type, x, y, z, angle, momx,
   momy, momz, health, tics, state index (state - states, or -1), flags,
   movedir, movecount, reactiontime, threshold`
4. every sector in order: `floorheight, ceilingheight, lightlevel, special,
   floorpic, ceilingpic`

## wad mode

    iwad freedoom1.wad      W_AddFile; writes  N <numlumps>
    lump PLAYPAL            W_CheckNumForName; writes  L <name> <num> [<len> <hash>]
    index 17                writes  I <num> <8-char name> <len> <hash>  or  I <num> -1

## math mode

Each line `op args...` is echoed, then ` =` and the result(s):
`FixedMul a b`, `FixedDiv a b`, `finesine i`, `finetangent i`,
`tantoangle i` (unsigned), `SlopeDiv a b`, `PointToAngle2 x1 y1 x2 y2`
(unsigned), `AproxDistance dx dy`, `M_Random n` / `P_Random n` (reset with
`M_ClearRandom`, then n values). Anything else, or an index out of range,
gives ` ?`.

## Categories the checks generate (scripts/swarm/gen.py)

| category | what the cases do |
|---|---|
| wad | lump lookups by name (any case, unknown names) and by index |
| math | random fixed-point, table, random-number and angle calls |
| title | start up and watch the title screen (≤ 320 frames), no input |
| menu | title screen plus random menu keys (never Enter or `y`) |
| demo | start up and watch the attract loop with its demos (400–2500 frames) |
| play | `-warp` to a random map and skill (sometimes `-fast`, `-respawn`, `-nomonsters`), random movement, fire, use, weapons, automap, pause, menus and cheats |
| save | as play, plus saving and loading games, sometimes `-record`; never `-fast` (with `-fast`, every load halves the demons' state tics again, a vanilla bug doomgeneric keeps, until they reach 0 and the game loops forever; a hang cannot be compared) |
| finale | warp to a last map, `exitlevel`, then intermission, text screens, cast |

Filters (`scripts/swarm/run.py`): `all`; `state` = `S E G` lines;
`sound` = `A` lines; `video` = `V T` lines.

## Debugging

`DOOMREF_DUMP_DIR=dir doomref run ...` also writes every frame as
`dir/<frame>-<i>.ppm`. Build doomref yourself with
`python3 scripts/swarm/build.py ref`.
