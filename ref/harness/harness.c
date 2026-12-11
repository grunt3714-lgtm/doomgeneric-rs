// doomref: the headless reference harness for doomgeneric.
//
// It is the doomgeneric "platform" (DG_* functions, sound and music
// modules) for a machine with no screen, no speaker and no wall clock.
// Everything it does is specified in ref/HARNESS.md; the Rust port's
// runner must behave the same way and write the same tr_out.
//
//   doomref run  CASE OUT WORKDIR
//   doomref wad  CASE OUT
//   doomref math CASE OUT
//
// IWAD names in a case are looked up in $DOOM_IWAD_DIR.
//
// Copyright (C) 2026 the doomgeneric-rs contributors. GPL-2.0-or-later.

#include <dirent.h>
#include <errno.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "doomgeneric.h"
#include "doomkeys.h"
#include "doomstat.h"
#include "d_player.h"
#include "g_game.h"
#include "i_sound.h"
#include "m_fixed.h"
#include "m_misc.h"
#include "m_random.h"
#include "p_local.h"
#include "p_saveg.h"
#include "r_main.h"
#include "r_state.h"
#include "tables.h"
#include "w_wad.h"
#include "z_zone.h"

// Engine globals that no upstream header declares.
extern int prndindex, rndindex;
extern gameaction_t gameaction;
extern char *demoname;
extern byte *demobuffer, *demo_p;
#define DEMOMARKER 0x80

// Config variables that upstream defines in i_sdlsound.c, which the
// harness replaces. They only exist so the config file can name them.
int use_libsamplerate = 0;
float libsamplerate_scale = 0.65f;

// ---------------------------------------------------------------- hashing

#define FNV_OFFSET 0xcbf29ce484222325ULL
#define FNV_PRIME 0x100000001b3ULL

static uint64_t fnv_bytes(uint64_t h, const unsigned char *p, size_t n)
{
    size_t i;
    for (i = 0; i < n; i++)
    {
        h ^= p[i];
        h *= FNV_PRIME;
    }
    return h;
}

// Hash a 32-bit value as 4 little-endian bytes.
static uint64_t fnv_i32(uint64_t h, int32_t v)
{
    unsigned char b[4];
    uint32_t u = (uint32_t) v;
    b[0] = u & 0xff;
    b[1] = (u >> 8) & 0xff;
    b[2] = (u >> 16) & 0xff;
    b[3] = (u >> 24) & 0xff;
    return fnv_bytes(h, b, 4);
}

// ---------------------------------------------------------------- state

static FILE *tr_out;
static uint32_t clock_ms = 1;      // virtual clock; starts at 1 (see HARNESS.md)
static long frame = 0;             // 0 during doomgeneric_Create, then 1..frames
static int draw_index = 0;         // DG_DrawFrame calls within this frame
static const char *dump_dir;        // DOOMREF_DUMP_DIR, debugging only

typedef struct
{
    long frame;
    int pressed;
    unsigned char key;
} key_event_t;

typedef struct
{
    long frame;
    int kind;                      // 1 save, 2 load, 3 exitlevel
    int slot;
    char desc[SAVESTRINGSIZE + 1];
} action_t;

static key_event_t *keys;
static int nkeys, keypos;
static action_t *actions;
static int nactions;

static void die(const char *msg, const char *arg)
{
    fprintf(stderr, "doomref: %s %s\n", msg, arg ? arg : "");
    exit(2);
}

static void *xrealloc(void *p, size_t n)
{
    p = realloc(p, n);
    if (p == NULL)
        die("out of memory", NULL);
    return p;
}

// ---------------------------------------------------------------- platform

void DG_Init(void)
{
}

void DG_DrawFrame(void)
{
    uint64_t h = FNV_OFFSET;
    size_t i, n = (size_t) DOOMGENERIC_RESX * DOOMGENERIC_RESY;

    for (i = 0; i < n; i++)
        h = fnv_i32(h, (int32_t) DG_ScreenBuffer[i]);

    fprintf(tr_out, "V %ld %d %016llx\n", frame, draw_index, (unsigned long long) h);

    // Debugging aid, not part of the trace: DOOMREF_DUMP_DIR=dir writes
    // every frame as dir/<frame>-<index>.ppm.
    if (dump_dir != NULL)
    {
        char path[PATH_MAX];
        FILE *f;

        snprintf(path, sizeof(path), "%s/%06ld-%d.ppm", dump_dir, frame, draw_index);
        f = fopen(path, "wb");
        if (f != NULL)
        {
            fprintf(f, "P6\n%d %d\n255\n", DOOMGENERIC_RESX, DOOMGENERIC_RESY);
            for (i = 0; i < n; i++)
            {
                unsigned char rgb[3];
                rgb[0] = (DG_ScreenBuffer[i] >> 16) & 0xff;
                rgb[1] = (DG_ScreenBuffer[i] >> 8) & 0xff;
                rgb[2] = DG_ScreenBuffer[i] & 0xff;
                fwrite(rgb, 1, 3, f);
            }
            fclose(f);
        }
    }
    draw_index++;
}

void DG_SleepMs(uint32_t ms)
{
    clock_ms += ms;
}

uint32_t DG_GetTicksMs(void)
{
    return clock_ms;
}

int DG_GetKey(int *pressed, unsigned char *key)
{
    if (keypos < nkeys && keys[keypos].frame <= frame)
    {
        *pressed = keys[keypos].pressed;
        *key = keys[keypos].key;
        keypos++;
        return 1;
    }
    return 0;
}

void DG_SetWindowTitle(const char *title)
{
    fprintf(tr_out, "T %ld %s\n", frame, title ? title : "");
}

// ---------------------------------------------------------------- sound

#define NUM_CHANNELS 16

static boolean sfx_prefix;
static uint32_t channel_end[NUM_CHANNELS];

static snddevice_t sound_devices[] = {
    SNDDEVICE_SB, SNDDEVICE_PAS, SNDDEVICE_GUS,
    SNDDEVICE_WAVEBLASTER, SNDDEVICE_SOUNDCANVAS, SNDDEVICE_AWE32,
};

static boolean Snd_Init(boolean use_sfx_prefix)
{
    sfx_prefix = use_sfx_prefix;
    memset(channel_end, 0, sizeof(channel_end));
    return true;
}

static void Snd_Shutdown(void)
{
}

static int Snd_GetSfxLumpNum(sfxinfo_t *sfx)
{
    char namebuf[9];

    if (sfx->link != NULL)
        sfx = sfx->link;

    if (sfx_prefix)
        M_snprintf(namebuf, sizeof(namebuf), "ds%s", sfx->name);
    else
        M_StringCopy(namebuf, sfx->name, sizeof(namebuf));

    return W_GetNumForName(namebuf);
}

static void Snd_Update(void)
{
}

static void Snd_UpdateSoundParams(int channel, int vol, int sep)
{
    fprintf(tr_out, "A %ld param %d %d %d\n", frame, channel, vol, sep);
}

// How long a sound effect plays, in ms: the DMX header's sample count
// times 1000 divided by its sample rate. 0 if the lump is not a DMX sound.
static uint32_t sfx_duration_ms(int lumpnum)
{
    int len = W_LumpLength(lumpnum);
    unsigned char *data;
    uint32_t rate, count, ms = 0;

    if (len < 8)
        return 0;
    data = xrealloc(NULL, len);
    W_ReadLump(lumpnum, data);
    if (data[0] == 3 && data[1] == 0)
    {
        rate = data[2] | (data[3] << 8);
        count = data[4] | (data[5] << 8) | (data[6] << 16) | ((uint32_t) data[7] << 24);
        if (rate != 0)
            ms = (uint32_t) (((uint64_t) count * 1000) / rate);
    }
    free(data);
    return ms;
}

static int Snd_StartSound(sfxinfo_t *sfx, int channel, int vol, int sep)
{
    fprintf(tr_out, "A %ld start %s %d %d %d\n", frame, sfx->name, channel, vol, sep);
    if (channel >= 0 && channel < NUM_CHANNELS)
        channel_end[channel] = clock_ms + sfx_duration_ms(sfx->lumpnum);
    return channel;
}

static void Snd_StopSound(int channel)
{
    fprintf(tr_out, "A %ld stop %d\n", frame, channel);
    if (channel >= 0 && channel < NUM_CHANNELS)
        channel_end[channel] = 0;
}

static boolean Snd_SoundIsPlaying(int channel)
{
    if (channel < 0 || channel >= NUM_CHANNELS)
        return false;
    return clock_ms < channel_end[channel];
}

static void Snd_CacheSounds(sfxinfo_t *sounds, int num_sounds)
{
}

sound_module_t DG_sound_module = {
    sound_devices,
    sizeof(sound_devices) / sizeof(*sound_devices),
    Snd_Init,
    Snd_Shutdown,
    Snd_GetSfxLumpNum,
    Snd_Update,
    Snd_UpdateSoundParams,
    Snd_StartSound,
    Snd_StopSound,
    Snd_SoundIsPlaying,
    Snd_CacheSounds,
};

static boolean music_playing;
static long song_handles;

static boolean Mus_Init(void)
{
    music_playing = false;
    return true;
}

static void Mus_Shutdown(void)
{
}

static void Mus_SetMusicVolume(int volume)
{
    fprintf(tr_out, "A %ld mvol %d\n", frame, volume);
}

static void Mus_Pause(void)
{
    fprintf(tr_out, "A %ld mpause\n", frame);
}

static void Mus_Resume(void)
{
    fprintf(tr_out, "A %ld mresume\n", frame);
}

static void *Mus_RegisterSong(void *data, int len)
{
    uint64_t h = fnv_bytes(FNV_OFFSET, data, len > 0 ? (size_t) len : 0);
    song_handles++;
    fprintf(tr_out, "A %ld mreg %d %016llx\n", frame, len, (unsigned long long) h);
    return (void *) song_handles;
}

static void Mus_UnRegisterSong(void *handle)
{
    fprintf(tr_out, "A %ld munreg\n", frame);
}

static void Mus_PlaySong(void *handle, boolean looping)
{
    fprintf(tr_out, "A %ld mplay %d\n", frame, looping ? 1 : 0);
    music_playing = true;
}

static void Mus_StopSong(void)
{
    fprintf(tr_out, "A %ld mstop\n", frame);
    music_playing = false;
}

static boolean Mus_MusicIsPlaying(void)
{
    return music_playing;
}

static void Mus_Poll(void)
{
}

music_module_t DG_music_module = {
    sound_devices,
    sizeof(sound_devices) / sizeof(*sound_devices),
    Mus_Init,
    Mus_Shutdown,
    Mus_SetMusicVolume,
    Mus_Pause,
    Mus_Resume,
    Mus_RegisterSong,
    Mus_UnRegisterSong,
    Mus_PlaySong,
    Mus_StopSong,
    Mus_MusicIsPlaying,
    Mus_Poll,
};

// ---------------------------------------------------------------- game state

static uint64_t state_hash(void)
{
    uint64_t h = FNV_OFFSET;
    player_t *p = &players[consoleplayer];
    thinker_t *th;
    int i;

    h = fnv_i32(h, gametic);
    h = fnv_i32(h, leveltime);
    h = fnv_i32(h, gamestate);
    h = fnv_i32(h, gameaction);
    h = fnv_i32(h, gameskill);
    h = fnv_i32(h, gameepisode);
    h = fnv_i32(h, gamemap);
    h = fnv_i32(h, paused);
    h = fnv_i32(h, menuactive);
    h = fnv_i32(h, automapactive);
    h = fnv_i32(h, prndindex);
    h = fnv_i32(h, rndindex);

    h = fnv_i32(h, p->playerstate);
    h = fnv_i32(h, p->viewz);
    h = fnv_i32(h, p->viewheight);
    h = fnv_i32(h, p->deltaviewheight);
    h = fnv_i32(h, p->bob);
    h = fnv_i32(h, p->health);
    h = fnv_i32(h, p->armorpoints);
    h = fnv_i32(h, p->armortype);
    for (i = 0; i < NUMPOWERS; i++)
        h = fnv_i32(h, p->powers[i]);
    for (i = 0; i < NUMCARDS; i++)
        h = fnv_i32(h, p->cards[i]);
    h = fnv_i32(h, p->backpack);
    h = fnv_i32(h, p->readyweapon);
    h = fnv_i32(h, p->pendingweapon);
    for (i = 0; i < NUMWEAPONS; i++)
        h = fnv_i32(h, p->weaponowned[i]);
    for (i = 0; i < NUMAMMO; i++)
    {
        h = fnv_i32(h, p->ammo[i]);
        h = fnv_i32(h, p->maxammo[i]);
    }
    h = fnv_i32(h, p->cheats);
    h = fnv_i32(h, p->refire);
    h = fnv_i32(h, p->killcount);
    h = fnv_i32(h, p->itemcount);
    h = fnv_i32(h, p->secretcount);
    h = fnv_i32(h, p->damagecount);
    h = fnv_i32(h, p->bonuscount);
    h = fnv_i32(h, p->extralight);
    h = fnv_i32(h, p->fixedcolormap);

    if (thinkercap.next != NULL)
    {
        for (th = thinkercap.next; th != &thinkercap; th = th->next)
        {
            mobj_t *mo;

            if (th->function.acp1 != (actionf_p1) P_MobjThinker)
                continue;
            mo = (mobj_t *) th;
            h = fnv_i32(h, mo->type);
            h = fnv_i32(h, mo->x);
            h = fnv_i32(h, mo->y);
            h = fnv_i32(h, mo->z);
            h = fnv_i32(h, (int32_t) mo->angle);
            h = fnv_i32(h, mo->momx);
            h = fnv_i32(h, mo->momy);
            h = fnv_i32(h, mo->momz);
            h = fnv_i32(h, mo->health);
            h = fnv_i32(h, mo->tics);
            h = fnv_i32(h, mo->state != NULL ? (int32_t) (mo->state - states) : -1);
            h = fnv_i32(h, mo->flags);
            h = fnv_i32(h, mo->movedir);
            h = fnv_i32(h, mo->movecount);
            h = fnv_i32(h, mo->reactiontime);
            h = fnv_i32(h, mo->threshold);
        }
    }

    for (i = 0; i < numsectors; i++)
    {
        h = fnv_i32(h, sectors[i].floorheight);
        h = fnv_i32(h, sectors[i].ceilingheight);
        h = fnv_i32(h, sectors[i].lightlevel);
        h = fnv_i32(h, sectors[i].special);
        h = fnv_i32(h, sectors[i].floorpic);
        h = fnv_i32(h, sectors[i].ceilingpic);
    }
    return h;
}

// ---------------------------------------------------------------- files

static int cmp_str(const void *a, const void *b)
{
    return strcmp(*(char *const *) a, *(char *const *) b);
}

// Lists every regular file under dir (relative names, sorted bytewise)
// with its size and hash.
static void list_files(const char *dir, const char *rel)
{
    char path[PATH_MAX];
    char **names = NULL;
    int n = 0, i;
    DIR *d;
    struct dirent *e;

    snprintf(path, sizeof(path), "%s%s%s", dir, rel[0] ? "/" : "", rel);
    d = opendir(path);
    if (d == NULL)
        return;
    while ((e = readdir(d)) != NULL)
    {
        if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, ".."))
            continue;
        names = xrealloc(names, sizeof(char *) * (n + 1));
        names[n++] = strdup(e->d_name);
    }
    closedir(d);
    qsort(names, n, sizeof(char *), cmp_str);

    for (i = 0; i < n; i++)
    {
        char sub[PATH_MAX], full[PATH_MAX];
        struct stat st;

        snprintf(sub, sizeof(sub), "%s%s%s", rel, rel[0] ? "/" : "", names[i]);
        snprintf(full, sizeof(full), "%s/%s", dir, sub);
        if (stat(full, &st) != 0)
            continue;
        if (S_ISDIR(st.st_mode))
        {
            list_files(dir, sub);
        }
        else if (S_ISREG(st.st_mode))
        {
            FILE *f = fopen(full, "rb");
            unsigned char buf[65536];
            size_t got;
            uint64_t h = FNV_OFFSET;
            long size = 0;

            if (f == NULL)
                continue;
            while ((got = fread(buf, 1, sizeof(buf), f)) > 0)
            {
                h = fnv_bytes(h, buf, got);
                size += got;
            }
            fclose(f);
            fprintf(tr_out, "G %s %ld %016llx\n", sub, size, (unsigned long long) h);
        }
        free(names[i]);
    }
    free(names);
}

// ---------------------------------------------------------------- case files

static char *iwad_path(const char *name)
{
    const char *dir = getenv("DOOM_IWAD_DIR");
    char *path;

    if (strchr(name, '/') != NULL || !strcmp(name, "..") || !strcmp(name, "."))
        die("bad iwad name", name);
    if (dir == NULL || dir[0] == '\0')
        dir = "/opt/freedoom";
    path = xrealloc(NULL, strlen(dir) + strlen(name) + 2);
    sprintf(path, "%s/%s", dir, name);
    return path;
}

static char *read_line(FILE *f)
{
    static char buf[4096];
    size_t n;

    if (fgets(buf, sizeof(buf), f) == NULL)
        return NULL;
    n = strlen(buf);
    while (n > 0 && (buf[n - 1] == '\n' || buf[n - 1] == '\r'))
        buf[--n] = '\0';
    return buf;
}

static char *case_iwad;
static char **case_args;
static int case_nargs;
static long case_frames;
static char *workdir;
static char *out_path;

static void parse_run_case(const char *path)
{
    FILE *f = fopen(path, "r");
    char *line;

    if (f == NULL)
        die("cannot open case", path);

    while ((line = read_line(f)) != NULL)
    {
        char *tok = strtok(line, " ");

        if (tok == NULL || tok[0] == '#' || !strcmp(tok, "mode"))
            continue;
        if (!strcmp(tok, "iwad"))
        {
            char *name = strtok(NULL, " ");
            if (name == NULL)
                die("iwad needs a name", NULL);
            case_iwad = iwad_path(name);
        }
        else if (!strcmp(tok, "arg"))
        {
            char *a = strtok(NULL, "");
            if (a == NULL)
                die("arg needs a value", NULL);
            case_args = xrealloc(case_args, sizeof(char *) * (case_nargs + 1));
            case_args[case_nargs++] = strdup(a);
        }
        else if (!strcmp(tok, "frames"))
        {
            case_frames = atol(strtok(NULL, " "));
        }
        else if (!strcmp(tok, "key"))
        {
            char *fr = strtok(NULL, " "), *dir = strtok(NULL, " "), *code = strtok(NULL, " ");
            if (fr == NULL || dir == NULL || code == NULL)
                die("bad key line", NULL);
            keys = xrealloc(keys, sizeof(key_event_t) * (nkeys + 1));
            keys[nkeys].frame = atol(fr);
            keys[nkeys].pressed = !strcmp(dir, "down");
            keys[nkeys].key = (unsigned char) strtol(code, NULL, 0);
            if (nkeys > 0 && keys[nkeys].frame < keys[nkeys - 1].frame)
                die("key lines must be in frame order", NULL);
            nkeys++;
        }
        else if (!strcmp(tok, "save") || !strcmp(tok, "load") || !strcmp(tok, "exitlevel"))
        {
            action_t *a;
            char *fr = strtok(NULL, " ");
            if (fr == NULL)
                die("action needs a frame", tok);
            actions = xrealloc(actions, sizeof(action_t) * (nactions + 1));
            a = &actions[nactions++];
            memset(a, 0, sizeof(*a));
            a->frame = atol(fr);
            if (!strcmp(tok, "exitlevel"))
            {
                a->kind = 3;
            }
            else
            {
                char *slot = strtok(NULL, " ");
                if (slot == NULL)
                    die("save/load needs a slot", NULL);
                a->slot = atoi(slot);
                if (a->slot < 0 || a->slot > 5)
                    die("slot must be 0..5", slot);
                if (!strcmp(tok, "save"))
                {
                    char *desc = strtok(NULL, "");
                    a->kind = 1;
                    M_StringCopy(a->desc, desc ? desc : "", sizeof(a->desc));
                }
                else
                {
                    a->kind = 2;
                }
            }
        }
        else
        {
            die("unknown case line", tok);
        }
    }
    fclose(f);
    if (case_iwad == NULL)
        die("case has no iwad line", NULL);
}

// ---------------------------------------------------------------- run mode

static void finish(void)
{
    static int done;

    if (done)
        return;
    done = 1;

    // A demo being recorded (-record) is written the way G_CheckDemoStatus
    // writes it, without its I_Error.
    if (demorecording)
    {
        *demo_p++ = DEMOMARKER;
        M_WriteFile(demoname, demobuffer, demo_p - demobuffer);
        demorecording = false;
    }

    fprintf(tr_out, "E %ld\n", frame);
    list_files(workdir, "");
    fclose(tr_out);
}

static void run_actions(void)
{
    int i;

    for (i = 0; i < nactions; i++)
    {
        action_t *a = &actions[i];

        if (a->frame != frame)
            continue;
        if (a->kind == 1)
        {
            G_SaveGame(a->slot, a->desc);
        }
        else if (a->kind == 2)
        {
            G_LoadGame(P_SaveGameFile(a->slot));
        }
        else if (a->kind == 3 && gamestate == GS_LEVEL)
        {
            G_ExitLevel();
        }
    }
}

static int run_mode(const char *case_path, const char *out, const char *dir)
{
    char **argv;
    int argc = 0, i;

    parse_run_case(case_path);
    dump_dir = getenv("DOOMREF_DUMP_DIR");
    if (dump_dir != NULL && dump_dir[0] == '\0')
        dump_dir = NULL;

    tr_out = fopen(out, "w");
    if (tr_out == NULL)
        die("cannot write", out);
    workdir = realpath(dir, NULL);
    if (workdir == NULL || chdir(workdir) != 0)
        die("bad workdir", dir);
    atexit(finish);

    argv = xrealloc(NULL, sizeof(char *) * (case_nargs + 4));
    argv[argc++] = "doom";
    argv[argc++] = "-iwad";
    argv[argc++] = case_iwad;
    for (i = 0; i < case_nargs; i++)
        argv[argc++] = case_args[i];
    argv[argc] = NULL;

    frame = 0;
    draw_index = 0;
    run_actions();
    doomgeneric_Create(argc, argv);
    fprintf(tr_out, "S %ld %016llx\n", frame, (unsigned long long) state_hash());

    for (frame = 1; frame <= case_frames; frame++)
    {
        draw_index = 0;
        run_actions();
        doomgeneric_Tick();
        fprintf(tr_out, "S %ld %016llx\n", frame, (unsigned long long) state_hash());
    }
    frame = case_frames;
    finish();
    fflush(NULL);
    _exit(0);
}

// ---------------------------------------------------------------- wad mode

static int wad_mode(const char *case_path, const char *out)
{
    FILE *f = fopen(case_path, "r");
    char *line;

    if (f == NULL)
        die("cannot open case", case_path);
    tr_out = fopen(out, "w");
    if (tr_out == NULL)
        die("cannot write", out);

    Z_Init();
    while ((line = read_line(f)) != NULL)
    {
        char *tok = strtok(line, " ");

        if (tok == NULL || tok[0] == '#' || !strcmp(tok, "mode"))
            continue;
        if (!strcmp(tok, "iwad"))
        {
            char *name = strtok(NULL, " ");
            if (name == NULL)
                die("iwad needs a name", NULL);
            if (W_AddFile(iwad_path(name)) == NULL)
                die("cannot load", name);
            fprintf(tr_out, "N %u\n", numlumps);
        }
        else if (!strcmp(tok, "lump") || !strcmp(tok, "index"))
        {
            char *arg = strtok(NULL, " ");
            int num;

            if (arg == NULL)
                die("lump/index needs an argument", NULL);
            if (!strcmp(tok, "lump"))
            {
                num = W_CheckNumForName(arg);
                fprintf(tr_out, "L %s %d", arg, num);
            }
            else
            {
                num = atoi(arg);
                if (num < 0 || (unsigned) num >= numlumps)
                {
                    fprintf(tr_out, "I %d -1\n", num);
                    continue;
                }
                fprintf(tr_out, "I %d %.8s", num, lumpinfo[num].name);
            }
            if (num >= 0)
            {
                int len = W_LumpLength(num);
                unsigned char *data = xrealloc(NULL, len > 0 ? len : 1);
                W_ReadLump(num, data);
                fprintf(tr_out, " %d %016llx", len,
                        (unsigned long long) fnv_bytes(FNV_OFFSET, data, len));
                free(data);
            }
            fprintf(tr_out, "\n");
        }
        else
        {
            die("unknown wad line", tok);
        }
    }
    fclose(f);
    fclose(tr_out);
    return 0;
}

// ---------------------------------------------------------------- math mode

static int math_mode(const char *case_path, const char *out)
{
    FILE *f = fopen(case_path, "r");
    char *line;

    if (f == NULL)
        die("cannot open case", case_path);
    tr_out = fopen(out, "w");
    if (tr_out == NULL)
        die("cannot write", out);

    while ((line = read_line(f)) != NULL)
    {
        char *op = strtok(line, " ");
        long long a[4] = {0, 0, 0, 0};
        int n = 0, i;
        char *t;

        if (op == NULL || op[0] == '#' || !strcmp(op, "mode"))
            continue;
        while (n < 4 && (t = strtok(NULL, " ")) != NULL)
            a[n++] = strtoll(t, NULL, 0);

        fprintf(tr_out, "%s", op);
        for (i = 0; i < n; i++)
            fprintf(tr_out, " %lld", a[i]);
        fprintf(tr_out, " =");

        if (!strcmp(op, "FixedMul") && n == 2)
            fprintf(tr_out, " %d", FixedMul((fixed_t) a[0], (fixed_t) a[1]));
        else if (!strcmp(op, "FixedDiv") && n == 2)
            fprintf(tr_out, " %d", FixedDiv((fixed_t) a[0], (fixed_t) a[1]));
        else if (!strcmp(op, "finesine") && n == 1 && a[0] >= 0 && a[0] < 5 * FINEANGLES / 4)
            fprintf(tr_out, " %d", finesine[a[0]]);
        else if (!strcmp(op, "finetangent") && n == 1 && a[0] >= 0 && a[0] < FINEANGLES / 2)
            fprintf(tr_out, " %d", finetangent[a[0]]);
        else if (!strcmp(op, "tantoangle") && n == 1 && a[0] >= 0 && a[0] <= SLOPERANGE)
            fprintf(tr_out, " %u", (unsigned) tantoangle[a[0]]);
        else if (!strcmp(op, "SlopeDiv") && n == 2)
            fprintf(tr_out, " %d", SlopeDiv((unsigned) a[0], (unsigned) a[1]));
        else if (!strcmp(op, "PointToAngle2") && n == 4)
            fprintf(tr_out, " %u", (unsigned) R_PointToAngle2((fixed_t) a[0], (fixed_t) a[1],
                                                             (fixed_t) a[2], (fixed_t) a[3]));
        else if (!strcmp(op, "AproxDistance") && n == 2)
            fprintf(tr_out, " %d", P_AproxDistance((fixed_t) a[0], (fixed_t) a[1]));
        else if ((!strcmp(op, "M_Random") || !strcmp(op, "P_Random")) && n == 1)
        {
            M_ClearRandom();
            for (i = 0; i < a[0]; i++)
                fprintf(tr_out, " %d", op[0] == 'M' ? M_Random() : P_Random());
        }
        else
            fprintf(tr_out, " ?");
        fprintf(tr_out, "\n");
    }
    fclose(f);
    fclose(tr_out);
    return 0;
}

// ---------------------------------------------------------------- main

int main(int argc, char **argv)
{
    if (argc == 5 && !strcmp(argv[1], "run"))
        return run_mode(argv[2], argv[3], argv[4]);
    if (argc == 4 && !strcmp(argv[1], "wad"))
        return wad_mode(argv[2], argv[3]);
    if (argc == 4 && !strcmp(argv[1], "math"))
        return math_mode(argv[2], argv[3]);

    fprintf(stderr, "usage: doomref run CASE OUT WORKDIR | wad CASE OUT | math CASE OUT\n");
    return 2;
}
