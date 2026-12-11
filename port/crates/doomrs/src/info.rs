//! Thing state and mobj tables of info.c/info.h (plus the mobj flags of
//! p_mobj.h), transcribed mechanically from ref/doomgeneric/doomgeneric.
//! The tables are data: change them only to follow info.c.

use crate::sounds as sfx;

/// Action function of a state (`A_xxx` in info.c, minus the `A_` prefix).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// `NULL` action.
    None,
    Light0,
    WeaponReady,
    Lower,
    Raise,
    Punch,
    ReFire,
    FirePistol,
    Light1,
    FireShotgun,
    Light2,
    FireShotgun2,
    CheckReload,
    OpenShotgun2,
    LoadShotgun2,
    CloseShotgun2,
    FireCGun,
    GunFlash,
    FireMissile,
    Saw,
    FirePlasma,
    BFGsound,
    FireBFG,
    BFGSpray,
    Explode,
    Pain,
    PlayerScream,
    Fall,
    XScream,
    Look,
    Chase,
    FaceTarget,
    PosAttack,
    Scream,
    SPosAttack,
    VileChase,
    VileStart,
    VileTarget,
    VileAttack,
    StartFire,
    Fire,
    FireCrackle,
    Tracer,
    SkelWhoosh,
    SkelFist,
    SkelMissile,
    FatRaise,
    FatAttack1,
    FatAttack2,
    FatAttack3,
    BossDeath,
    CPosAttack,
    CPosRefire,
    TroopAttack,
    SargAttack,
    HeadAttack,
    BruisAttack,
    SkullAttack,
    Metal,
    SpidRefire,
    BabyMetal,
    BspiAttack,
    Hoof,
    CyberAttack,
    PainAttack,
    PainDie,
    KeenDie,
    BrainPain,
    BrainScream,
    BrainDie,
    BrainAwake,
    BrainSpit,
    SpawnSound,
    SpawnFly,
    BrainExplode,
}

/// `state_t`.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub nextstate: i32,
    pub misc1: i32,
    pub misc2: i32,
}

/// `mobjinfo_t`.
#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

// mobjflag_t (p_mobj.h).
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 0x80;
pub const MF_SPAWNCEILING: i32 = 0x100;
pub const MF_NOGRAVITY: i32 = 0x200;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSLATION: i32 = 0xc000000;
pub const MF_TRANSSHIFT: i32 = 26;

// spritenum_t.
pub const SPR_TROO: i32 = 0;
pub const SPR_SHTG: i32 = 1;
pub const SPR_PUNG: i32 = 2;
pub const SPR_PISG: i32 = 3;
pub const SPR_PISF: i32 = 4;
pub const SPR_SHTF: i32 = 5;
pub const SPR_SHT2: i32 = 6;
pub const SPR_CHGG: i32 = 7;
pub const SPR_CHGF: i32 = 8;
pub const SPR_MISG: i32 = 9;
pub const SPR_MISF: i32 = 10;
pub const SPR_SAWG: i32 = 11;
pub const SPR_PLSG: i32 = 12;
pub const SPR_PLSF: i32 = 13;
pub const SPR_BFGG: i32 = 14;
pub const SPR_BFGF: i32 = 15;
pub const SPR_BLUD: i32 = 16;
pub const SPR_PUFF: i32 = 17;
pub const SPR_BAL1: i32 = 18;
pub const SPR_BAL2: i32 = 19;
pub const SPR_PLSS: i32 = 20;
pub const SPR_PLSE: i32 = 21;
pub const SPR_MISL: i32 = 22;
pub const SPR_BFS1: i32 = 23;
pub const SPR_BFE1: i32 = 24;
pub const SPR_BFE2: i32 = 25;
pub const SPR_TFOG: i32 = 26;
pub const SPR_IFOG: i32 = 27;
pub const SPR_PLAY: i32 = 28;
pub const SPR_POSS: i32 = 29;
pub const SPR_SPOS: i32 = 30;
pub const SPR_VILE: i32 = 31;
pub const SPR_FIRE: i32 = 32;
pub const SPR_FATB: i32 = 33;
pub const SPR_FBXP: i32 = 34;
pub const SPR_SKEL: i32 = 35;
pub const SPR_MANF: i32 = 36;
pub const SPR_FATT: i32 = 37;
pub const SPR_CPOS: i32 = 38;
pub const SPR_SARG: i32 = 39;
pub const SPR_HEAD: i32 = 40;
pub const SPR_BAL7: i32 = 41;
pub const SPR_BOSS: i32 = 42;
pub const SPR_BOS2: i32 = 43;
pub const SPR_SKUL: i32 = 44;
pub const SPR_SPID: i32 = 45;
pub const SPR_BSPI: i32 = 46;
pub const SPR_APLS: i32 = 47;
pub const SPR_APBX: i32 = 48;
pub const SPR_CYBR: i32 = 49;
pub const SPR_PAIN: i32 = 50;
pub const SPR_SSWV: i32 = 51;
pub const SPR_KEEN: i32 = 52;
pub const SPR_BBRN: i32 = 53;
pub const SPR_BOSF: i32 = 54;
pub const SPR_ARM1: i32 = 55;
pub const SPR_ARM2: i32 = 56;
pub const SPR_BAR1: i32 = 57;
pub const SPR_BEXP: i32 = 58;
pub const SPR_FCAN: i32 = 59;
pub const SPR_BON1: i32 = 60;
pub const SPR_BON2: i32 = 61;
pub const SPR_BKEY: i32 = 62;
pub const SPR_RKEY: i32 = 63;
pub const SPR_YKEY: i32 = 64;
pub const SPR_BSKU: i32 = 65;
pub const SPR_RSKU: i32 = 66;
pub const SPR_YSKU: i32 = 67;
pub const SPR_STIM: i32 = 68;
pub const SPR_MEDI: i32 = 69;
pub const SPR_SOUL: i32 = 70;
pub const SPR_PINV: i32 = 71;
pub const SPR_PSTR: i32 = 72;
pub const SPR_PINS: i32 = 73;
pub const SPR_MEGA: i32 = 74;
pub const SPR_SUIT: i32 = 75;
pub const SPR_PMAP: i32 = 76;
pub const SPR_PVIS: i32 = 77;
pub const SPR_CLIP: i32 = 78;
pub const SPR_AMMO: i32 = 79;
pub const SPR_ROCK: i32 = 80;
pub const SPR_BROK: i32 = 81;
pub const SPR_CELL: i32 = 82;
pub const SPR_CELP: i32 = 83;
pub const SPR_SHEL: i32 = 84;
pub const SPR_SBOX: i32 = 85;
pub const SPR_BPAK: i32 = 86;
pub const SPR_BFUG: i32 = 87;
pub const SPR_MGUN: i32 = 88;
pub const SPR_CSAW: i32 = 89;
pub const SPR_LAUN: i32 = 90;
pub const SPR_PLAS: i32 = 91;
pub const SPR_SHOT: i32 = 92;
pub const SPR_SGN2: i32 = 93;
pub const SPR_COLU: i32 = 94;
pub const SPR_SMT2: i32 = 95;
pub const SPR_GOR1: i32 = 96;
pub const SPR_POL2: i32 = 97;
pub const SPR_POL5: i32 = 98;
pub const SPR_POL4: i32 = 99;
pub const SPR_POL3: i32 = 100;
pub const SPR_POL1: i32 = 101;
pub const SPR_POL6: i32 = 102;
pub const SPR_GOR2: i32 = 103;
pub const SPR_GOR3: i32 = 104;
pub const SPR_GOR4: i32 = 105;
pub const SPR_GOR5: i32 = 106;
pub const SPR_SMIT: i32 = 107;
pub const SPR_COL1: i32 = 108;
pub const SPR_COL2: i32 = 109;
pub const SPR_COL3: i32 = 110;
pub const SPR_COL4: i32 = 111;
pub const SPR_CAND: i32 = 112;
pub const SPR_CBRA: i32 = 113;
pub const SPR_COL6: i32 = 114;
pub const SPR_TRE1: i32 = 115;
pub const SPR_TRE2: i32 = 116;
pub const SPR_ELEC: i32 = 117;
pub const SPR_CEYE: i32 = 118;
pub const SPR_FSKU: i32 = 119;
pub const SPR_COL5: i32 = 120;
pub const SPR_TBLU: i32 = 121;
pub const SPR_TGRN: i32 = 122;
pub const SPR_TRED: i32 = 123;
pub const SPR_SMBT: i32 = 124;
pub const SPR_SMGT: i32 = 125;
pub const SPR_SMRT: i32 = 126;
pub const SPR_HDB1: i32 = 127;
pub const SPR_HDB2: i32 = 128;
pub const SPR_HDB3: i32 = 129;
pub const SPR_HDB4: i32 = 130;
pub const SPR_HDB5: i32 = 131;
pub const SPR_HDB6: i32 = 132;
pub const SPR_POB1: i32 = 133;
pub const SPR_POB2: i32 = 134;
pub const SPR_BRS1: i32 = 135;
pub const SPR_TLMP: i32 = 136;
pub const SPR_TLP2: i32 = 137;
pub const NUMSPRITES: usize = 138;

/// `sprnames[]` (without the terminating NULL).
#[rustfmt::skip]
pub static SPRNAMES: [&str; NUMSPRITES] = [
    "TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG",
    "MISF", "SAWG", "PLSG", "PLSF", "BFGG", "BFGF", "BLUD", "PUFF", "BAL1", "BAL2",
    "PLSS", "PLSE", "MISL", "BFS1", "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS",
    "SPOS", "VILE", "FIRE", "FATB", "FBXP", "SKEL", "MANF", "FATT", "CPOS", "SARG",
    "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS", "APBX", "CYBR",
    "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN",
    "BON1", "BON2", "BKEY", "RKEY", "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI",
    "SOUL", "PINV", "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO",
    "ROCK", "BROK", "CELL", "CELP", "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW",
    "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2", "GOR1", "POL2", "POL5", "POL4",
    "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT", "COL1", "COL2",
    "COL3", "COL4", "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU",
    "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1", "HDB2", "HDB3",
    "HDB4", "HDB5", "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2",
];

// statenum_t.
pub const S_NULL: i32 = 0;
pub const S_LIGHTDONE: i32 = 1;
pub const S_PUNCH: i32 = 2;
pub const S_PUNCHDOWN: i32 = 3;
pub const S_PUNCHUP: i32 = 4;
pub const S_PUNCH1: i32 = 5;
pub const S_PUNCH2: i32 = 6;
pub const S_PUNCH3: i32 = 7;
pub const S_PUNCH4: i32 = 8;
pub const S_PUNCH5: i32 = 9;
pub const S_PISTOL: i32 = 10;
pub const S_PISTOLDOWN: i32 = 11;
pub const S_PISTOLUP: i32 = 12;
pub const S_PISTOL1: i32 = 13;
pub const S_PISTOL2: i32 = 14;
pub const S_PISTOL3: i32 = 15;
pub const S_PISTOL4: i32 = 16;
pub const S_PISTOLFLASH: i32 = 17;
pub const S_SGUN: i32 = 18;
pub const S_SGUNDOWN: i32 = 19;
pub const S_SGUNUP: i32 = 20;
pub const S_SGUN1: i32 = 21;
pub const S_SGUN2: i32 = 22;
pub const S_SGUN3: i32 = 23;
pub const S_SGUN4: i32 = 24;
pub const S_SGUN5: i32 = 25;
pub const S_SGUN6: i32 = 26;
pub const S_SGUN7: i32 = 27;
pub const S_SGUN8: i32 = 28;
pub const S_SGUN9: i32 = 29;
pub const S_SGUNFLASH1: i32 = 30;
pub const S_SGUNFLASH2: i32 = 31;
pub const S_DSGUN: i32 = 32;
pub const S_DSGUNDOWN: i32 = 33;
pub const S_DSGUNUP: i32 = 34;
pub const S_DSGUN1: i32 = 35;
pub const S_DSGUN2: i32 = 36;
pub const S_DSGUN3: i32 = 37;
pub const S_DSGUN4: i32 = 38;
pub const S_DSGUN5: i32 = 39;
pub const S_DSGUN6: i32 = 40;
pub const S_DSGUN7: i32 = 41;
pub const S_DSGUN8: i32 = 42;
pub const S_DSGUN9: i32 = 43;
pub const S_DSGUN10: i32 = 44;
pub const S_DSNR1: i32 = 45;
pub const S_DSNR2: i32 = 46;
pub const S_DSGUNFLASH1: i32 = 47;
pub const S_DSGUNFLASH2: i32 = 48;
pub const S_CHAIN: i32 = 49;
pub const S_CHAINDOWN: i32 = 50;
pub const S_CHAINUP: i32 = 51;
pub const S_CHAIN1: i32 = 52;
pub const S_CHAIN2: i32 = 53;
pub const S_CHAIN3: i32 = 54;
pub const S_CHAINFLASH1: i32 = 55;
pub const S_CHAINFLASH2: i32 = 56;
pub const S_MISSILE: i32 = 57;
pub const S_MISSILEDOWN: i32 = 58;
pub const S_MISSILEUP: i32 = 59;
pub const S_MISSILE1: i32 = 60;
pub const S_MISSILE2: i32 = 61;
pub const S_MISSILE3: i32 = 62;
pub const S_MISSILEFLASH1: i32 = 63;
pub const S_MISSILEFLASH2: i32 = 64;
pub const S_MISSILEFLASH3: i32 = 65;
pub const S_MISSILEFLASH4: i32 = 66;
pub const S_SAW: i32 = 67;
pub const S_SAWB: i32 = 68;
pub const S_SAWDOWN: i32 = 69;
pub const S_SAWUP: i32 = 70;
pub const S_SAW1: i32 = 71;
pub const S_SAW2: i32 = 72;
pub const S_SAW3: i32 = 73;
pub const S_PLASMA: i32 = 74;
pub const S_PLASMADOWN: i32 = 75;
pub const S_PLASMAUP: i32 = 76;
pub const S_PLASMA1: i32 = 77;
pub const S_PLASMA2: i32 = 78;
pub const S_PLASMAFLASH1: i32 = 79;
pub const S_PLASMAFLASH2: i32 = 80;
pub const S_BFG: i32 = 81;
pub const S_BFGDOWN: i32 = 82;
pub const S_BFGUP: i32 = 83;
pub const S_BFG1: i32 = 84;
pub const S_BFG2: i32 = 85;
pub const S_BFG3: i32 = 86;
pub const S_BFG4: i32 = 87;
pub const S_BFGFLASH1: i32 = 88;
pub const S_BFGFLASH2: i32 = 89;
pub const S_BLOOD1: i32 = 90;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_PUFF1: i32 = 93;
pub const S_PUFF2: i32 = 94;
pub const S_PUFF3: i32 = 95;
pub const S_PUFF4: i32 = 96;
pub const S_TBALL1: i32 = 97;
pub const S_TBALL2: i32 = 98;
pub const S_TBALLX1: i32 = 99;
pub const S_TBALLX2: i32 = 100;
pub const S_TBALLX3: i32 = 101;
pub const S_RBALL1: i32 = 102;
pub const S_RBALL2: i32 = 103;
pub const S_RBALLX1: i32 = 104;
pub const S_RBALLX2: i32 = 105;
pub const S_RBALLX3: i32 = 106;
pub const S_PLASBALL: i32 = 107;
pub const S_PLASBALL2: i32 = 108;
pub const S_PLASEXP: i32 = 109;
pub const S_PLASEXP2: i32 = 110;
pub const S_PLASEXP3: i32 = 111;
pub const S_PLASEXP4: i32 = 112;
pub const S_PLASEXP5: i32 = 113;
pub const S_ROCKET: i32 = 114;
pub const S_BFGSHOT: i32 = 115;
pub const S_BFGSHOT2: i32 = 116;
pub const S_BFGLAND: i32 = 117;
pub const S_BFGLAND2: i32 = 118;
pub const S_BFGLAND3: i32 = 119;
pub const S_BFGLAND4: i32 = 120;
pub const S_BFGLAND5: i32 = 121;
pub const S_BFGLAND6: i32 = 122;
pub const S_BFGEXP: i32 = 123;
pub const S_BFGEXP2: i32 = 124;
pub const S_BFGEXP3: i32 = 125;
pub const S_BFGEXP4: i32 = 126;
pub const S_EXPLODE1: i32 = 127;
pub const S_EXPLODE2: i32 = 128;
pub const S_EXPLODE3: i32 = 129;
pub const S_TFOG: i32 = 130;
pub const S_TFOG01: i32 = 131;
pub const S_TFOG02: i32 = 132;
pub const S_TFOG2: i32 = 133;
pub const S_TFOG3: i32 = 134;
pub const S_TFOG4: i32 = 135;
pub const S_TFOG5: i32 = 136;
pub const S_TFOG6: i32 = 137;
pub const S_TFOG7: i32 = 138;
pub const S_TFOG8: i32 = 139;
pub const S_TFOG9: i32 = 140;
pub const S_TFOG10: i32 = 141;
pub const S_IFOG: i32 = 142;
pub const S_IFOG01: i32 = 143;
pub const S_IFOG02: i32 = 144;
pub const S_IFOG2: i32 = 145;
pub const S_IFOG3: i32 = 146;
pub const S_IFOG4: i32 = 147;
pub const S_IFOG5: i32 = 148;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_RUN2: i32 = 151;
pub const S_PLAY_RUN3: i32 = 152;
pub const S_PLAY_RUN4: i32 = 153;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_PLAY_PAIN: i32 = 156;
pub const S_PLAY_PAIN2: i32 = 157;
pub const S_PLAY_DIE1: i32 = 158;
pub const S_PLAY_DIE2: i32 = 159;
pub const S_PLAY_DIE3: i32 = 160;
pub const S_PLAY_DIE4: i32 = 161;
pub const S_PLAY_DIE5: i32 = 162;
pub const S_PLAY_DIE6: i32 = 163;
pub const S_PLAY_DIE7: i32 = 164;
pub const S_PLAY_XDIE1: i32 = 165;
pub const S_PLAY_XDIE2: i32 = 166;
pub const S_PLAY_XDIE3: i32 = 167;
pub const S_PLAY_XDIE4: i32 = 168;
pub const S_PLAY_XDIE5: i32 = 169;
pub const S_PLAY_XDIE6: i32 = 170;
pub const S_PLAY_XDIE7: i32 = 171;
pub const S_PLAY_XDIE8: i32 = 172;
pub const S_PLAY_XDIE9: i32 = 173;
pub const S_POSS_STND: i32 = 174;
pub const S_POSS_STND2: i32 = 175;
pub const S_POSS_RUN1: i32 = 176;
pub const S_POSS_RUN2: i32 = 177;
pub const S_POSS_RUN3: i32 = 178;
pub const S_POSS_RUN4: i32 = 179;
pub const S_POSS_RUN5: i32 = 180;
pub const S_POSS_RUN6: i32 = 181;
pub const S_POSS_RUN7: i32 = 182;
pub const S_POSS_RUN8: i32 = 183;
pub const S_POSS_ATK1: i32 = 184;
pub const S_POSS_ATK2: i32 = 185;
pub const S_POSS_ATK3: i32 = 186;
pub const S_POSS_PAIN: i32 = 187;
pub const S_POSS_PAIN2: i32 = 188;
pub const S_POSS_DIE1: i32 = 189;
pub const S_POSS_DIE2: i32 = 190;
pub const S_POSS_DIE3: i32 = 191;
pub const S_POSS_DIE4: i32 = 192;
pub const S_POSS_DIE5: i32 = 193;
pub const S_POSS_XDIE1: i32 = 194;
pub const S_POSS_XDIE2: i32 = 195;
pub const S_POSS_XDIE3: i32 = 196;
pub const S_POSS_XDIE4: i32 = 197;
pub const S_POSS_XDIE5: i32 = 198;
pub const S_POSS_XDIE6: i32 = 199;
pub const S_POSS_XDIE7: i32 = 200;
pub const S_POSS_XDIE8: i32 = 201;
pub const S_POSS_XDIE9: i32 = 202;
pub const S_POSS_RAISE1: i32 = 203;
pub const S_POSS_RAISE2: i32 = 204;
pub const S_POSS_RAISE3: i32 = 205;
pub const S_POSS_RAISE4: i32 = 206;
pub const S_SPOS_STND: i32 = 207;
pub const S_SPOS_STND2: i32 = 208;
pub const S_SPOS_RUN1: i32 = 209;
pub const S_SPOS_RUN2: i32 = 210;
pub const S_SPOS_RUN3: i32 = 211;
pub const S_SPOS_RUN4: i32 = 212;
pub const S_SPOS_RUN5: i32 = 213;
pub const S_SPOS_RUN6: i32 = 214;
pub const S_SPOS_RUN7: i32 = 215;
pub const S_SPOS_RUN8: i32 = 216;
pub const S_SPOS_ATK1: i32 = 217;
pub const S_SPOS_ATK2: i32 = 218;
pub const S_SPOS_ATK3: i32 = 219;
pub const S_SPOS_PAIN: i32 = 220;
pub const S_SPOS_PAIN2: i32 = 221;
pub const S_SPOS_DIE1: i32 = 222;
pub const S_SPOS_DIE2: i32 = 223;
pub const S_SPOS_DIE3: i32 = 224;
pub const S_SPOS_DIE4: i32 = 225;
pub const S_SPOS_DIE5: i32 = 226;
pub const S_SPOS_XDIE1: i32 = 227;
pub const S_SPOS_XDIE2: i32 = 228;
pub const S_SPOS_XDIE3: i32 = 229;
pub const S_SPOS_XDIE4: i32 = 230;
pub const S_SPOS_XDIE5: i32 = 231;
pub const S_SPOS_XDIE6: i32 = 232;
pub const S_SPOS_XDIE7: i32 = 233;
pub const S_SPOS_XDIE8: i32 = 234;
pub const S_SPOS_XDIE9: i32 = 235;
pub const S_SPOS_RAISE1: i32 = 236;
pub const S_SPOS_RAISE2: i32 = 237;
pub const S_SPOS_RAISE3: i32 = 238;
pub const S_SPOS_RAISE4: i32 = 239;
pub const S_SPOS_RAISE5: i32 = 240;
pub const S_VILE_STND: i32 = 241;
pub const S_VILE_STND2: i32 = 242;
pub const S_VILE_RUN1: i32 = 243;
pub const S_VILE_RUN2: i32 = 244;
pub const S_VILE_RUN3: i32 = 245;
pub const S_VILE_RUN4: i32 = 246;
pub const S_VILE_RUN5: i32 = 247;
pub const S_VILE_RUN6: i32 = 248;
pub const S_VILE_RUN7: i32 = 249;
pub const S_VILE_RUN8: i32 = 250;
pub const S_VILE_RUN9: i32 = 251;
pub const S_VILE_RUN10: i32 = 252;
pub const S_VILE_RUN11: i32 = 253;
pub const S_VILE_RUN12: i32 = 254;
pub const S_VILE_ATK1: i32 = 255;
pub const S_VILE_ATK2: i32 = 256;
pub const S_VILE_ATK3: i32 = 257;
pub const S_VILE_ATK4: i32 = 258;
pub const S_VILE_ATK5: i32 = 259;
pub const S_VILE_ATK6: i32 = 260;
pub const S_VILE_ATK7: i32 = 261;
pub const S_VILE_ATK8: i32 = 262;
pub const S_VILE_ATK9: i32 = 263;
pub const S_VILE_ATK10: i32 = 264;
pub const S_VILE_ATK11: i32 = 265;
pub const S_VILE_HEAL1: i32 = 266;
pub const S_VILE_HEAL2: i32 = 267;
pub const S_VILE_HEAL3: i32 = 268;
pub const S_VILE_PAIN: i32 = 269;
pub const S_VILE_PAIN2: i32 = 270;
pub const S_VILE_DIE1: i32 = 271;
pub const S_VILE_DIE2: i32 = 272;
pub const S_VILE_DIE3: i32 = 273;
pub const S_VILE_DIE4: i32 = 274;
pub const S_VILE_DIE5: i32 = 275;
pub const S_VILE_DIE6: i32 = 276;
pub const S_VILE_DIE7: i32 = 277;
pub const S_VILE_DIE8: i32 = 278;
pub const S_VILE_DIE9: i32 = 279;
pub const S_VILE_DIE10: i32 = 280;
pub const S_FIRE1: i32 = 281;
pub const S_FIRE2: i32 = 282;
pub const S_FIRE3: i32 = 283;
pub const S_FIRE4: i32 = 284;
pub const S_FIRE5: i32 = 285;
pub const S_FIRE6: i32 = 286;
pub const S_FIRE7: i32 = 287;
pub const S_FIRE8: i32 = 288;
pub const S_FIRE9: i32 = 289;
pub const S_FIRE10: i32 = 290;
pub const S_FIRE11: i32 = 291;
pub const S_FIRE12: i32 = 292;
pub const S_FIRE13: i32 = 293;
pub const S_FIRE14: i32 = 294;
pub const S_FIRE15: i32 = 295;
pub const S_FIRE16: i32 = 296;
pub const S_FIRE17: i32 = 297;
pub const S_FIRE18: i32 = 298;
pub const S_FIRE19: i32 = 299;
pub const S_FIRE20: i32 = 300;
pub const S_FIRE21: i32 = 301;
pub const S_FIRE22: i32 = 302;
pub const S_FIRE23: i32 = 303;
pub const S_FIRE24: i32 = 304;
pub const S_FIRE25: i32 = 305;
pub const S_FIRE26: i32 = 306;
pub const S_FIRE27: i32 = 307;
pub const S_FIRE28: i32 = 308;
pub const S_FIRE29: i32 = 309;
pub const S_FIRE30: i32 = 310;
pub const S_SMOKE1: i32 = 311;
pub const S_SMOKE2: i32 = 312;
pub const S_SMOKE3: i32 = 313;
pub const S_SMOKE4: i32 = 314;
pub const S_SMOKE5: i32 = 315;
pub const S_TRACER: i32 = 316;
pub const S_TRACER2: i32 = 317;
pub const S_TRACEEXP1: i32 = 318;
pub const S_TRACEEXP2: i32 = 319;
pub const S_TRACEEXP3: i32 = 320;
pub const S_SKEL_STND: i32 = 321;
pub const S_SKEL_STND2: i32 = 322;
pub const S_SKEL_RUN1: i32 = 323;
pub const S_SKEL_RUN2: i32 = 324;
pub const S_SKEL_RUN3: i32 = 325;
pub const S_SKEL_RUN4: i32 = 326;
pub const S_SKEL_RUN5: i32 = 327;
pub const S_SKEL_RUN6: i32 = 328;
pub const S_SKEL_RUN7: i32 = 329;
pub const S_SKEL_RUN8: i32 = 330;
pub const S_SKEL_RUN9: i32 = 331;
pub const S_SKEL_RUN10: i32 = 332;
pub const S_SKEL_RUN11: i32 = 333;
pub const S_SKEL_RUN12: i32 = 334;
pub const S_SKEL_FIST1: i32 = 335;
pub const S_SKEL_FIST2: i32 = 336;
pub const S_SKEL_FIST3: i32 = 337;
pub const S_SKEL_FIST4: i32 = 338;
pub const S_SKEL_MISS1: i32 = 339;
pub const S_SKEL_MISS2: i32 = 340;
pub const S_SKEL_MISS3: i32 = 341;
pub const S_SKEL_MISS4: i32 = 342;
pub const S_SKEL_PAIN: i32 = 343;
pub const S_SKEL_PAIN2: i32 = 344;
pub const S_SKEL_DIE1: i32 = 345;
pub const S_SKEL_DIE2: i32 = 346;
pub const S_SKEL_DIE3: i32 = 347;
pub const S_SKEL_DIE4: i32 = 348;
pub const S_SKEL_DIE5: i32 = 349;
pub const S_SKEL_DIE6: i32 = 350;
pub const S_SKEL_RAISE1: i32 = 351;
pub const S_SKEL_RAISE2: i32 = 352;
pub const S_SKEL_RAISE3: i32 = 353;
pub const S_SKEL_RAISE4: i32 = 354;
pub const S_SKEL_RAISE5: i32 = 355;
pub const S_SKEL_RAISE6: i32 = 356;
pub const S_FATSHOT1: i32 = 357;
pub const S_FATSHOT2: i32 = 358;
pub const S_FATSHOTX1: i32 = 359;
pub const S_FATSHOTX2: i32 = 360;
pub const S_FATSHOTX3: i32 = 361;
pub const S_FATT_STND: i32 = 362;
pub const S_FATT_STND2: i32 = 363;
pub const S_FATT_RUN1: i32 = 364;
pub const S_FATT_RUN2: i32 = 365;
pub const S_FATT_RUN3: i32 = 366;
pub const S_FATT_RUN4: i32 = 367;
pub const S_FATT_RUN5: i32 = 368;
pub const S_FATT_RUN6: i32 = 369;
pub const S_FATT_RUN7: i32 = 370;
pub const S_FATT_RUN8: i32 = 371;
pub const S_FATT_RUN9: i32 = 372;
pub const S_FATT_RUN10: i32 = 373;
pub const S_FATT_RUN11: i32 = 374;
pub const S_FATT_RUN12: i32 = 375;
pub const S_FATT_ATK1: i32 = 376;
pub const S_FATT_ATK2: i32 = 377;
pub const S_FATT_ATK3: i32 = 378;
pub const S_FATT_ATK4: i32 = 379;
pub const S_FATT_ATK5: i32 = 380;
pub const S_FATT_ATK6: i32 = 381;
pub const S_FATT_ATK7: i32 = 382;
pub const S_FATT_ATK8: i32 = 383;
pub const S_FATT_ATK9: i32 = 384;
pub const S_FATT_ATK10: i32 = 385;
pub const S_FATT_PAIN: i32 = 386;
pub const S_FATT_PAIN2: i32 = 387;
pub const S_FATT_DIE1: i32 = 388;
pub const S_FATT_DIE2: i32 = 389;
pub const S_FATT_DIE3: i32 = 390;
pub const S_FATT_DIE4: i32 = 391;
pub const S_FATT_DIE5: i32 = 392;
pub const S_FATT_DIE6: i32 = 393;
pub const S_FATT_DIE7: i32 = 394;
pub const S_FATT_DIE8: i32 = 395;
pub const S_FATT_DIE9: i32 = 396;
pub const S_FATT_DIE10: i32 = 397;
pub const S_FATT_RAISE1: i32 = 398;
pub const S_FATT_RAISE2: i32 = 399;
pub const S_FATT_RAISE3: i32 = 400;
pub const S_FATT_RAISE4: i32 = 401;
pub const S_FATT_RAISE5: i32 = 402;
pub const S_FATT_RAISE6: i32 = 403;
pub const S_FATT_RAISE7: i32 = 404;
pub const S_FATT_RAISE8: i32 = 405;
pub const S_CPOS_STND: i32 = 406;
pub const S_CPOS_STND2: i32 = 407;
pub const S_CPOS_RUN1: i32 = 408;
pub const S_CPOS_RUN2: i32 = 409;
pub const S_CPOS_RUN3: i32 = 410;
pub const S_CPOS_RUN4: i32 = 411;
pub const S_CPOS_RUN5: i32 = 412;
pub const S_CPOS_RUN6: i32 = 413;
pub const S_CPOS_RUN7: i32 = 414;
pub const S_CPOS_RUN8: i32 = 415;
pub const S_CPOS_ATK1: i32 = 416;
pub const S_CPOS_ATK2: i32 = 417;
pub const S_CPOS_ATK3: i32 = 418;
pub const S_CPOS_ATK4: i32 = 419;
pub const S_CPOS_PAIN: i32 = 420;
pub const S_CPOS_PAIN2: i32 = 421;
pub const S_CPOS_DIE1: i32 = 422;
pub const S_CPOS_DIE2: i32 = 423;
pub const S_CPOS_DIE3: i32 = 424;
pub const S_CPOS_DIE4: i32 = 425;
pub const S_CPOS_DIE5: i32 = 426;
pub const S_CPOS_DIE6: i32 = 427;
pub const S_CPOS_DIE7: i32 = 428;
pub const S_CPOS_XDIE1: i32 = 429;
pub const S_CPOS_XDIE2: i32 = 430;
pub const S_CPOS_XDIE3: i32 = 431;
pub const S_CPOS_XDIE4: i32 = 432;
pub const S_CPOS_XDIE5: i32 = 433;
pub const S_CPOS_XDIE6: i32 = 434;
pub const S_CPOS_RAISE1: i32 = 435;
pub const S_CPOS_RAISE2: i32 = 436;
pub const S_CPOS_RAISE3: i32 = 437;
pub const S_CPOS_RAISE4: i32 = 438;
pub const S_CPOS_RAISE5: i32 = 439;
pub const S_CPOS_RAISE6: i32 = 440;
pub const S_CPOS_RAISE7: i32 = 441;
pub const S_TROO_STND: i32 = 442;
pub const S_TROO_STND2: i32 = 443;
pub const S_TROO_RUN1: i32 = 444;
pub const S_TROO_RUN2: i32 = 445;
pub const S_TROO_RUN3: i32 = 446;
pub const S_TROO_RUN4: i32 = 447;
pub const S_TROO_RUN5: i32 = 448;
pub const S_TROO_RUN6: i32 = 449;
pub const S_TROO_RUN7: i32 = 450;
pub const S_TROO_RUN8: i32 = 451;
pub const S_TROO_ATK1: i32 = 452;
pub const S_TROO_ATK2: i32 = 453;
pub const S_TROO_ATK3: i32 = 454;
pub const S_TROO_PAIN: i32 = 455;
pub const S_TROO_PAIN2: i32 = 456;
pub const S_TROO_DIE1: i32 = 457;
pub const S_TROO_DIE2: i32 = 458;
pub const S_TROO_DIE3: i32 = 459;
pub const S_TROO_DIE4: i32 = 460;
pub const S_TROO_DIE5: i32 = 461;
pub const S_TROO_XDIE1: i32 = 462;
pub const S_TROO_XDIE2: i32 = 463;
pub const S_TROO_XDIE3: i32 = 464;
pub const S_TROO_XDIE4: i32 = 465;
pub const S_TROO_XDIE5: i32 = 466;
pub const S_TROO_XDIE6: i32 = 467;
pub const S_TROO_XDIE7: i32 = 468;
pub const S_TROO_XDIE8: i32 = 469;
pub const S_TROO_RAISE1: i32 = 470;
pub const S_TROO_RAISE2: i32 = 471;
pub const S_TROO_RAISE3: i32 = 472;
pub const S_TROO_RAISE4: i32 = 473;
pub const S_TROO_RAISE5: i32 = 474;
pub const S_SARG_STND: i32 = 475;
pub const S_SARG_STND2: i32 = 476;
pub const S_SARG_RUN1: i32 = 477;
pub const S_SARG_RUN2: i32 = 478;
pub const S_SARG_RUN3: i32 = 479;
pub const S_SARG_RUN4: i32 = 480;
pub const S_SARG_RUN5: i32 = 481;
pub const S_SARG_RUN6: i32 = 482;
pub const S_SARG_RUN7: i32 = 483;
pub const S_SARG_RUN8: i32 = 484;
pub const S_SARG_ATK1: i32 = 485;
pub const S_SARG_ATK2: i32 = 486;
pub const S_SARG_ATK3: i32 = 487;
pub const S_SARG_PAIN: i32 = 488;
pub const S_SARG_PAIN2: i32 = 489;
pub const S_SARG_DIE1: i32 = 490;
pub const S_SARG_DIE2: i32 = 491;
pub const S_SARG_DIE3: i32 = 492;
pub const S_SARG_DIE4: i32 = 493;
pub const S_SARG_DIE5: i32 = 494;
pub const S_SARG_DIE6: i32 = 495;
pub const S_SARG_RAISE1: i32 = 496;
pub const S_SARG_RAISE2: i32 = 497;
pub const S_SARG_RAISE3: i32 = 498;
pub const S_SARG_RAISE4: i32 = 499;
pub const S_SARG_RAISE5: i32 = 500;
pub const S_SARG_RAISE6: i32 = 501;
pub const S_HEAD_STND: i32 = 502;
pub const S_HEAD_RUN1: i32 = 503;
pub const S_HEAD_ATK1: i32 = 504;
pub const S_HEAD_ATK2: i32 = 505;
pub const S_HEAD_ATK3: i32 = 506;
pub const S_HEAD_PAIN: i32 = 507;
pub const S_HEAD_PAIN2: i32 = 508;
pub const S_HEAD_PAIN3: i32 = 509;
pub const S_HEAD_DIE1: i32 = 510;
pub const S_HEAD_DIE2: i32 = 511;
pub const S_HEAD_DIE3: i32 = 512;
pub const S_HEAD_DIE4: i32 = 513;
pub const S_HEAD_DIE5: i32 = 514;
pub const S_HEAD_DIE6: i32 = 515;
pub const S_HEAD_RAISE1: i32 = 516;
pub const S_HEAD_RAISE2: i32 = 517;
pub const S_HEAD_RAISE3: i32 = 518;
pub const S_HEAD_RAISE4: i32 = 519;
pub const S_HEAD_RAISE5: i32 = 520;
pub const S_HEAD_RAISE6: i32 = 521;
pub const S_BRBALL1: i32 = 522;
pub const S_BRBALL2: i32 = 523;
pub const S_BRBALLX1: i32 = 524;
pub const S_BRBALLX2: i32 = 525;
pub const S_BRBALLX3: i32 = 526;
pub const S_BOSS_STND: i32 = 527;
pub const S_BOSS_STND2: i32 = 528;
pub const S_BOSS_RUN1: i32 = 529;
pub const S_BOSS_RUN2: i32 = 530;
pub const S_BOSS_RUN3: i32 = 531;
pub const S_BOSS_RUN4: i32 = 532;
pub const S_BOSS_RUN5: i32 = 533;
pub const S_BOSS_RUN6: i32 = 534;
pub const S_BOSS_RUN7: i32 = 535;
pub const S_BOSS_RUN8: i32 = 536;
pub const S_BOSS_ATK1: i32 = 537;
pub const S_BOSS_ATK2: i32 = 538;
pub const S_BOSS_ATK3: i32 = 539;
pub const S_BOSS_PAIN: i32 = 540;
pub const S_BOSS_PAIN2: i32 = 541;
pub const S_BOSS_DIE1: i32 = 542;
pub const S_BOSS_DIE2: i32 = 543;
pub const S_BOSS_DIE3: i32 = 544;
pub const S_BOSS_DIE4: i32 = 545;
pub const S_BOSS_DIE5: i32 = 546;
pub const S_BOSS_DIE6: i32 = 547;
pub const S_BOSS_DIE7: i32 = 548;
pub const S_BOSS_RAISE1: i32 = 549;
pub const S_BOSS_RAISE2: i32 = 550;
pub const S_BOSS_RAISE3: i32 = 551;
pub const S_BOSS_RAISE4: i32 = 552;
pub const S_BOSS_RAISE5: i32 = 553;
pub const S_BOSS_RAISE6: i32 = 554;
pub const S_BOSS_RAISE7: i32 = 555;
pub const S_BOS2_STND: i32 = 556;
pub const S_BOS2_STND2: i32 = 557;
pub const S_BOS2_RUN1: i32 = 558;
pub const S_BOS2_RUN2: i32 = 559;
pub const S_BOS2_RUN3: i32 = 560;
pub const S_BOS2_RUN4: i32 = 561;
pub const S_BOS2_RUN5: i32 = 562;
pub const S_BOS2_RUN6: i32 = 563;
pub const S_BOS2_RUN7: i32 = 564;
pub const S_BOS2_RUN8: i32 = 565;
pub const S_BOS2_ATK1: i32 = 566;
pub const S_BOS2_ATK2: i32 = 567;
pub const S_BOS2_ATK3: i32 = 568;
pub const S_BOS2_PAIN: i32 = 569;
pub const S_BOS2_PAIN2: i32 = 570;
pub const S_BOS2_DIE1: i32 = 571;
pub const S_BOS2_DIE2: i32 = 572;
pub const S_BOS2_DIE3: i32 = 573;
pub const S_BOS2_DIE4: i32 = 574;
pub const S_BOS2_DIE5: i32 = 575;
pub const S_BOS2_DIE6: i32 = 576;
pub const S_BOS2_DIE7: i32 = 577;
pub const S_BOS2_RAISE1: i32 = 578;
pub const S_BOS2_RAISE2: i32 = 579;
pub const S_BOS2_RAISE3: i32 = 580;
pub const S_BOS2_RAISE4: i32 = 581;
pub const S_BOS2_RAISE5: i32 = 582;
pub const S_BOS2_RAISE6: i32 = 583;
pub const S_BOS2_RAISE7: i32 = 584;
pub const S_SKULL_STND: i32 = 585;
pub const S_SKULL_STND2: i32 = 586;
pub const S_SKULL_RUN1: i32 = 587;
pub const S_SKULL_RUN2: i32 = 588;
pub const S_SKULL_ATK1: i32 = 589;
pub const S_SKULL_ATK2: i32 = 590;
pub const S_SKULL_ATK3: i32 = 591;
pub const S_SKULL_ATK4: i32 = 592;
pub const S_SKULL_PAIN: i32 = 593;
pub const S_SKULL_PAIN2: i32 = 594;
pub const S_SKULL_DIE1: i32 = 595;
pub const S_SKULL_DIE2: i32 = 596;
pub const S_SKULL_DIE3: i32 = 597;
pub const S_SKULL_DIE4: i32 = 598;
pub const S_SKULL_DIE5: i32 = 599;
pub const S_SKULL_DIE6: i32 = 600;
pub const S_SPID_STND: i32 = 601;
pub const S_SPID_STND2: i32 = 602;
pub const S_SPID_RUN1: i32 = 603;
pub const S_SPID_RUN2: i32 = 604;
pub const S_SPID_RUN3: i32 = 605;
pub const S_SPID_RUN4: i32 = 606;
pub const S_SPID_RUN5: i32 = 607;
pub const S_SPID_RUN6: i32 = 608;
pub const S_SPID_RUN7: i32 = 609;
pub const S_SPID_RUN8: i32 = 610;
pub const S_SPID_RUN9: i32 = 611;
pub const S_SPID_RUN10: i32 = 612;
pub const S_SPID_RUN11: i32 = 613;
pub const S_SPID_RUN12: i32 = 614;
pub const S_SPID_ATK1: i32 = 615;
pub const S_SPID_ATK2: i32 = 616;
pub const S_SPID_ATK3: i32 = 617;
pub const S_SPID_ATK4: i32 = 618;
pub const S_SPID_PAIN: i32 = 619;
pub const S_SPID_PAIN2: i32 = 620;
pub const S_SPID_DIE1: i32 = 621;
pub const S_SPID_DIE2: i32 = 622;
pub const S_SPID_DIE3: i32 = 623;
pub const S_SPID_DIE4: i32 = 624;
pub const S_SPID_DIE5: i32 = 625;
pub const S_SPID_DIE6: i32 = 626;
pub const S_SPID_DIE7: i32 = 627;
pub const S_SPID_DIE8: i32 = 628;
pub const S_SPID_DIE9: i32 = 629;
pub const S_SPID_DIE10: i32 = 630;
pub const S_SPID_DIE11: i32 = 631;
pub const S_BSPI_STND: i32 = 632;
pub const S_BSPI_STND2: i32 = 633;
pub const S_BSPI_SIGHT: i32 = 634;
pub const S_BSPI_RUN1: i32 = 635;
pub const S_BSPI_RUN2: i32 = 636;
pub const S_BSPI_RUN3: i32 = 637;
pub const S_BSPI_RUN4: i32 = 638;
pub const S_BSPI_RUN5: i32 = 639;
pub const S_BSPI_RUN6: i32 = 640;
pub const S_BSPI_RUN7: i32 = 641;
pub const S_BSPI_RUN8: i32 = 642;
pub const S_BSPI_RUN9: i32 = 643;
pub const S_BSPI_RUN10: i32 = 644;
pub const S_BSPI_RUN11: i32 = 645;
pub const S_BSPI_RUN12: i32 = 646;
pub const S_BSPI_ATK1: i32 = 647;
pub const S_BSPI_ATK2: i32 = 648;
pub const S_BSPI_ATK3: i32 = 649;
pub const S_BSPI_ATK4: i32 = 650;
pub const S_BSPI_PAIN: i32 = 651;
pub const S_BSPI_PAIN2: i32 = 652;
pub const S_BSPI_DIE1: i32 = 653;
pub const S_BSPI_DIE2: i32 = 654;
pub const S_BSPI_DIE3: i32 = 655;
pub const S_BSPI_DIE4: i32 = 656;
pub const S_BSPI_DIE5: i32 = 657;
pub const S_BSPI_DIE6: i32 = 658;
pub const S_BSPI_DIE7: i32 = 659;
pub const S_BSPI_RAISE1: i32 = 660;
pub const S_BSPI_RAISE2: i32 = 661;
pub const S_BSPI_RAISE3: i32 = 662;
pub const S_BSPI_RAISE4: i32 = 663;
pub const S_BSPI_RAISE5: i32 = 664;
pub const S_BSPI_RAISE6: i32 = 665;
pub const S_BSPI_RAISE7: i32 = 666;
pub const S_ARACH_PLAZ: i32 = 667;
pub const S_ARACH_PLAZ2: i32 = 668;
pub const S_ARACH_PLEX: i32 = 669;
pub const S_ARACH_PLEX2: i32 = 670;
pub const S_ARACH_PLEX3: i32 = 671;
pub const S_ARACH_PLEX4: i32 = 672;
pub const S_ARACH_PLEX5: i32 = 673;
pub const S_CYBER_STND: i32 = 674;
pub const S_CYBER_STND2: i32 = 675;
pub const S_CYBER_RUN1: i32 = 676;
pub const S_CYBER_RUN2: i32 = 677;
pub const S_CYBER_RUN3: i32 = 678;
pub const S_CYBER_RUN4: i32 = 679;
pub const S_CYBER_RUN5: i32 = 680;
pub const S_CYBER_RUN6: i32 = 681;
pub const S_CYBER_RUN7: i32 = 682;
pub const S_CYBER_RUN8: i32 = 683;
pub const S_CYBER_ATK1: i32 = 684;
pub const S_CYBER_ATK2: i32 = 685;
pub const S_CYBER_ATK3: i32 = 686;
pub const S_CYBER_ATK4: i32 = 687;
pub const S_CYBER_ATK5: i32 = 688;
pub const S_CYBER_ATK6: i32 = 689;
pub const S_CYBER_PAIN: i32 = 690;
pub const S_CYBER_DIE1: i32 = 691;
pub const S_CYBER_DIE2: i32 = 692;
pub const S_CYBER_DIE3: i32 = 693;
pub const S_CYBER_DIE4: i32 = 694;
pub const S_CYBER_DIE5: i32 = 695;
pub const S_CYBER_DIE6: i32 = 696;
pub const S_CYBER_DIE7: i32 = 697;
pub const S_CYBER_DIE8: i32 = 698;
pub const S_CYBER_DIE9: i32 = 699;
pub const S_CYBER_DIE10: i32 = 700;
pub const S_PAIN_STND: i32 = 701;
pub const S_PAIN_RUN1: i32 = 702;
pub const S_PAIN_RUN2: i32 = 703;
pub const S_PAIN_RUN3: i32 = 704;
pub const S_PAIN_RUN4: i32 = 705;
pub const S_PAIN_RUN5: i32 = 706;
pub const S_PAIN_RUN6: i32 = 707;
pub const S_PAIN_ATK1: i32 = 708;
pub const S_PAIN_ATK2: i32 = 709;
pub const S_PAIN_ATK3: i32 = 710;
pub const S_PAIN_ATK4: i32 = 711;
pub const S_PAIN_PAIN: i32 = 712;
pub const S_PAIN_PAIN2: i32 = 713;
pub const S_PAIN_DIE1: i32 = 714;
pub const S_PAIN_DIE2: i32 = 715;
pub const S_PAIN_DIE3: i32 = 716;
pub const S_PAIN_DIE4: i32 = 717;
pub const S_PAIN_DIE5: i32 = 718;
pub const S_PAIN_DIE6: i32 = 719;
pub const S_PAIN_RAISE1: i32 = 720;
pub const S_PAIN_RAISE2: i32 = 721;
pub const S_PAIN_RAISE3: i32 = 722;
pub const S_PAIN_RAISE4: i32 = 723;
pub const S_PAIN_RAISE5: i32 = 724;
pub const S_PAIN_RAISE6: i32 = 725;
pub const S_SSWV_STND: i32 = 726;
pub const S_SSWV_STND2: i32 = 727;
pub const S_SSWV_RUN1: i32 = 728;
pub const S_SSWV_RUN2: i32 = 729;
pub const S_SSWV_RUN3: i32 = 730;
pub const S_SSWV_RUN4: i32 = 731;
pub const S_SSWV_RUN5: i32 = 732;
pub const S_SSWV_RUN6: i32 = 733;
pub const S_SSWV_RUN7: i32 = 734;
pub const S_SSWV_RUN8: i32 = 735;
pub const S_SSWV_ATK1: i32 = 736;
pub const S_SSWV_ATK2: i32 = 737;
pub const S_SSWV_ATK3: i32 = 738;
pub const S_SSWV_ATK4: i32 = 739;
pub const S_SSWV_ATK5: i32 = 740;
pub const S_SSWV_ATK6: i32 = 741;
pub const S_SSWV_PAIN: i32 = 742;
pub const S_SSWV_PAIN2: i32 = 743;
pub const S_SSWV_DIE1: i32 = 744;
pub const S_SSWV_DIE2: i32 = 745;
pub const S_SSWV_DIE3: i32 = 746;
pub const S_SSWV_DIE4: i32 = 747;
pub const S_SSWV_DIE5: i32 = 748;
pub const S_SSWV_XDIE1: i32 = 749;
pub const S_SSWV_XDIE2: i32 = 750;
pub const S_SSWV_XDIE3: i32 = 751;
pub const S_SSWV_XDIE4: i32 = 752;
pub const S_SSWV_XDIE5: i32 = 753;
pub const S_SSWV_XDIE6: i32 = 754;
pub const S_SSWV_XDIE7: i32 = 755;
pub const S_SSWV_XDIE8: i32 = 756;
pub const S_SSWV_XDIE9: i32 = 757;
pub const S_SSWV_RAISE1: i32 = 758;
pub const S_SSWV_RAISE2: i32 = 759;
pub const S_SSWV_RAISE3: i32 = 760;
pub const S_SSWV_RAISE4: i32 = 761;
pub const S_SSWV_RAISE5: i32 = 762;
pub const S_KEENSTND: i32 = 763;
pub const S_COMMKEEN: i32 = 764;
pub const S_COMMKEEN2: i32 = 765;
pub const S_COMMKEEN3: i32 = 766;
pub const S_COMMKEEN4: i32 = 767;
pub const S_COMMKEEN5: i32 = 768;
pub const S_COMMKEEN6: i32 = 769;
pub const S_COMMKEEN7: i32 = 770;
pub const S_COMMKEEN8: i32 = 771;
pub const S_COMMKEEN9: i32 = 772;
pub const S_COMMKEEN10: i32 = 773;
pub const S_COMMKEEN11: i32 = 774;
pub const S_COMMKEEN12: i32 = 775;
pub const S_KEENPAIN: i32 = 776;
pub const S_KEENPAIN2: i32 = 777;
pub const S_BRAIN: i32 = 778;
pub const S_BRAIN_PAIN: i32 = 779;
pub const S_BRAIN_DIE1: i32 = 780;
pub const S_BRAIN_DIE2: i32 = 781;
pub const S_BRAIN_DIE3: i32 = 782;
pub const S_BRAIN_DIE4: i32 = 783;
pub const S_BRAINEYE: i32 = 784;
pub const S_BRAINEYESEE: i32 = 785;
pub const S_BRAINEYE1: i32 = 786;
pub const S_SPAWN1: i32 = 787;
pub const S_SPAWN2: i32 = 788;
pub const S_SPAWN3: i32 = 789;
pub const S_SPAWN4: i32 = 790;
pub const S_SPAWNFIRE1: i32 = 791;
pub const S_SPAWNFIRE2: i32 = 792;
pub const S_SPAWNFIRE3: i32 = 793;
pub const S_SPAWNFIRE4: i32 = 794;
pub const S_SPAWNFIRE5: i32 = 795;
pub const S_SPAWNFIRE6: i32 = 796;
pub const S_SPAWNFIRE7: i32 = 797;
pub const S_SPAWNFIRE8: i32 = 798;
pub const S_BRAINEXPLODE1: i32 = 799;
pub const S_BRAINEXPLODE2: i32 = 800;
pub const S_BRAINEXPLODE3: i32 = 801;
pub const S_ARM1: i32 = 802;
pub const S_ARM1A: i32 = 803;
pub const S_ARM2: i32 = 804;
pub const S_ARM2A: i32 = 805;
pub const S_BAR1: i32 = 806;
pub const S_BAR2: i32 = 807;
pub const S_BEXP: i32 = 808;
pub const S_BEXP2: i32 = 809;
pub const S_BEXP3: i32 = 810;
pub const S_BEXP4: i32 = 811;
pub const S_BEXP5: i32 = 812;
pub const S_BBAR1: i32 = 813;
pub const S_BBAR2: i32 = 814;
pub const S_BBAR3: i32 = 815;
pub const S_BON1: i32 = 816;
pub const S_BON1A: i32 = 817;
pub const S_BON1B: i32 = 818;
pub const S_BON1C: i32 = 819;
pub const S_BON1D: i32 = 820;
pub const S_BON1E: i32 = 821;
pub const S_BON2: i32 = 822;
pub const S_BON2A: i32 = 823;
pub const S_BON2B: i32 = 824;
pub const S_BON2C: i32 = 825;
pub const S_BON2D: i32 = 826;
pub const S_BON2E: i32 = 827;
pub const S_BKEY: i32 = 828;
pub const S_BKEY2: i32 = 829;
pub const S_RKEY: i32 = 830;
pub const S_RKEY2: i32 = 831;
pub const S_YKEY: i32 = 832;
pub const S_YKEY2: i32 = 833;
pub const S_BSKULL: i32 = 834;
pub const S_BSKULL2: i32 = 835;
pub const S_RSKULL: i32 = 836;
pub const S_RSKULL2: i32 = 837;
pub const S_YSKULL: i32 = 838;
pub const S_YSKULL2: i32 = 839;
pub const S_STIM: i32 = 840;
pub const S_MEDI: i32 = 841;
pub const S_SOUL: i32 = 842;
pub const S_SOUL2: i32 = 843;
pub const S_SOUL3: i32 = 844;
pub const S_SOUL4: i32 = 845;
pub const S_SOUL5: i32 = 846;
pub const S_SOUL6: i32 = 847;
pub const S_PINV: i32 = 848;
pub const S_PINV2: i32 = 849;
pub const S_PINV3: i32 = 850;
pub const S_PINV4: i32 = 851;
pub const S_PSTR: i32 = 852;
pub const S_PINS: i32 = 853;
pub const S_PINS2: i32 = 854;
pub const S_PINS3: i32 = 855;
pub const S_PINS4: i32 = 856;
pub const S_MEGA: i32 = 857;
pub const S_MEGA2: i32 = 858;
pub const S_MEGA3: i32 = 859;
pub const S_MEGA4: i32 = 860;
pub const S_SUIT: i32 = 861;
pub const S_PMAP: i32 = 862;
pub const S_PMAP2: i32 = 863;
pub const S_PMAP3: i32 = 864;
pub const S_PMAP4: i32 = 865;
pub const S_PMAP5: i32 = 866;
pub const S_PMAP6: i32 = 867;
pub const S_PVIS: i32 = 868;
pub const S_PVIS2: i32 = 869;
pub const S_CLIP: i32 = 870;
pub const S_AMMO: i32 = 871;
pub const S_ROCK: i32 = 872;
pub const S_BROK: i32 = 873;
pub const S_CELL: i32 = 874;
pub const S_CELP: i32 = 875;
pub const S_SHEL: i32 = 876;
pub const S_SBOX: i32 = 877;
pub const S_BPAK: i32 = 878;
pub const S_BFUG: i32 = 879;
pub const S_MGUN: i32 = 880;
pub const S_CSAW: i32 = 881;
pub const S_LAUN: i32 = 882;
pub const S_PLAS: i32 = 883;
pub const S_SHOT: i32 = 884;
pub const S_SHOT2: i32 = 885;
pub const S_COLU: i32 = 886;
pub const S_STALAG: i32 = 887;
pub const S_BLOODYTWITCH: i32 = 888;
pub const S_BLOODYTWITCH2: i32 = 889;
pub const S_BLOODYTWITCH3: i32 = 890;
pub const S_BLOODYTWITCH4: i32 = 891;
pub const S_DEADTORSO: i32 = 892;
pub const S_DEADBOTTOM: i32 = 893;
pub const S_HEADSONSTICK: i32 = 894;
pub const S_GIBS: i32 = 895;
pub const S_HEADONASTICK: i32 = 896;
pub const S_HEADCANDLES: i32 = 897;
pub const S_HEADCANDLES2: i32 = 898;
pub const S_DEADSTICK: i32 = 899;
pub const S_LIVESTICK: i32 = 900;
pub const S_LIVESTICK2: i32 = 901;
pub const S_MEAT2: i32 = 902;
pub const S_MEAT3: i32 = 903;
pub const S_MEAT4: i32 = 904;
pub const S_MEAT5: i32 = 905;
pub const S_STALAGTITE: i32 = 906;
pub const S_TALLGRNCOL: i32 = 907;
pub const S_SHRTGRNCOL: i32 = 908;
pub const S_TALLREDCOL: i32 = 909;
pub const S_SHRTREDCOL: i32 = 910;
pub const S_CANDLESTIK: i32 = 911;
pub const S_CANDELABRA: i32 = 912;
pub const S_SKULLCOL: i32 = 913;
pub const S_TORCHTREE: i32 = 914;
pub const S_BIGTREE: i32 = 915;
pub const S_TECHPILLAR: i32 = 916;
pub const S_EVILEYE: i32 = 917;
pub const S_EVILEYE2: i32 = 918;
pub const S_EVILEYE3: i32 = 919;
pub const S_EVILEYE4: i32 = 920;
pub const S_FLOATSKULL: i32 = 921;
pub const S_FLOATSKULL2: i32 = 922;
pub const S_FLOATSKULL3: i32 = 923;
pub const S_HEARTCOL: i32 = 924;
pub const S_HEARTCOL2: i32 = 925;
pub const S_BLUETORCH: i32 = 926;
pub const S_BLUETORCH2: i32 = 927;
pub const S_BLUETORCH3: i32 = 928;
pub const S_BLUETORCH4: i32 = 929;
pub const S_GREENTORCH: i32 = 930;
pub const S_GREENTORCH2: i32 = 931;
pub const S_GREENTORCH3: i32 = 932;
pub const S_GREENTORCH4: i32 = 933;
pub const S_REDTORCH: i32 = 934;
pub const S_REDTORCH2: i32 = 935;
pub const S_REDTORCH3: i32 = 936;
pub const S_REDTORCH4: i32 = 937;
pub const S_BTORCHSHRT: i32 = 938;
pub const S_BTORCHSHRT2: i32 = 939;
pub const S_BTORCHSHRT3: i32 = 940;
pub const S_BTORCHSHRT4: i32 = 941;
pub const S_GTORCHSHRT: i32 = 942;
pub const S_GTORCHSHRT2: i32 = 943;
pub const S_GTORCHSHRT3: i32 = 944;
pub const S_GTORCHSHRT4: i32 = 945;
pub const S_RTORCHSHRT: i32 = 946;
pub const S_RTORCHSHRT2: i32 = 947;
pub const S_RTORCHSHRT3: i32 = 948;
pub const S_RTORCHSHRT4: i32 = 949;
pub const S_HANGNOGUTS: i32 = 950;
pub const S_HANGBNOBRAIN: i32 = 951;
pub const S_HANGTLOOKDN: i32 = 952;
pub const S_HANGTSKULL: i32 = 953;
pub const S_HANGTLOOKUP: i32 = 954;
pub const S_HANGTNOBRAIN: i32 = 955;
pub const S_COLONGIBS: i32 = 956;
pub const S_SMALLPOOL: i32 = 957;
pub const S_BRAINSTEM: i32 = 958;
pub const S_TECHLAMP: i32 = 959;
pub const S_TECHLAMP2: i32 = 960;
pub const S_TECHLAMP3: i32 = 961;
pub const S_TECHLAMP4: i32 = 962;
pub const S_TECH2LAMP: i32 = 963;
pub const S_TECH2LAMP2: i32 = 964;
pub const S_TECH2LAMP3: i32 = 965;
pub const S_TECH2LAMP4: i32 = 966;
pub const NUMSTATES: usize = 967;

// mobjtype_t.
pub const MT_PLAYER: i32 = 0;
pub const MT_POSSESSED: i32 = 1;
pub const MT_SHOTGUY: i32 = 2;
pub const MT_VILE: i32 = 3;
pub const MT_FIRE: i32 = 4;
pub const MT_UNDEAD: i32 = 5;
pub const MT_TRACER: i32 = 6;
pub const MT_SMOKE: i32 = 7;
pub const MT_FATSO: i32 = 8;
pub const MT_FATSHOT: i32 = 9;
pub const MT_CHAINGUY: i32 = 10;
pub const MT_TROOP: i32 = 11;
pub const MT_SERGEANT: i32 = 12;
pub const MT_SHADOWS: i32 = 13;
pub const MT_HEAD: i32 = 14;
pub const MT_BRUISER: i32 = 15;
pub const MT_BRUISERSHOT: i32 = 16;
pub const MT_KNIGHT: i32 = 17;
pub const MT_SKULL: i32 = 18;
pub const MT_SPIDER: i32 = 19;
pub const MT_BABY: i32 = 20;
pub const MT_CYBORG: i32 = 21;
pub const MT_PAIN: i32 = 22;
pub const MT_WOLFSS: i32 = 23;
pub const MT_KEEN: i32 = 24;
pub const MT_BOSSBRAIN: i32 = 25;
pub const MT_BOSSSPIT: i32 = 26;
pub const MT_BOSSTARGET: i32 = 27;
pub const MT_SPAWNSHOT: i32 = 28;
pub const MT_SPAWNFIRE: i32 = 29;
pub const MT_BARREL: i32 = 30;
pub const MT_TROOPSHOT: i32 = 31;
pub const MT_HEADSHOT: i32 = 32;
pub const MT_ROCKET: i32 = 33;
pub const MT_PLASMA: i32 = 34;
pub const MT_BFG: i32 = 35;
pub const MT_ARACHPLAZ: i32 = 36;
pub const MT_PUFF: i32 = 37;
pub const MT_BLOOD: i32 = 38;
pub const MT_TFOG: i32 = 39;
pub const MT_IFOG: i32 = 40;
pub const MT_TELEPORTMAN: i32 = 41;
pub const MT_EXTRABFG: i32 = 42;
pub const MT_MISC0: i32 = 43;
pub const MT_MISC1: i32 = 44;
pub const MT_MISC2: i32 = 45;
pub const MT_MISC3: i32 = 46;
pub const MT_MISC4: i32 = 47;
pub const MT_MISC5: i32 = 48;
pub const MT_MISC6: i32 = 49;
pub const MT_MISC7: i32 = 50;
pub const MT_MISC8: i32 = 51;
pub const MT_MISC9: i32 = 52;
pub const MT_MISC10: i32 = 53;
pub const MT_MISC11: i32 = 54;
pub const MT_MISC12: i32 = 55;
pub const MT_INV: i32 = 56;
pub const MT_MISC13: i32 = 57;
pub const MT_INS: i32 = 58;
pub const MT_MISC14: i32 = 59;
pub const MT_MISC15: i32 = 60;
pub const MT_MISC16: i32 = 61;
pub const MT_MEGA: i32 = 62;
pub const MT_CLIP: i32 = 63;
pub const MT_MISC17: i32 = 64;
pub const MT_MISC18: i32 = 65;
pub const MT_MISC19: i32 = 66;
pub const MT_MISC20: i32 = 67;
pub const MT_MISC21: i32 = 68;
pub const MT_MISC22: i32 = 69;
pub const MT_MISC23: i32 = 70;
pub const MT_MISC24: i32 = 71;
pub const MT_MISC25: i32 = 72;
pub const MT_CHAINGUN: i32 = 73;
pub const MT_MISC26: i32 = 74;
pub const MT_MISC27: i32 = 75;
pub const MT_MISC28: i32 = 76;
pub const MT_SHOTGUN: i32 = 77;
pub const MT_SUPERSHOTGUN: i32 = 78;
pub const MT_MISC29: i32 = 79;
pub const MT_MISC30: i32 = 80;
pub const MT_MISC31: i32 = 81;
pub const MT_MISC32: i32 = 82;
pub const MT_MISC33: i32 = 83;
pub const MT_MISC34: i32 = 84;
pub const MT_MISC35: i32 = 85;
pub const MT_MISC36: i32 = 86;
pub const MT_MISC37: i32 = 87;
pub const MT_MISC38: i32 = 88;
pub const MT_MISC39: i32 = 89;
pub const MT_MISC40: i32 = 90;
pub const MT_MISC41: i32 = 91;
pub const MT_MISC42: i32 = 92;
pub const MT_MISC43: i32 = 93;
pub const MT_MISC44: i32 = 94;
pub const MT_MISC45: i32 = 95;
pub const MT_MISC46: i32 = 96;
pub const MT_MISC47: i32 = 97;
pub const MT_MISC48: i32 = 98;
pub const MT_MISC49: i32 = 99;
pub const MT_MISC50: i32 = 100;
pub const MT_MISC51: i32 = 101;
pub const MT_MISC52: i32 = 102;
pub const MT_MISC53: i32 = 103;
pub const MT_MISC54: i32 = 104;
pub const MT_MISC55: i32 = 105;
pub const MT_MISC56: i32 = 106;
pub const MT_MISC57: i32 = 107;
pub const MT_MISC58: i32 = 108;
pub const MT_MISC59: i32 = 109;
pub const MT_MISC60: i32 = 110;
pub const MT_MISC61: i32 = 111;
pub const MT_MISC62: i32 = 112;
pub const MT_MISC63: i32 = 113;
pub const MT_MISC64: i32 = 114;
pub const MT_MISC65: i32 = 115;
pub const MT_MISC66: i32 = 116;
pub const MT_MISC67: i32 = 117;
pub const MT_MISC68: i32 = 118;
pub const MT_MISC69: i32 = 119;
pub const MT_MISC70: i32 = 120;
pub const MT_MISC71: i32 = 121;
pub const MT_MISC72: i32 = 122;
pub const MT_MISC73: i32 = 123;
pub const MT_MISC74: i32 = 124;
pub const MT_MISC75: i32 = 125;
pub const MT_MISC76: i32 = 126;
pub const MT_MISC77: i32 = 127;
pub const MT_MISC78: i32 = 128;
pub const MT_MISC79: i32 = 129;
pub const MT_MISC80: i32 = 130;
pub const MT_MISC81: i32 = 131;
pub const MT_MISC82: i32 = 132;
pub const MT_MISC83: i32 = 133;
pub const MT_MISC84: i32 = 134;
pub const MT_MISC85: i32 = 135;
pub const MT_MISC86: i32 = 136;
pub const NUMMOBJTYPES: usize = 137;

#[allow(clippy::too_many_arguments)]
const fn st(
    sprite: i32,
    frame: i32,
    tics: i32,
    action: Action,
    nextstate: i32,
    misc1: i32,
    misc2: i32,
) -> State {
    State {
        sprite,
        frame,
        tics,
        action,
        nextstate,
        misc1,
        misc2,
    }
}

/// `states[NUMSTATES]`.
#[rustfmt::skip]
pub static STATES: [State; NUMSTATES] = [
    st(SPR_TROO, 0, -1, Action::None, S_NULL, 0, 0), // S_NULL
    st(SPR_SHTG, 4, 0, Action::Light0, S_NULL, 0, 0), // S_LIGHTDONE
    st(SPR_PUNG, 0, 1, Action::WeaponReady, S_PUNCH, 0, 0), // S_PUNCH
    st(SPR_PUNG, 0, 1, Action::Lower, S_PUNCHDOWN, 0, 0), // S_PUNCHDOWN
    st(SPR_PUNG, 0, 1, Action::Raise, S_PUNCHUP, 0, 0), // S_PUNCHUP
    st(SPR_PUNG, 1, 4, Action::None, S_PUNCH2, 0, 0), // S_PUNCH1
    st(SPR_PUNG, 2, 4, Action::Punch, S_PUNCH3, 0, 0), // S_PUNCH2
    st(SPR_PUNG, 3, 5, Action::None, S_PUNCH4, 0, 0), // S_PUNCH3
    st(SPR_PUNG, 2, 4, Action::None, S_PUNCH5, 0, 0), // S_PUNCH4
    st(SPR_PUNG, 1, 5, Action::ReFire, S_PUNCH, 0, 0), // S_PUNCH5
    st(SPR_PISG, 0, 1, Action::WeaponReady, S_PISTOL, 0, 0), // S_PISTOL
    st(SPR_PISG, 0, 1, Action::Lower, S_PISTOLDOWN, 0, 0), // S_PISTOLDOWN
    st(SPR_PISG, 0, 1, Action::Raise, S_PISTOLUP, 0, 0), // S_PISTOLUP
    st(SPR_PISG, 0, 4, Action::None, S_PISTOL2, 0, 0), // S_PISTOL1
    st(SPR_PISG, 1, 6, Action::FirePistol, S_PISTOL3, 0, 0), // S_PISTOL2
    st(SPR_PISG, 2, 4, Action::None, S_PISTOL4, 0, 0), // S_PISTOL3
    st(SPR_PISG, 1, 5, Action::ReFire, S_PISTOL, 0, 0), // S_PISTOL4
    st(SPR_PISF, 32768, 7, Action::Light1, S_LIGHTDONE, 0, 0), // S_PISTOLFLASH
    st(SPR_SHTG, 0, 1, Action::WeaponReady, S_SGUN, 0, 0), // S_SGUN
    st(SPR_SHTG, 0, 1, Action::Lower, S_SGUNDOWN, 0, 0), // S_SGUNDOWN
    st(SPR_SHTG, 0, 1, Action::Raise, S_SGUNUP, 0, 0), // S_SGUNUP
    st(SPR_SHTG, 0, 3, Action::None, S_SGUN2, 0, 0), // S_SGUN1
    st(SPR_SHTG, 0, 7, Action::FireShotgun, S_SGUN3, 0, 0), // S_SGUN2
    st(SPR_SHTG, 1, 5, Action::None, S_SGUN4, 0, 0), // S_SGUN3
    st(SPR_SHTG, 2, 5, Action::None, S_SGUN5, 0, 0), // S_SGUN4
    st(SPR_SHTG, 3, 4, Action::None, S_SGUN6, 0, 0), // S_SGUN5
    st(SPR_SHTG, 2, 5, Action::None, S_SGUN7, 0, 0), // S_SGUN6
    st(SPR_SHTG, 1, 5, Action::None, S_SGUN8, 0, 0), // S_SGUN7
    st(SPR_SHTG, 0, 3, Action::None, S_SGUN9, 0, 0), // S_SGUN8
    st(SPR_SHTG, 0, 7, Action::ReFire, S_SGUN, 0, 0), // S_SGUN9
    st(SPR_SHTF, 32768, 4, Action::Light1, S_SGUNFLASH2, 0, 0), // S_SGUNFLASH1
    st(SPR_SHTF, 32769, 3, Action::Light2, S_LIGHTDONE, 0, 0), // S_SGUNFLASH2
    st(SPR_SHT2, 0, 1, Action::WeaponReady, S_DSGUN, 0, 0), // S_DSGUN
    st(SPR_SHT2, 0, 1, Action::Lower, S_DSGUNDOWN, 0, 0), // S_DSGUNDOWN
    st(SPR_SHT2, 0, 1, Action::Raise, S_DSGUNUP, 0, 0), // S_DSGUNUP
    st(SPR_SHT2, 0, 3, Action::None, S_DSGUN2, 0, 0), // S_DSGUN1
    st(SPR_SHT2, 0, 7, Action::FireShotgun2, S_DSGUN3, 0, 0), // S_DSGUN2
    st(SPR_SHT2, 1, 7, Action::None, S_DSGUN4, 0, 0), // S_DSGUN3
    st(SPR_SHT2, 2, 7, Action::CheckReload, S_DSGUN5, 0, 0), // S_DSGUN4
    st(SPR_SHT2, 3, 7, Action::OpenShotgun2, S_DSGUN6, 0, 0), // S_DSGUN5
    st(SPR_SHT2, 4, 7, Action::None, S_DSGUN7, 0, 0), // S_DSGUN6
    st(SPR_SHT2, 5, 7, Action::LoadShotgun2, S_DSGUN8, 0, 0), // S_DSGUN7
    st(SPR_SHT2, 6, 6, Action::None, S_DSGUN9, 0, 0), // S_DSGUN8
    st(SPR_SHT2, 7, 6, Action::CloseShotgun2, S_DSGUN10, 0, 0), // S_DSGUN9
    st(SPR_SHT2, 0, 5, Action::ReFire, S_DSGUN, 0, 0), // S_DSGUN10
    st(SPR_SHT2, 1, 7, Action::None, S_DSNR2, 0, 0), // S_DSNR1
    st(SPR_SHT2, 0, 3, Action::None, S_DSGUNDOWN, 0, 0), // S_DSNR2
    st(SPR_SHT2, 32776, 5, Action::Light1, S_DSGUNFLASH2, 0, 0), // S_DSGUNFLASH1
    st(SPR_SHT2, 32777, 4, Action::Light2, S_LIGHTDONE, 0, 0), // S_DSGUNFLASH2
    st(SPR_CHGG, 0, 1, Action::WeaponReady, S_CHAIN, 0, 0), // S_CHAIN
    st(SPR_CHGG, 0, 1, Action::Lower, S_CHAINDOWN, 0, 0), // S_CHAINDOWN
    st(SPR_CHGG, 0, 1, Action::Raise, S_CHAINUP, 0, 0), // S_CHAINUP
    st(SPR_CHGG, 0, 4, Action::FireCGun, S_CHAIN2, 0, 0), // S_CHAIN1
    st(SPR_CHGG, 1, 4, Action::FireCGun, S_CHAIN3, 0, 0), // S_CHAIN2
    st(SPR_CHGG, 1, 0, Action::ReFire, S_CHAIN, 0, 0), // S_CHAIN3
    st(SPR_CHGF, 32768, 5, Action::Light1, S_LIGHTDONE, 0, 0), // S_CHAINFLASH1
    st(SPR_CHGF, 32769, 5, Action::Light2, S_LIGHTDONE, 0, 0), // S_CHAINFLASH2
    st(SPR_MISG, 0, 1, Action::WeaponReady, S_MISSILE, 0, 0), // S_MISSILE
    st(SPR_MISG, 0, 1, Action::Lower, S_MISSILEDOWN, 0, 0), // S_MISSILEDOWN
    st(SPR_MISG, 0, 1, Action::Raise, S_MISSILEUP, 0, 0), // S_MISSILEUP
    st(SPR_MISG, 1, 8, Action::GunFlash, S_MISSILE2, 0, 0), // S_MISSILE1
    st(SPR_MISG, 1, 12, Action::FireMissile, S_MISSILE3, 0, 0), // S_MISSILE2
    st(SPR_MISG, 1, 0, Action::ReFire, S_MISSILE, 0, 0), // S_MISSILE3
    st(SPR_MISF, 32768, 3, Action::Light1, S_MISSILEFLASH2, 0, 0), // S_MISSILEFLASH1
    st(SPR_MISF, 32769, 4, Action::None, S_MISSILEFLASH3, 0, 0), // S_MISSILEFLASH2
    st(SPR_MISF, 32770, 4, Action::Light2, S_MISSILEFLASH4, 0, 0), // S_MISSILEFLASH3
    st(SPR_MISF, 32771, 4, Action::Light2, S_LIGHTDONE, 0, 0), // S_MISSILEFLASH4
    st(SPR_SAWG, 2, 4, Action::WeaponReady, S_SAWB, 0, 0), // S_SAW
    st(SPR_SAWG, 3, 4, Action::WeaponReady, S_SAW, 0, 0), // S_SAWB
    st(SPR_SAWG, 2, 1, Action::Lower, S_SAWDOWN, 0, 0), // S_SAWDOWN
    st(SPR_SAWG, 2, 1, Action::Raise, S_SAWUP, 0, 0), // S_SAWUP
    st(SPR_SAWG, 0, 4, Action::Saw, S_SAW2, 0, 0), // S_SAW1
    st(SPR_SAWG, 1, 4, Action::Saw, S_SAW3, 0, 0), // S_SAW2
    st(SPR_SAWG, 1, 0, Action::ReFire, S_SAW, 0, 0), // S_SAW3
    st(SPR_PLSG, 0, 1, Action::WeaponReady, S_PLASMA, 0, 0), // S_PLASMA
    st(SPR_PLSG, 0, 1, Action::Lower, S_PLASMADOWN, 0, 0), // S_PLASMADOWN
    st(SPR_PLSG, 0, 1, Action::Raise, S_PLASMAUP, 0, 0), // S_PLASMAUP
    st(SPR_PLSG, 0, 3, Action::FirePlasma, S_PLASMA2, 0, 0), // S_PLASMA1
    st(SPR_PLSG, 1, 20, Action::ReFire, S_PLASMA, 0, 0), // S_PLASMA2
    st(SPR_PLSF, 32768, 4, Action::Light1, S_LIGHTDONE, 0, 0), // S_PLASMAFLASH1
    st(SPR_PLSF, 32769, 4, Action::Light1, S_LIGHTDONE, 0, 0), // S_PLASMAFLASH2
    st(SPR_BFGG, 0, 1, Action::WeaponReady, S_BFG, 0, 0), // S_BFG
    st(SPR_BFGG, 0, 1, Action::Lower, S_BFGDOWN, 0, 0), // S_BFGDOWN
    st(SPR_BFGG, 0, 1, Action::Raise, S_BFGUP, 0, 0), // S_BFGUP
    st(SPR_BFGG, 0, 20, Action::BFGsound, S_BFG2, 0, 0), // S_BFG1
    st(SPR_BFGG, 1, 10, Action::GunFlash, S_BFG3, 0, 0), // S_BFG2
    st(SPR_BFGG, 1, 10, Action::FireBFG, S_BFG4, 0, 0), // S_BFG3
    st(SPR_BFGG, 1, 20, Action::ReFire, S_BFG, 0, 0), // S_BFG4
    st(SPR_BFGF, 32768, 11, Action::Light1, S_BFGFLASH2, 0, 0), // S_BFGFLASH1
    st(SPR_BFGF, 32769, 6, Action::Light2, S_LIGHTDONE, 0, 0), // S_BFGFLASH2
    st(SPR_BLUD, 2, 8, Action::None, S_BLOOD2, 0, 0), // S_BLOOD1
    st(SPR_BLUD, 1, 8, Action::None, S_BLOOD3, 0, 0), // S_BLOOD2
    st(SPR_BLUD, 0, 8, Action::None, S_NULL, 0, 0), // S_BLOOD3
    st(SPR_PUFF, 32768, 4, Action::None, S_PUFF2, 0, 0), // S_PUFF1
    st(SPR_PUFF, 1, 4, Action::None, S_PUFF3, 0, 0), // S_PUFF2
    st(SPR_PUFF, 2, 4, Action::None, S_PUFF4, 0, 0), // S_PUFF3
    st(SPR_PUFF, 3, 4, Action::None, S_NULL, 0, 0), // S_PUFF4
    st(SPR_BAL1, 32768, 4, Action::None, S_TBALL2, 0, 0), // S_TBALL1
    st(SPR_BAL1, 32769, 4, Action::None, S_TBALL1, 0, 0), // S_TBALL2
    st(SPR_BAL1, 32770, 6, Action::None, S_TBALLX2, 0, 0), // S_TBALLX1
    st(SPR_BAL1, 32771, 6, Action::None, S_TBALLX3, 0, 0), // S_TBALLX2
    st(SPR_BAL1, 32772, 6, Action::None, S_NULL, 0, 0), // S_TBALLX3
    st(SPR_BAL2, 32768, 4, Action::None, S_RBALL2, 0, 0), // S_RBALL1
    st(SPR_BAL2, 32769, 4, Action::None, S_RBALL1, 0, 0), // S_RBALL2
    st(SPR_BAL2, 32770, 6, Action::None, S_RBALLX2, 0, 0), // S_RBALLX1
    st(SPR_BAL2, 32771, 6, Action::None, S_RBALLX3, 0, 0), // S_RBALLX2
    st(SPR_BAL2, 32772, 6, Action::None, S_NULL, 0, 0), // S_RBALLX3
    st(SPR_PLSS, 32768, 6, Action::None, S_PLASBALL2, 0, 0), // S_PLASBALL
    st(SPR_PLSS, 32769, 6, Action::None, S_PLASBALL, 0, 0), // S_PLASBALL2
    st(SPR_PLSE, 32768, 4, Action::None, S_PLASEXP2, 0, 0), // S_PLASEXP
    st(SPR_PLSE, 32769, 4, Action::None, S_PLASEXP3, 0, 0), // S_PLASEXP2
    st(SPR_PLSE, 32770, 4, Action::None, S_PLASEXP4, 0, 0), // S_PLASEXP3
    st(SPR_PLSE, 32771, 4, Action::None, S_PLASEXP5, 0, 0), // S_PLASEXP4
    st(SPR_PLSE, 32772, 4, Action::None, S_NULL, 0, 0), // S_PLASEXP5
    st(SPR_MISL, 32768, 1, Action::None, S_ROCKET, 0, 0), // S_ROCKET
    st(SPR_BFS1, 32768, 4, Action::None, S_BFGSHOT2, 0, 0), // S_BFGSHOT
    st(SPR_BFS1, 32769, 4, Action::None, S_BFGSHOT, 0, 0), // S_BFGSHOT2
    st(SPR_BFE1, 32768, 8, Action::None, S_BFGLAND2, 0, 0), // S_BFGLAND
    st(SPR_BFE1, 32769, 8, Action::None, S_BFGLAND3, 0, 0), // S_BFGLAND2
    st(SPR_BFE1, 32770, 8, Action::BFGSpray, S_BFGLAND4, 0, 0), // S_BFGLAND3
    st(SPR_BFE1, 32771, 8, Action::None, S_BFGLAND5, 0, 0), // S_BFGLAND4
    st(SPR_BFE1, 32772, 8, Action::None, S_BFGLAND6, 0, 0), // S_BFGLAND5
    st(SPR_BFE1, 32773, 8, Action::None, S_NULL, 0, 0), // S_BFGLAND6
    st(SPR_BFE2, 32768, 8, Action::None, S_BFGEXP2, 0, 0), // S_BFGEXP
    st(SPR_BFE2, 32769, 8, Action::None, S_BFGEXP3, 0, 0), // S_BFGEXP2
    st(SPR_BFE2, 32770, 8, Action::None, S_BFGEXP4, 0, 0), // S_BFGEXP3
    st(SPR_BFE2, 32771, 8, Action::None, S_NULL, 0, 0), // S_BFGEXP4
    st(SPR_MISL, 32769, 8, Action::Explode, S_EXPLODE2, 0, 0), // S_EXPLODE1
    st(SPR_MISL, 32770, 6, Action::None, S_EXPLODE3, 0, 0), // S_EXPLODE2
    st(SPR_MISL, 32771, 4, Action::None, S_NULL, 0, 0), // S_EXPLODE3
    st(SPR_TFOG, 32768, 6, Action::None, S_TFOG01, 0, 0), // S_TFOG
    st(SPR_TFOG, 32769, 6, Action::None, S_TFOG02, 0, 0), // S_TFOG01
    st(SPR_TFOG, 32768, 6, Action::None, S_TFOG2, 0, 0), // S_TFOG02
    st(SPR_TFOG, 32769, 6, Action::None, S_TFOG3, 0, 0), // S_TFOG2
    st(SPR_TFOG, 32770, 6, Action::None, S_TFOG4, 0, 0), // S_TFOG3
    st(SPR_TFOG, 32771, 6, Action::None, S_TFOG5, 0, 0), // S_TFOG4
    st(SPR_TFOG, 32772, 6, Action::None, S_TFOG6, 0, 0), // S_TFOG5
    st(SPR_TFOG, 32773, 6, Action::None, S_TFOG7, 0, 0), // S_TFOG6
    st(SPR_TFOG, 32774, 6, Action::None, S_TFOG8, 0, 0), // S_TFOG7
    st(SPR_TFOG, 32775, 6, Action::None, S_TFOG9, 0, 0), // S_TFOG8
    st(SPR_TFOG, 32776, 6, Action::None, S_TFOG10, 0, 0), // S_TFOG9
    st(SPR_TFOG, 32777, 6, Action::None, S_NULL, 0, 0), // S_TFOG10
    st(SPR_IFOG, 32768, 6, Action::None, S_IFOG01, 0, 0), // S_IFOG
    st(SPR_IFOG, 32769, 6, Action::None, S_IFOG02, 0, 0), // S_IFOG01
    st(SPR_IFOG, 32768, 6, Action::None, S_IFOG2, 0, 0), // S_IFOG02
    st(SPR_IFOG, 32769, 6, Action::None, S_IFOG3, 0, 0), // S_IFOG2
    st(SPR_IFOG, 32770, 6, Action::None, S_IFOG4, 0, 0), // S_IFOG3
    st(SPR_IFOG, 32771, 6, Action::None, S_IFOG5, 0, 0), // S_IFOG4
    st(SPR_IFOG, 32772, 6, Action::None, S_NULL, 0, 0), // S_IFOG5
    st(SPR_PLAY, 0, -1, Action::None, S_NULL, 0, 0), // S_PLAY
    st(SPR_PLAY, 0, 4, Action::None, S_PLAY_RUN2, 0, 0), // S_PLAY_RUN1
    st(SPR_PLAY, 1, 4, Action::None, S_PLAY_RUN3, 0, 0), // S_PLAY_RUN2
    st(SPR_PLAY, 2, 4, Action::None, S_PLAY_RUN4, 0, 0), // S_PLAY_RUN3
    st(SPR_PLAY, 3, 4, Action::None, S_PLAY_RUN1, 0, 0), // S_PLAY_RUN4
    st(SPR_PLAY, 4, 12, Action::None, S_PLAY, 0, 0), // S_PLAY_ATK1
    st(SPR_PLAY, 32773, 6, Action::None, S_PLAY_ATK1, 0, 0), // S_PLAY_ATK2
    st(SPR_PLAY, 6, 4, Action::None, S_PLAY_PAIN2, 0, 0), // S_PLAY_PAIN
    st(SPR_PLAY, 6, 4, Action::Pain, S_PLAY, 0, 0), // S_PLAY_PAIN2
    st(SPR_PLAY, 7, 10, Action::None, S_PLAY_DIE2, 0, 0), // S_PLAY_DIE1
    st(SPR_PLAY, 8, 10, Action::PlayerScream, S_PLAY_DIE3, 0, 0), // S_PLAY_DIE2
    st(SPR_PLAY, 9, 10, Action::Fall, S_PLAY_DIE4, 0, 0), // S_PLAY_DIE3
    st(SPR_PLAY, 10, 10, Action::None, S_PLAY_DIE5, 0, 0), // S_PLAY_DIE4
    st(SPR_PLAY, 11, 10, Action::None, S_PLAY_DIE6, 0, 0), // S_PLAY_DIE5
    st(SPR_PLAY, 12, 10, Action::None, S_PLAY_DIE7, 0, 0), // S_PLAY_DIE6
    st(SPR_PLAY, 13, -1, Action::None, S_NULL, 0, 0), // S_PLAY_DIE7
    st(SPR_PLAY, 14, 5, Action::None, S_PLAY_XDIE2, 0, 0), // S_PLAY_XDIE1
    st(SPR_PLAY, 15, 5, Action::XScream, S_PLAY_XDIE3, 0, 0), // S_PLAY_XDIE2
    st(SPR_PLAY, 16, 5, Action::Fall, S_PLAY_XDIE4, 0, 0), // S_PLAY_XDIE3
    st(SPR_PLAY, 17, 5, Action::None, S_PLAY_XDIE5, 0, 0), // S_PLAY_XDIE4
    st(SPR_PLAY, 18, 5, Action::None, S_PLAY_XDIE6, 0, 0), // S_PLAY_XDIE5
    st(SPR_PLAY, 19, 5, Action::None, S_PLAY_XDIE7, 0, 0), // S_PLAY_XDIE6
    st(SPR_PLAY, 20, 5, Action::None, S_PLAY_XDIE8, 0, 0), // S_PLAY_XDIE7
    st(SPR_PLAY, 21, 5, Action::None, S_PLAY_XDIE9, 0, 0), // S_PLAY_XDIE8
    st(SPR_PLAY, 22, -1, Action::None, S_NULL, 0, 0), // S_PLAY_XDIE9
    st(SPR_POSS, 0, 10, Action::Look, S_POSS_STND2, 0, 0), // S_POSS_STND
    st(SPR_POSS, 1, 10, Action::Look, S_POSS_STND, 0, 0), // S_POSS_STND2
    st(SPR_POSS, 0, 4, Action::Chase, S_POSS_RUN2, 0, 0), // S_POSS_RUN1
    st(SPR_POSS, 0, 4, Action::Chase, S_POSS_RUN3, 0, 0), // S_POSS_RUN2
    st(SPR_POSS, 1, 4, Action::Chase, S_POSS_RUN4, 0, 0), // S_POSS_RUN3
    st(SPR_POSS, 1, 4, Action::Chase, S_POSS_RUN5, 0, 0), // S_POSS_RUN4
    st(SPR_POSS, 2, 4, Action::Chase, S_POSS_RUN6, 0, 0), // S_POSS_RUN5
    st(SPR_POSS, 2, 4, Action::Chase, S_POSS_RUN7, 0, 0), // S_POSS_RUN6
    st(SPR_POSS, 3, 4, Action::Chase, S_POSS_RUN8, 0, 0), // S_POSS_RUN7
    st(SPR_POSS, 3, 4, Action::Chase, S_POSS_RUN1, 0, 0), // S_POSS_RUN8
    st(SPR_POSS, 4, 10, Action::FaceTarget, S_POSS_ATK2, 0, 0), // S_POSS_ATK1
    st(SPR_POSS, 5, 8, Action::PosAttack, S_POSS_ATK3, 0, 0), // S_POSS_ATK2
    st(SPR_POSS, 4, 8, Action::None, S_POSS_RUN1, 0, 0), // S_POSS_ATK3
    st(SPR_POSS, 6, 3, Action::None, S_POSS_PAIN2, 0, 0), // S_POSS_PAIN
    st(SPR_POSS, 6, 3, Action::Pain, S_POSS_RUN1, 0, 0), // S_POSS_PAIN2
    st(SPR_POSS, 7, 5, Action::None, S_POSS_DIE2, 0, 0), // S_POSS_DIE1
    st(SPR_POSS, 8, 5, Action::Scream, S_POSS_DIE3, 0, 0), // S_POSS_DIE2
    st(SPR_POSS, 9, 5, Action::Fall, S_POSS_DIE4, 0, 0), // S_POSS_DIE3
    st(SPR_POSS, 10, 5, Action::None, S_POSS_DIE5, 0, 0), // S_POSS_DIE4
    st(SPR_POSS, 11, -1, Action::None, S_NULL, 0, 0), // S_POSS_DIE5
    st(SPR_POSS, 12, 5, Action::None, S_POSS_XDIE2, 0, 0), // S_POSS_XDIE1
    st(SPR_POSS, 13, 5, Action::XScream, S_POSS_XDIE3, 0, 0), // S_POSS_XDIE2
    st(SPR_POSS, 14, 5, Action::Fall, S_POSS_XDIE4, 0, 0), // S_POSS_XDIE3
    st(SPR_POSS, 15, 5, Action::None, S_POSS_XDIE5, 0, 0), // S_POSS_XDIE4
    st(SPR_POSS, 16, 5, Action::None, S_POSS_XDIE6, 0, 0), // S_POSS_XDIE5
    st(SPR_POSS, 17, 5, Action::None, S_POSS_XDIE7, 0, 0), // S_POSS_XDIE6
    st(SPR_POSS, 18, 5, Action::None, S_POSS_XDIE8, 0, 0), // S_POSS_XDIE7
    st(SPR_POSS, 19, 5, Action::None, S_POSS_XDIE9, 0, 0), // S_POSS_XDIE8
    st(SPR_POSS, 20, -1, Action::None, S_NULL, 0, 0), // S_POSS_XDIE9
    st(SPR_POSS, 10, 5, Action::None, S_POSS_RAISE2, 0, 0), // S_POSS_RAISE1
    st(SPR_POSS, 9, 5, Action::None, S_POSS_RAISE3, 0, 0), // S_POSS_RAISE2
    st(SPR_POSS, 8, 5, Action::None, S_POSS_RAISE4, 0, 0), // S_POSS_RAISE3
    st(SPR_POSS, 7, 5, Action::None, S_POSS_RUN1, 0, 0), // S_POSS_RAISE4
    st(SPR_SPOS, 0, 10, Action::Look, S_SPOS_STND2, 0, 0), // S_SPOS_STND
    st(SPR_SPOS, 1, 10, Action::Look, S_SPOS_STND, 0, 0), // S_SPOS_STND2
    st(SPR_SPOS, 0, 3, Action::Chase, S_SPOS_RUN2, 0, 0), // S_SPOS_RUN1
    st(SPR_SPOS, 0, 3, Action::Chase, S_SPOS_RUN3, 0, 0), // S_SPOS_RUN2
    st(SPR_SPOS, 1, 3, Action::Chase, S_SPOS_RUN4, 0, 0), // S_SPOS_RUN3
    st(SPR_SPOS, 1, 3, Action::Chase, S_SPOS_RUN5, 0, 0), // S_SPOS_RUN4
    st(SPR_SPOS, 2, 3, Action::Chase, S_SPOS_RUN6, 0, 0), // S_SPOS_RUN5
    st(SPR_SPOS, 2, 3, Action::Chase, S_SPOS_RUN7, 0, 0), // S_SPOS_RUN6
    st(SPR_SPOS, 3, 3, Action::Chase, S_SPOS_RUN8, 0, 0), // S_SPOS_RUN7
    st(SPR_SPOS, 3, 3, Action::Chase, S_SPOS_RUN1, 0, 0), // S_SPOS_RUN8
    st(SPR_SPOS, 4, 10, Action::FaceTarget, S_SPOS_ATK2, 0, 0), // S_SPOS_ATK1
    st(SPR_SPOS, 32773, 10, Action::SPosAttack, S_SPOS_ATK3, 0, 0), // S_SPOS_ATK2
    st(SPR_SPOS, 4, 10, Action::None, S_SPOS_RUN1, 0, 0), // S_SPOS_ATK3
    st(SPR_SPOS, 6, 3, Action::None, S_SPOS_PAIN2, 0, 0), // S_SPOS_PAIN
    st(SPR_SPOS, 6, 3, Action::Pain, S_SPOS_RUN1, 0, 0), // S_SPOS_PAIN2
    st(SPR_SPOS, 7, 5, Action::None, S_SPOS_DIE2, 0, 0), // S_SPOS_DIE1
    st(SPR_SPOS, 8, 5, Action::Scream, S_SPOS_DIE3, 0, 0), // S_SPOS_DIE2
    st(SPR_SPOS, 9, 5, Action::Fall, S_SPOS_DIE4, 0, 0), // S_SPOS_DIE3
    st(SPR_SPOS, 10, 5, Action::None, S_SPOS_DIE5, 0, 0), // S_SPOS_DIE4
    st(SPR_SPOS, 11, -1, Action::None, S_NULL, 0, 0), // S_SPOS_DIE5
    st(SPR_SPOS, 12, 5, Action::None, S_SPOS_XDIE2, 0, 0), // S_SPOS_XDIE1
    st(SPR_SPOS, 13, 5, Action::XScream, S_SPOS_XDIE3, 0, 0), // S_SPOS_XDIE2
    st(SPR_SPOS, 14, 5, Action::Fall, S_SPOS_XDIE4, 0, 0), // S_SPOS_XDIE3
    st(SPR_SPOS, 15, 5, Action::None, S_SPOS_XDIE5, 0, 0), // S_SPOS_XDIE4
    st(SPR_SPOS, 16, 5, Action::None, S_SPOS_XDIE6, 0, 0), // S_SPOS_XDIE5
    st(SPR_SPOS, 17, 5, Action::None, S_SPOS_XDIE7, 0, 0), // S_SPOS_XDIE6
    st(SPR_SPOS, 18, 5, Action::None, S_SPOS_XDIE8, 0, 0), // S_SPOS_XDIE7
    st(SPR_SPOS, 19, 5, Action::None, S_SPOS_XDIE9, 0, 0), // S_SPOS_XDIE8
    st(SPR_SPOS, 20, -1, Action::None, S_NULL, 0, 0), // S_SPOS_XDIE9
    st(SPR_SPOS, 11, 5, Action::None, S_SPOS_RAISE2, 0, 0), // S_SPOS_RAISE1
    st(SPR_SPOS, 10, 5, Action::None, S_SPOS_RAISE3, 0, 0), // S_SPOS_RAISE2
    st(SPR_SPOS, 9, 5, Action::None, S_SPOS_RAISE4, 0, 0), // S_SPOS_RAISE3
    st(SPR_SPOS, 8, 5, Action::None, S_SPOS_RAISE5, 0, 0), // S_SPOS_RAISE4
    st(SPR_SPOS, 7, 5, Action::None, S_SPOS_RUN1, 0, 0), // S_SPOS_RAISE5
    st(SPR_VILE, 0, 10, Action::Look, S_VILE_STND2, 0, 0), // S_VILE_STND
    st(SPR_VILE, 1, 10, Action::Look, S_VILE_STND, 0, 0), // S_VILE_STND2
    st(SPR_VILE, 0, 2, Action::VileChase, S_VILE_RUN2, 0, 0), // S_VILE_RUN1
    st(SPR_VILE, 0, 2, Action::VileChase, S_VILE_RUN3, 0, 0), // S_VILE_RUN2
    st(SPR_VILE, 1, 2, Action::VileChase, S_VILE_RUN4, 0, 0), // S_VILE_RUN3
    st(SPR_VILE, 1, 2, Action::VileChase, S_VILE_RUN5, 0, 0), // S_VILE_RUN4
    st(SPR_VILE, 2, 2, Action::VileChase, S_VILE_RUN6, 0, 0), // S_VILE_RUN5
    st(SPR_VILE, 2, 2, Action::VileChase, S_VILE_RUN7, 0, 0), // S_VILE_RUN6
    st(SPR_VILE, 3, 2, Action::VileChase, S_VILE_RUN8, 0, 0), // S_VILE_RUN7
    st(SPR_VILE, 3, 2, Action::VileChase, S_VILE_RUN9, 0, 0), // S_VILE_RUN8
    st(SPR_VILE, 4, 2, Action::VileChase, S_VILE_RUN10, 0, 0), // S_VILE_RUN9
    st(SPR_VILE, 4, 2, Action::VileChase, S_VILE_RUN11, 0, 0), // S_VILE_RUN10
    st(SPR_VILE, 5, 2, Action::VileChase, S_VILE_RUN12, 0, 0), // S_VILE_RUN11
    st(SPR_VILE, 5, 2, Action::VileChase, S_VILE_RUN1, 0, 0), // S_VILE_RUN12
    st(SPR_VILE, 32774, 0, Action::VileStart, S_VILE_ATK2, 0, 0), // S_VILE_ATK1
    st(SPR_VILE, 32774, 10, Action::FaceTarget, S_VILE_ATK3, 0, 0), // S_VILE_ATK2
    st(SPR_VILE, 32775, 8, Action::VileTarget, S_VILE_ATK4, 0, 0), // S_VILE_ATK3
    st(SPR_VILE, 32776, 8, Action::FaceTarget, S_VILE_ATK5, 0, 0), // S_VILE_ATK4
    st(SPR_VILE, 32777, 8, Action::FaceTarget, S_VILE_ATK6, 0, 0), // S_VILE_ATK5
    st(SPR_VILE, 32778, 8, Action::FaceTarget, S_VILE_ATK7, 0, 0), // S_VILE_ATK6
    st(SPR_VILE, 32779, 8, Action::FaceTarget, S_VILE_ATK8, 0, 0), // S_VILE_ATK7
    st(SPR_VILE, 32780, 8, Action::FaceTarget, S_VILE_ATK9, 0, 0), // S_VILE_ATK8
    st(SPR_VILE, 32781, 8, Action::FaceTarget, S_VILE_ATK10, 0, 0), // S_VILE_ATK9
    st(SPR_VILE, 32782, 8, Action::VileAttack, S_VILE_ATK11, 0, 0), // S_VILE_ATK10
    st(SPR_VILE, 32783, 20, Action::None, S_VILE_RUN1, 0, 0), // S_VILE_ATK11
    st(SPR_VILE, 32794, 10, Action::None, S_VILE_HEAL2, 0, 0), // S_VILE_HEAL1
    st(SPR_VILE, 32795, 10, Action::None, S_VILE_HEAL3, 0, 0), // S_VILE_HEAL2
    st(SPR_VILE, 32796, 10, Action::None, S_VILE_RUN1, 0, 0), // S_VILE_HEAL3
    st(SPR_VILE, 16, 5, Action::None, S_VILE_PAIN2, 0, 0), // S_VILE_PAIN
    st(SPR_VILE, 16, 5, Action::Pain, S_VILE_RUN1, 0, 0), // S_VILE_PAIN2
    st(SPR_VILE, 16, 7, Action::None, S_VILE_DIE2, 0, 0), // S_VILE_DIE1
    st(SPR_VILE, 17, 7, Action::Scream, S_VILE_DIE3, 0, 0), // S_VILE_DIE2
    st(SPR_VILE, 18, 7, Action::Fall, S_VILE_DIE4, 0, 0), // S_VILE_DIE3
    st(SPR_VILE, 19, 7, Action::None, S_VILE_DIE5, 0, 0), // S_VILE_DIE4
    st(SPR_VILE, 20, 7, Action::None, S_VILE_DIE6, 0, 0), // S_VILE_DIE5
    st(SPR_VILE, 21, 7, Action::None, S_VILE_DIE7, 0, 0), // S_VILE_DIE6
    st(SPR_VILE, 22, 7, Action::None, S_VILE_DIE8, 0, 0), // S_VILE_DIE7
    st(SPR_VILE, 23, 5, Action::None, S_VILE_DIE9, 0, 0), // S_VILE_DIE8
    st(SPR_VILE, 24, 5, Action::None, S_VILE_DIE10, 0, 0), // S_VILE_DIE9
    st(SPR_VILE, 25, -1, Action::None, S_NULL, 0, 0), // S_VILE_DIE10
    st(SPR_FIRE, 32768, 2, Action::StartFire, S_FIRE2, 0, 0), // S_FIRE1
    st(SPR_FIRE, 32769, 2, Action::Fire, S_FIRE3, 0, 0), // S_FIRE2
    st(SPR_FIRE, 32768, 2, Action::Fire, S_FIRE4, 0, 0), // S_FIRE3
    st(SPR_FIRE, 32769, 2, Action::Fire, S_FIRE5, 0, 0), // S_FIRE4
    st(SPR_FIRE, 32770, 2, Action::FireCrackle, S_FIRE6, 0, 0), // S_FIRE5
    st(SPR_FIRE, 32769, 2, Action::Fire, S_FIRE7, 0, 0), // S_FIRE6
    st(SPR_FIRE, 32770, 2, Action::Fire, S_FIRE8, 0, 0), // S_FIRE7
    st(SPR_FIRE, 32769, 2, Action::Fire, S_FIRE9, 0, 0), // S_FIRE8
    st(SPR_FIRE, 32770, 2, Action::Fire, S_FIRE10, 0, 0), // S_FIRE9
    st(SPR_FIRE, 32771, 2, Action::Fire, S_FIRE11, 0, 0), // S_FIRE10
    st(SPR_FIRE, 32770, 2, Action::Fire, S_FIRE12, 0, 0), // S_FIRE11
    st(SPR_FIRE, 32771, 2, Action::Fire, S_FIRE13, 0, 0), // S_FIRE12
    st(SPR_FIRE, 32770, 2, Action::Fire, S_FIRE14, 0, 0), // S_FIRE13
    st(SPR_FIRE, 32771, 2, Action::Fire, S_FIRE15, 0, 0), // S_FIRE14
    st(SPR_FIRE, 32772, 2, Action::Fire, S_FIRE16, 0, 0), // S_FIRE15
    st(SPR_FIRE, 32771, 2, Action::Fire, S_FIRE17, 0, 0), // S_FIRE16
    st(SPR_FIRE, 32772, 2, Action::Fire, S_FIRE18, 0, 0), // S_FIRE17
    st(SPR_FIRE, 32771, 2, Action::Fire, S_FIRE19, 0, 0), // S_FIRE18
    st(SPR_FIRE, 32772, 2, Action::FireCrackle, S_FIRE20, 0, 0), // S_FIRE19
    st(SPR_FIRE, 32773, 2, Action::Fire, S_FIRE21, 0, 0), // S_FIRE20
    st(SPR_FIRE, 32772, 2, Action::Fire, S_FIRE22, 0, 0), // S_FIRE21
    st(SPR_FIRE, 32773, 2, Action::Fire, S_FIRE23, 0, 0), // S_FIRE22
    st(SPR_FIRE, 32772, 2, Action::Fire, S_FIRE24, 0, 0), // S_FIRE23
    st(SPR_FIRE, 32773, 2, Action::Fire, S_FIRE25, 0, 0), // S_FIRE24
    st(SPR_FIRE, 32774, 2, Action::Fire, S_FIRE26, 0, 0), // S_FIRE25
    st(SPR_FIRE, 32775, 2, Action::Fire, S_FIRE27, 0, 0), // S_FIRE26
    st(SPR_FIRE, 32774, 2, Action::Fire, S_FIRE28, 0, 0), // S_FIRE27
    st(SPR_FIRE, 32775, 2, Action::Fire, S_FIRE29, 0, 0), // S_FIRE28
    st(SPR_FIRE, 32774, 2, Action::Fire, S_FIRE30, 0, 0), // S_FIRE29
    st(SPR_FIRE, 32775, 2, Action::Fire, S_NULL, 0, 0), // S_FIRE30
    st(SPR_PUFF, 1, 4, Action::None, S_SMOKE2, 0, 0), // S_SMOKE1
    st(SPR_PUFF, 2, 4, Action::None, S_SMOKE3, 0, 0), // S_SMOKE2
    st(SPR_PUFF, 1, 4, Action::None, S_SMOKE4, 0, 0), // S_SMOKE3
    st(SPR_PUFF, 2, 4, Action::None, S_SMOKE5, 0, 0), // S_SMOKE4
    st(SPR_PUFF, 3, 4, Action::None, S_NULL, 0, 0), // S_SMOKE5
    st(SPR_FATB, 32768, 2, Action::Tracer, S_TRACER2, 0, 0), // S_TRACER
    st(SPR_FATB, 32769, 2, Action::Tracer, S_TRACER, 0, 0), // S_TRACER2
    st(SPR_FBXP, 32768, 8, Action::None, S_TRACEEXP2, 0, 0), // S_TRACEEXP1
    st(SPR_FBXP, 32769, 6, Action::None, S_TRACEEXP3, 0, 0), // S_TRACEEXP2
    st(SPR_FBXP, 32770, 4, Action::None, S_NULL, 0, 0), // S_TRACEEXP3
    st(SPR_SKEL, 0, 10, Action::Look, S_SKEL_STND2, 0, 0), // S_SKEL_STND
    st(SPR_SKEL, 1, 10, Action::Look, S_SKEL_STND, 0, 0), // S_SKEL_STND2
    st(SPR_SKEL, 0, 2, Action::Chase, S_SKEL_RUN2, 0, 0), // S_SKEL_RUN1
    st(SPR_SKEL, 0, 2, Action::Chase, S_SKEL_RUN3, 0, 0), // S_SKEL_RUN2
    st(SPR_SKEL, 1, 2, Action::Chase, S_SKEL_RUN4, 0, 0), // S_SKEL_RUN3
    st(SPR_SKEL, 1, 2, Action::Chase, S_SKEL_RUN5, 0, 0), // S_SKEL_RUN4
    st(SPR_SKEL, 2, 2, Action::Chase, S_SKEL_RUN6, 0, 0), // S_SKEL_RUN5
    st(SPR_SKEL, 2, 2, Action::Chase, S_SKEL_RUN7, 0, 0), // S_SKEL_RUN6
    st(SPR_SKEL, 3, 2, Action::Chase, S_SKEL_RUN8, 0, 0), // S_SKEL_RUN7
    st(SPR_SKEL, 3, 2, Action::Chase, S_SKEL_RUN9, 0, 0), // S_SKEL_RUN8
    st(SPR_SKEL, 4, 2, Action::Chase, S_SKEL_RUN10, 0, 0), // S_SKEL_RUN9
    st(SPR_SKEL, 4, 2, Action::Chase, S_SKEL_RUN11, 0, 0), // S_SKEL_RUN10
    st(SPR_SKEL, 5, 2, Action::Chase, S_SKEL_RUN12, 0, 0), // S_SKEL_RUN11
    st(SPR_SKEL, 5, 2, Action::Chase, S_SKEL_RUN1, 0, 0), // S_SKEL_RUN12
    st(SPR_SKEL, 6, 0, Action::FaceTarget, S_SKEL_FIST2, 0, 0), // S_SKEL_FIST1
    st(SPR_SKEL, 6, 6, Action::SkelWhoosh, S_SKEL_FIST3, 0, 0), // S_SKEL_FIST2
    st(SPR_SKEL, 7, 6, Action::FaceTarget, S_SKEL_FIST4, 0, 0), // S_SKEL_FIST3
    st(SPR_SKEL, 8, 6, Action::SkelFist, S_SKEL_RUN1, 0, 0), // S_SKEL_FIST4
    st(SPR_SKEL, 32777, 0, Action::FaceTarget, S_SKEL_MISS2, 0, 0), // S_SKEL_MISS1
    st(SPR_SKEL, 32777, 10, Action::FaceTarget, S_SKEL_MISS3, 0, 0), // S_SKEL_MISS2
    st(SPR_SKEL, 10, 10, Action::SkelMissile, S_SKEL_MISS4, 0, 0), // S_SKEL_MISS3
    st(SPR_SKEL, 10, 10, Action::FaceTarget, S_SKEL_RUN1, 0, 0), // S_SKEL_MISS4
    st(SPR_SKEL, 11, 5, Action::None, S_SKEL_PAIN2, 0, 0), // S_SKEL_PAIN
    st(SPR_SKEL, 11, 5, Action::Pain, S_SKEL_RUN1, 0, 0), // S_SKEL_PAIN2
    st(SPR_SKEL, 11, 7, Action::None, S_SKEL_DIE2, 0, 0), // S_SKEL_DIE1
    st(SPR_SKEL, 12, 7, Action::None, S_SKEL_DIE3, 0, 0), // S_SKEL_DIE2
    st(SPR_SKEL, 13, 7, Action::Scream, S_SKEL_DIE4, 0, 0), // S_SKEL_DIE3
    st(SPR_SKEL, 14, 7, Action::Fall, S_SKEL_DIE5, 0, 0), // S_SKEL_DIE4
    st(SPR_SKEL, 15, 7, Action::None, S_SKEL_DIE6, 0, 0), // S_SKEL_DIE5
    st(SPR_SKEL, 16, -1, Action::None, S_NULL, 0, 0), // S_SKEL_DIE6
    st(SPR_SKEL, 16, 5, Action::None, S_SKEL_RAISE2, 0, 0), // S_SKEL_RAISE1
    st(SPR_SKEL, 15, 5, Action::None, S_SKEL_RAISE3, 0, 0), // S_SKEL_RAISE2
    st(SPR_SKEL, 14, 5, Action::None, S_SKEL_RAISE4, 0, 0), // S_SKEL_RAISE3
    st(SPR_SKEL, 13, 5, Action::None, S_SKEL_RAISE5, 0, 0), // S_SKEL_RAISE4
    st(SPR_SKEL, 12, 5, Action::None, S_SKEL_RAISE6, 0, 0), // S_SKEL_RAISE5
    st(SPR_SKEL, 11, 5, Action::None, S_SKEL_RUN1, 0, 0), // S_SKEL_RAISE6
    st(SPR_MANF, 32768, 4, Action::None, S_FATSHOT2, 0, 0), // S_FATSHOT1
    st(SPR_MANF, 32769, 4, Action::None, S_FATSHOT1, 0, 0), // S_FATSHOT2
    st(SPR_MISL, 32769, 8, Action::None, S_FATSHOTX2, 0, 0), // S_FATSHOTX1
    st(SPR_MISL, 32770, 6, Action::None, S_FATSHOTX3, 0, 0), // S_FATSHOTX2
    st(SPR_MISL, 32771, 4, Action::None, S_NULL, 0, 0), // S_FATSHOTX3
    st(SPR_FATT, 0, 15, Action::Look, S_FATT_STND2, 0, 0), // S_FATT_STND
    st(SPR_FATT, 1, 15, Action::Look, S_FATT_STND, 0, 0), // S_FATT_STND2
    st(SPR_FATT, 0, 4, Action::Chase, S_FATT_RUN2, 0, 0), // S_FATT_RUN1
    st(SPR_FATT, 0, 4, Action::Chase, S_FATT_RUN3, 0, 0), // S_FATT_RUN2
    st(SPR_FATT, 1, 4, Action::Chase, S_FATT_RUN4, 0, 0), // S_FATT_RUN3
    st(SPR_FATT, 1, 4, Action::Chase, S_FATT_RUN5, 0, 0), // S_FATT_RUN4
    st(SPR_FATT, 2, 4, Action::Chase, S_FATT_RUN6, 0, 0), // S_FATT_RUN5
    st(SPR_FATT, 2, 4, Action::Chase, S_FATT_RUN7, 0, 0), // S_FATT_RUN6
    st(SPR_FATT, 3, 4, Action::Chase, S_FATT_RUN8, 0, 0), // S_FATT_RUN7
    st(SPR_FATT, 3, 4, Action::Chase, S_FATT_RUN9, 0, 0), // S_FATT_RUN8
    st(SPR_FATT, 4, 4, Action::Chase, S_FATT_RUN10, 0, 0), // S_FATT_RUN9
    st(SPR_FATT, 4, 4, Action::Chase, S_FATT_RUN11, 0, 0), // S_FATT_RUN10
    st(SPR_FATT, 5, 4, Action::Chase, S_FATT_RUN12, 0, 0), // S_FATT_RUN11
    st(SPR_FATT, 5, 4, Action::Chase, S_FATT_RUN1, 0, 0), // S_FATT_RUN12
    st(SPR_FATT, 6, 20, Action::FatRaise, S_FATT_ATK2, 0, 0), // S_FATT_ATK1
    st(SPR_FATT, 32775, 10, Action::FatAttack1, S_FATT_ATK3, 0, 0), // S_FATT_ATK2
    st(SPR_FATT, 8, 5, Action::FaceTarget, S_FATT_ATK4, 0, 0), // S_FATT_ATK3
    st(SPR_FATT, 6, 5, Action::FaceTarget, S_FATT_ATK5, 0, 0), // S_FATT_ATK4
    st(SPR_FATT, 32775, 10, Action::FatAttack2, S_FATT_ATK6, 0, 0), // S_FATT_ATK5
    st(SPR_FATT, 8, 5, Action::FaceTarget, S_FATT_ATK7, 0, 0), // S_FATT_ATK6
    st(SPR_FATT, 6, 5, Action::FaceTarget, S_FATT_ATK8, 0, 0), // S_FATT_ATK7
    st(SPR_FATT, 32775, 10, Action::FatAttack3, S_FATT_ATK9, 0, 0), // S_FATT_ATK8
    st(SPR_FATT, 8, 5, Action::FaceTarget, S_FATT_ATK10, 0, 0), // S_FATT_ATK9
    st(SPR_FATT, 6, 5, Action::FaceTarget, S_FATT_RUN1, 0, 0), // S_FATT_ATK10
    st(SPR_FATT, 9, 3, Action::None, S_FATT_PAIN2, 0, 0), // S_FATT_PAIN
    st(SPR_FATT, 9, 3, Action::Pain, S_FATT_RUN1, 0, 0), // S_FATT_PAIN2
    st(SPR_FATT, 10, 6, Action::None, S_FATT_DIE2, 0, 0), // S_FATT_DIE1
    st(SPR_FATT, 11, 6, Action::Scream, S_FATT_DIE3, 0, 0), // S_FATT_DIE2
    st(SPR_FATT, 12, 6, Action::Fall, S_FATT_DIE4, 0, 0), // S_FATT_DIE3
    st(SPR_FATT, 13, 6, Action::None, S_FATT_DIE5, 0, 0), // S_FATT_DIE4
    st(SPR_FATT, 14, 6, Action::None, S_FATT_DIE6, 0, 0), // S_FATT_DIE5
    st(SPR_FATT, 15, 6, Action::None, S_FATT_DIE7, 0, 0), // S_FATT_DIE6
    st(SPR_FATT, 16, 6, Action::None, S_FATT_DIE8, 0, 0), // S_FATT_DIE7
    st(SPR_FATT, 17, 6, Action::None, S_FATT_DIE9, 0, 0), // S_FATT_DIE8
    st(SPR_FATT, 18, 6, Action::None, S_FATT_DIE10, 0, 0), // S_FATT_DIE9
    st(SPR_FATT, 19, -1, Action::BossDeath, S_NULL, 0, 0), // S_FATT_DIE10
    st(SPR_FATT, 17, 5, Action::None, S_FATT_RAISE2, 0, 0), // S_FATT_RAISE1
    st(SPR_FATT, 16, 5, Action::None, S_FATT_RAISE3, 0, 0), // S_FATT_RAISE2
    st(SPR_FATT, 15, 5, Action::None, S_FATT_RAISE4, 0, 0), // S_FATT_RAISE3
    st(SPR_FATT, 14, 5, Action::None, S_FATT_RAISE5, 0, 0), // S_FATT_RAISE4
    st(SPR_FATT, 13, 5, Action::None, S_FATT_RAISE6, 0, 0), // S_FATT_RAISE5
    st(SPR_FATT, 12, 5, Action::None, S_FATT_RAISE7, 0, 0), // S_FATT_RAISE6
    st(SPR_FATT, 11, 5, Action::None, S_FATT_RAISE8, 0, 0), // S_FATT_RAISE7
    st(SPR_FATT, 10, 5, Action::None, S_FATT_RUN1, 0, 0), // S_FATT_RAISE8
    st(SPR_CPOS, 0, 10, Action::Look, S_CPOS_STND2, 0, 0), // S_CPOS_STND
    st(SPR_CPOS, 1, 10, Action::Look, S_CPOS_STND, 0, 0), // S_CPOS_STND2
    st(SPR_CPOS, 0, 3, Action::Chase, S_CPOS_RUN2, 0, 0), // S_CPOS_RUN1
    st(SPR_CPOS, 0, 3, Action::Chase, S_CPOS_RUN3, 0, 0), // S_CPOS_RUN2
    st(SPR_CPOS, 1, 3, Action::Chase, S_CPOS_RUN4, 0, 0), // S_CPOS_RUN3
    st(SPR_CPOS, 1, 3, Action::Chase, S_CPOS_RUN5, 0, 0), // S_CPOS_RUN4
    st(SPR_CPOS, 2, 3, Action::Chase, S_CPOS_RUN6, 0, 0), // S_CPOS_RUN5
    st(SPR_CPOS, 2, 3, Action::Chase, S_CPOS_RUN7, 0, 0), // S_CPOS_RUN6
    st(SPR_CPOS, 3, 3, Action::Chase, S_CPOS_RUN8, 0, 0), // S_CPOS_RUN7
    st(SPR_CPOS, 3, 3, Action::Chase, S_CPOS_RUN1, 0, 0), // S_CPOS_RUN8
    st(SPR_CPOS, 4, 10, Action::FaceTarget, S_CPOS_ATK2, 0, 0), // S_CPOS_ATK1
    st(SPR_CPOS, 32773, 4, Action::CPosAttack, S_CPOS_ATK3, 0, 0), // S_CPOS_ATK2
    st(SPR_CPOS, 32772, 4, Action::CPosAttack, S_CPOS_ATK4, 0, 0), // S_CPOS_ATK3
    st(SPR_CPOS, 5, 1, Action::CPosRefire, S_CPOS_ATK2, 0, 0), // S_CPOS_ATK4
    st(SPR_CPOS, 6, 3, Action::None, S_CPOS_PAIN2, 0, 0), // S_CPOS_PAIN
    st(SPR_CPOS, 6, 3, Action::Pain, S_CPOS_RUN1, 0, 0), // S_CPOS_PAIN2
    st(SPR_CPOS, 7, 5, Action::None, S_CPOS_DIE2, 0, 0), // S_CPOS_DIE1
    st(SPR_CPOS, 8, 5, Action::Scream, S_CPOS_DIE3, 0, 0), // S_CPOS_DIE2
    st(SPR_CPOS, 9, 5, Action::Fall, S_CPOS_DIE4, 0, 0), // S_CPOS_DIE3
    st(SPR_CPOS, 10, 5, Action::None, S_CPOS_DIE5, 0, 0), // S_CPOS_DIE4
    st(SPR_CPOS, 11, 5, Action::None, S_CPOS_DIE6, 0, 0), // S_CPOS_DIE5
    st(SPR_CPOS, 12, 5, Action::None, S_CPOS_DIE7, 0, 0), // S_CPOS_DIE6
    st(SPR_CPOS, 13, -1, Action::None, S_NULL, 0, 0), // S_CPOS_DIE7
    st(SPR_CPOS, 14, 5, Action::None, S_CPOS_XDIE2, 0, 0), // S_CPOS_XDIE1
    st(SPR_CPOS, 15, 5, Action::XScream, S_CPOS_XDIE3, 0, 0), // S_CPOS_XDIE2
    st(SPR_CPOS, 16, 5, Action::Fall, S_CPOS_XDIE4, 0, 0), // S_CPOS_XDIE3
    st(SPR_CPOS, 17, 5, Action::None, S_CPOS_XDIE5, 0, 0), // S_CPOS_XDIE4
    st(SPR_CPOS, 18, 5, Action::None, S_CPOS_XDIE6, 0, 0), // S_CPOS_XDIE5
    st(SPR_CPOS, 19, -1, Action::None, S_NULL, 0, 0), // S_CPOS_XDIE6
    st(SPR_CPOS, 13, 5, Action::None, S_CPOS_RAISE2, 0, 0), // S_CPOS_RAISE1
    st(SPR_CPOS, 12, 5, Action::None, S_CPOS_RAISE3, 0, 0), // S_CPOS_RAISE2
    st(SPR_CPOS, 11, 5, Action::None, S_CPOS_RAISE4, 0, 0), // S_CPOS_RAISE3
    st(SPR_CPOS, 10, 5, Action::None, S_CPOS_RAISE5, 0, 0), // S_CPOS_RAISE4
    st(SPR_CPOS, 9, 5, Action::None, S_CPOS_RAISE6, 0, 0), // S_CPOS_RAISE5
    st(SPR_CPOS, 8, 5, Action::None, S_CPOS_RAISE7, 0, 0), // S_CPOS_RAISE6
    st(SPR_CPOS, 7, 5, Action::None, S_CPOS_RUN1, 0, 0), // S_CPOS_RAISE7
    st(SPR_TROO, 0, 10, Action::Look, S_TROO_STND2, 0, 0), // S_TROO_STND
    st(SPR_TROO, 1, 10, Action::Look, S_TROO_STND, 0, 0), // S_TROO_STND2
    st(SPR_TROO, 0, 3, Action::Chase, S_TROO_RUN2, 0, 0), // S_TROO_RUN1
    st(SPR_TROO, 0, 3, Action::Chase, S_TROO_RUN3, 0, 0), // S_TROO_RUN2
    st(SPR_TROO, 1, 3, Action::Chase, S_TROO_RUN4, 0, 0), // S_TROO_RUN3
    st(SPR_TROO, 1, 3, Action::Chase, S_TROO_RUN5, 0, 0), // S_TROO_RUN4
    st(SPR_TROO, 2, 3, Action::Chase, S_TROO_RUN6, 0, 0), // S_TROO_RUN5
    st(SPR_TROO, 2, 3, Action::Chase, S_TROO_RUN7, 0, 0), // S_TROO_RUN6
    st(SPR_TROO, 3, 3, Action::Chase, S_TROO_RUN8, 0, 0), // S_TROO_RUN7
    st(SPR_TROO, 3, 3, Action::Chase, S_TROO_RUN1, 0, 0), // S_TROO_RUN8
    st(SPR_TROO, 4, 8, Action::FaceTarget, S_TROO_ATK2, 0, 0), // S_TROO_ATK1
    st(SPR_TROO, 5, 8, Action::FaceTarget, S_TROO_ATK3, 0, 0), // S_TROO_ATK2
    st(SPR_TROO, 6, 6, Action::TroopAttack, S_TROO_RUN1, 0, 0), // S_TROO_ATK3
    st(SPR_TROO, 7, 2, Action::None, S_TROO_PAIN2, 0, 0), // S_TROO_PAIN
    st(SPR_TROO, 7, 2, Action::Pain, S_TROO_RUN1, 0, 0), // S_TROO_PAIN2
    st(SPR_TROO, 8, 8, Action::None, S_TROO_DIE2, 0, 0), // S_TROO_DIE1
    st(SPR_TROO, 9, 8, Action::Scream, S_TROO_DIE3, 0, 0), // S_TROO_DIE2
    st(SPR_TROO, 10, 6, Action::None, S_TROO_DIE4, 0, 0), // S_TROO_DIE3
    st(SPR_TROO, 11, 6, Action::Fall, S_TROO_DIE5, 0, 0), // S_TROO_DIE4
    st(SPR_TROO, 12, -1, Action::None, S_NULL, 0, 0), // S_TROO_DIE5
    st(SPR_TROO, 13, 5, Action::None, S_TROO_XDIE2, 0, 0), // S_TROO_XDIE1
    st(SPR_TROO, 14, 5, Action::XScream, S_TROO_XDIE3, 0, 0), // S_TROO_XDIE2
    st(SPR_TROO, 15, 5, Action::None, S_TROO_XDIE4, 0, 0), // S_TROO_XDIE3
    st(SPR_TROO, 16, 5, Action::Fall, S_TROO_XDIE5, 0, 0), // S_TROO_XDIE4
    st(SPR_TROO, 17, 5, Action::None, S_TROO_XDIE6, 0, 0), // S_TROO_XDIE5
    st(SPR_TROO, 18, 5, Action::None, S_TROO_XDIE7, 0, 0), // S_TROO_XDIE6
    st(SPR_TROO, 19, 5, Action::None, S_TROO_XDIE8, 0, 0), // S_TROO_XDIE7
    st(SPR_TROO, 20, -1, Action::None, S_NULL, 0, 0), // S_TROO_XDIE8
    st(SPR_TROO, 12, 8, Action::None, S_TROO_RAISE2, 0, 0), // S_TROO_RAISE1
    st(SPR_TROO, 11, 8, Action::None, S_TROO_RAISE3, 0, 0), // S_TROO_RAISE2
    st(SPR_TROO, 10, 6, Action::None, S_TROO_RAISE4, 0, 0), // S_TROO_RAISE3
    st(SPR_TROO, 9, 6, Action::None, S_TROO_RAISE5, 0, 0), // S_TROO_RAISE4
    st(SPR_TROO, 8, 6, Action::None, S_TROO_RUN1, 0, 0), // S_TROO_RAISE5
    st(SPR_SARG, 0, 10, Action::Look, S_SARG_STND2, 0, 0), // S_SARG_STND
    st(SPR_SARG, 1, 10, Action::Look, S_SARG_STND, 0, 0), // S_SARG_STND2
    st(SPR_SARG, 0, 2, Action::Chase, S_SARG_RUN2, 0, 0), // S_SARG_RUN1
    st(SPR_SARG, 0, 2, Action::Chase, S_SARG_RUN3, 0, 0), // S_SARG_RUN2
    st(SPR_SARG, 1, 2, Action::Chase, S_SARG_RUN4, 0, 0), // S_SARG_RUN3
    st(SPR_SARG, 1, 2, Action::Chase, S_SARG_RUN5, 0, 0), // S_SARG_RUN4
    st(SPR_SARG, 2, 2, Action::Chase, S_SARG_RUN6, 0, 0), // S_SARG_RUN5
    st(SPR_SARG, 2, 2, Action::Chase, S_SARG_RUN7, 0, 0), // S_SARG_RUN6
    st(SPR_SARG, 3, 2, Action::Chase, S_SARG_RUN8, 0, 0), // S_SARG_RUN7
    st(SPR_SARG, 3, 2, Action::Chase, S_SARG_RUN1, 0, 0), // S_SARG_RUN8
    st(SPR_SARG, 4, 8, Action::FaceTarget, S_SARG_ATK2, 0, 0), // S_SARG_ATK1
    st(SPR_SARG, 5, 8, Action::FaceTarget, S_SARG_ATK3, 0, 0), // S_SARG_ATK2
    st(SPR_SARG, 6, 8, Action::SargAttack, S_SARG_RUN1, 0, 0), // S_SARG_ATK3
    st(SPR_SARG, 7, 2, Action::None, S_SARG_PAIN2, 0, 0), // S_SARG_PAIN
    st(SPR_SARG, 7, 2, Action::Pain, S_SARG_RUN1, 0, 0), // S_SARG_PAIN2
    st(SPR_SARG, 8, 8, Action::None, S_SARG_DIE2, 0, 0), // S_SARG_DIE1
    st(SPR_SARG, 9, 8, Action::Scream, S_SARG_DIE3, 0, 0), // S_SARG_DIE2
    st(SPR_SARG, 10, 4, Action::None, S_SARG_DIE4, 0, 0), // S_SARG_DIE3
    st(SPR_SARG, 11, 4, Action::Fall, S_SARG_DIE5, 0, 0), // S_SARG_DIE4
    st(SPR_SARG, 12, 4, Action::None, S_SARG_DIE6, 0, 0), // S_SARG_DIE5
    st(SPR_SARG, 13, -1, Action::None, S_NULL, 0, 0), // S_SARG_DIE6
    st(SPR_SARG, 13, 5, Action::None, S_SARG_RAISE2, 0, 0), // S_SARG_RAISE1
    st(SPR_SARG, 12, 5, Action::None, S_SARG_RAISE3, 0, 0), // S_SARG_RAISE2
    st(SPR_SARG, 11, 5, Action::None, S_SARG_RAISE4, 0, 0), // S_SARG_RAISE3
    st(SPR_SARG, 10, 5, Action::None, S_SARG_RAISE5, 0, 0), // S_SARG_RAISE4
    st(SPR_SARG, 9, 5, Action::None, S_SARG_RAISE6, 0, 0), // S_SARG_RAISE5
    st(SPR_SARG, 8, 5, Action::None, S_SARG_RUN1, 0, 0), // S_SARG_RAISE6
    st(SPR_HEAD, 0, 10, Action::Look, S_HEAD_STND, 0, 0), // S_HEAD_STND
    st(SPR_HEAD, 0, 3, Action::Chase, S_HEAD_RUN1, 0, 0), // S_HEAD_RUN1
    st(SPR_HEAD, 1, 5, Action::FaceTarget, S_HEAD_ATK2, 0, 0), // S_HEAD_ATK1
    st(SPR_HEAD, 2, 5, Action::FaceTarget, S_HEAD_ATK3, 0, 0), // S_HEAD_ATK2
    st(SPR_HEAD, 32771, 5, Action::HeadAttack, S_HEAD_RUN1, 0, 0), // S_HEAD_ATK3
    st(SPR_HEAD, 4, 3, Action::None, S_HEAD_PAIN2, 0, 0), // S_HEAD_PAIN
    st(SPR_HEAD, 4, 3, Action::Pain, S_HEAD_PAIN3, 0, 0), // S_HEAD_PAIN2
    st(SPR_HEAD, 5, 6, Action::None, S_HEAD_RUN1, 0, 0), // S_HEAD_PAIN3
    st(SPR_HEAD, 6, 8, Action::None, S_HEAD_DIE2, 0, 0), // S_HEAD_DIE1
    st(SPR_HEAD, 7, 8, Action::Scream, S_HEAD_DIE3, 0, 0), // S_HEAD_DIE2
    st(SPR_HEAD, 8, 8, Action::None, S_HEAD_DIE4, 0, 0), // S_HEAD_DIE3
    st(SPR_HEAD, 9, 8, Action::None, S_HEAD_DIE5, 0, 0), // S_HEAD_DIE4
    st(SPR_HEAD, 10, 8, Action::Fall, S_HEAD_DIE6, 0, 0), // S_HEAD_DIE5
    st(SPR_HEAD, 11, -1, Action::None, S_NULL, 0, 0), // S_HEAD_DIE6
    st(SPR_HEAD, 11, 8, Action::None, S_HEAD_RAISE2, 0, 0), // S_HEAD_RAISE1
    st(SPR_HEAD, 10, 8, Action::None, S_HEAD_RAISE3, 0, 0), // S_HEAD_RAISE2
    st(SPR_HEAD, 9, 8, Action::None, S_HEAD_RAISE4, 0, 0), // S_HEAD_RAISE3
    st(SPR_HEAD, 8, 8, Action::None, S_HEAD_RAISE5, 0, 0), // S_HEAD_RAISE4
    st(SPR_HEAD, 7, 8, Action::None, S_HEAD_RAISE6, 0, 0), // S_HEAD_RAISE5
    st(SPR_HEAD, 6, 8, Action::None, S_HEAD_RUN1, 0, 0), // S_HEAD_RAISE6
    st(SPR_BAL7, 32768, 4, Action::None, S_BRBALL2, 0, 0), // S_BRBALL1
    st(SPR_BAL7, 32769, 4, Action::None, S_BRBALL1, 0, 0), // S_BRBALL2
    st(SPR_BAL7, 32770, 6, Action::None, S_BRBALLX2, 0, 0), // S_BRBALLX1
    st(SPR_BAL7, 32771, 6, Action::None, S_BRBALLX3, 0, 0), // S_BRBALLX2
    st(SPR_BAL7, 32772, 6, Action::None, S_NULL, 0, 0), // S_BRBALLX3
    st(SPR_BOSS, 0, 10, Action::Look, S_BOSS_STND2, 0, 0), // S_BOSS_STND
    st(SPR_BOSS, 1, 10, Action::Look, S_BOSS_STND, 0, 0), // S_BOSS_STND2
    st(SPR_BOSS, 0, 3, Action::Chase, S_BOSS_RUN2, 0, 0), // S_BOSS_RUN1
    st(SPR_BOSS, 0, 3, Action::Chase, S_BOSS_RUN3, 0, 0), // S_BOSS_RUN2
    st(SPR_BOSS, 1, 3, Action::Chase, S_BOSS_RUN4, 0, 0), // S_BOSS_RUN3
    st(SPR_BOSS, 1, 3, Action::Chase, S_BOSS_RUN5, 0, 0), // S_BOSS_RUN4
    st(SPR_BOSS, 2, 3, Action::Chase, S_BOSS_RUN6, 0, 0), // S_BOSS_RUN5
    st(SPR_BOSS, 2, 3, Action::Chase, S_BOSS_RUN7, 0, 0), // S_BOSS_RUN6
    st(SPR_BOSS, 3, 3, Action::Chase, S_BOSS_RUN8, 0, 0), // S_BOSS_RUN7
    st(SPR_BOSS, 3, 3, Action::Chase, S_BOSS_RUN1, 0, 0), // S_BOSS_RUN8
    st(SPR_BOSS, 4, 8, Action::FaceTarget, S_BOSS_ATK2, 0, 0), // S_BOSS_ATK1
    st(SPR_BOSS, 5, 8, Action::FaceTarget, S_BOSS_ATK3, 0, 0), // S_BOSS_ATK2
    st(SPR_BOSS, 6, 8, Action::BruisAttack, S_BOSS_RUN1, 0, 0), // S_BOSS_ATK3
    st(SPR_BOSS, 7, 2, Action::None, S_BOSS_PAIN2, 0, 0), // S_BOSS_PAIN
    st(SPR_BOSS, 7, 2, Action::Pain, S_BOSS_RUN1, 0, 0), // S_BOSS_PAIN2
    st(SPR_BOSS, 8, 8, Action::None, S_BOSS_DIE2, 0, 0), // S_BOSS_DIE1
    st(SPR_BOSS, 9, 8, Action::Scream, S_BOSS_DIE3, 0, 0), // S_BOSS_DIE2
    st(SPR_BOSS, 10, 8, Action::None, S_BOSS_DIE4, 0, 0), // S_BOSS_DIE3
    st(SPR_BOSS, 11, 8, Action::Fall, S_BOSS_DIE5, 0, 0), // S_BOSS_DIE4
    st(SPR_BOSS, 12, 8, Action::None, S_BOSS_DIE6, 0, 0), // S_BOSS_DIE5
    st(SPR_BOSS, 13, 8, Action::None, S_BOSS_DIE7, 0, 0), // S_BOSS_DIE6
    st(SPR_BOSS, 14, -1, Action::BossDeath, S_NULL, 0, 0), // S_BOSS_DIE7
    st(SPR_BOSS, 14, 8, Action::None, S_BOSS_RAISE2, 0, 0), // S_BOSS_RAISE1
    st(SPR_BOSS, 13, 8, Action::None, S_BOSS_RAISE3, 0, 0), // S_BOSS_RAISE2
    st(SPR_BOSS, 12, 8, Action::None, S_BOSS_RAISE4, 0, 0), // S_BOSS_RAISE3
    st(SPR_BOSS, 11, 8, Action::None, S_BOSS_RAISE5, 0, 0), // S_BOSS_RAISE4
    st(SPR_BOSS, 10, 8, Action::None, S_BOSS_RAISE6, 0, 0), // S_BOSS_RAISE5
    st(SPR_BOSS, 9, 8, Action::None, S_BOSS_RAISE7, 0, 0), // S_BOSS_RAISE6
    st(SPR_BOSS, 8, 8, Action::None, S_BOSS_RUN1, 0, 0), // S_BOSS_RAISE7
    st(SPR_BOS2, 0, 10, Action::Look, S_BOS2_STND2, 0, 0), // S_BOS2_STND
    st(SPR_BOS2, 1, 10, Action::Look, S_BOS2_STND, 0, 0), // S_BOS2_STND2
    st(SPR_BOS2, 0, 3, Action::Chase, S_BOS2_RUN2, 0, 0), // S_BOS2_RUN1
    st(SPR_BOS2, 0, 3, Action::Chase, S_BOS2_RUN3, 0, 0), // S_BOS2_RUN2
    st(SPR_BOS2, 1, 3, Action::Chase, S_BOS2_RUN4, 0, 0), // S_BOS2_RUN3
    st(SPR_BOS2, 1, 3, Action::Chase, S_BOS2_RUN5, 0, 0), // S_BOS2_RUN4
    st(SPR_BOS2, 2, 3, Action::Chase, S_BOS2_RUN6, 0, 0), // S_BOS2_RUN5
    st(SPR_BOS2, 2, 3, Action::Chase, S_BOS2_RUN7, 0, 0), // S_BOS2_RUN6
    st(SPR_BOS2, 3, 3, Action::Chase, S_BOS2_RUN8, 0, 0), // S_BOS2_RUN7
    st(SPR_BOS2, 3, 3, Action::Chase, S_BOS2_RUN1, 0, 0), // S_BOS2_RUN8
    st(SPR_BOS2, 4, 8, Action::FaceTarget, S_BOS2_ATK2, 0, 0), // S_BOS2_ATK1
    st(SPR_BOS2, 5, 8, Action::FaceTarget, S_BOS2_ATK3, 0, 0), // S_BOS2_ATK2
    st(SPR_BOS2, 6, 8, Action::BruisAttack, S_BOS2_RUN1, 0, 0), // S_BOS2_ATK3
    st(SPR_BOS2, 7, 2, Action::None, S_BOS2_PAIN2, 0, 0), // S_BOS2_PAIN
    st(SPR_BOS2, 7, 2, Action::Pain, S_BOS2_RUN1, 0, 0), // S_BOS2_PAIN2
    st(SPR_BOS2, 8, 8, Action::None, S_BOS2_DIE2, 0, 0), // S_BOS2_DIE1
    st(SPR_BOS2, 9, 8, Action::Scream, S_BOS2_DIE3, 0, 0), // S_BOS2_DIE2
    st(SPR_BOS2, 10, 8, Action::None, S_BOS2_DIE4, 0, 0), // S_BOS2_DIE3
    st(SPR_BOS2, 11, 8, Action::Fall, S_BOS2_DIE5, 0, 0), // S_BOS2_DIE4
    st(SPR_BOS2, 12, 8, Action::None, S_BOS2_DIE6, 0, 0), // S_BOS2_DIE5
    st(SPR_BOS2, 13, 8, Action::None, S_BOS2_DIE7, 0, 0), // S_BOS2_DIE6
    st(SPR_BOS2, 14, -1, Action::None, S_NULL, 0, 0), // S_BOS2_DIE7
    st(SPR_BOS2, 14, 8, Action::None, S_BOS2_RAISE2, 0, 0), // S_BOS2_RAISE1
    st(SPR_BOS2, 13, 8, Action::None, S_BOS2_RAISE3, 0, 0), // S_BOS2_RAISE2
    st(SPR_BOS2, 12, 8, Action::None, S_BOS2_RAISE4, 0, 0), // S_BOS2_RAISE3
    st(SPR_BOS2, 11, 8, Action::None, S_BOS2_RAISE5, 0, 0), // S_BOS2_RAISE4
    st(SPR_BOS2, 10, 8, Action::None, S_BOS2_RAISE6, 0, 0), // S_BOS2_RAISE5
    st(SPR_BOS2, 9, 8, Action::None, S_BOS2_RAISE7, 0, 0), // S_BOS2_RAISE6
    st(SPR_BOS2, 8, 8, Action::None, S_BOS2_RUN1, 0, 0), // S_BOS2_RAISE7
    st(SPR_SKUL, 32768, 10, Action::Look, S_SKULL_STND2, 0, 0), // S_SKULL_STND
    st(SPR_SKUL, 32769, 10, Action::Look, S_SKULL_STND, 0, 0), // S_SKULL_STND2
    st(SPR_SKUL, 32768, 6, Action::Chase, S_SKULL_RUN2, 0, 0), // S_SKULL_RUN1
    st(SPR_SKUL, 32769, 6, Action::Chase, S_SKULL_RUN1, 0, 0), // S_SKULL_RUN2
    st(SPR_SKUL, 32770, 10, Action::FaceTarget, S_SKULL_ATK2, 0, 0), // S_SKULL_ATK1
    st(SPR_SKUL, 32771, 4, Action::SkullAttack, S_SKULL_ATK3, 0, 0), // S_SKULL_ATK2
    st(SPR_SKUL, 32770, 4, Action::None, S_SKULL_ATK4, 0, 0), // S_SKULL_ATK3
    st(SPR_SKUL, 32771, 4, Action::None, S_SKULL_ATK3, 0, 0), // S_SKULL_ATK4
    st(SPR_SKUL, 32772, 3, Action::None, S_SKULL_PAIN2, 0, 0), // S_SKULL_PAIN
    st(SPR_SKUL, 32772, 3, Action::Pain, S_SKULL_RUN1, 0, 0), // S_SKULL_PAIN2
    st(SPR_SKUL, 32773, 6, Action::None, S_SKULL_DIE2, 0, 0), // S_SKULL_DIE1
    st(SPR_SKUL, 32774, 6, Action::Scream, S_SKULL_DIE3, 0, 0), // S_SKULL_DIE2
    st(SPR_SKUL, 32775, 6, Action::None, S_SKULL_DIE4, 0, 0), // S_SKULL_DIE3
    st(SPR_SKUL, 32776, 6, Action::Fall, S_SKULL_DIE5, 0, 0), // S_SKULL_DIE4
    st(SPR_SKUL, 9, 6, Action::None, S_SKULL_DIE6, 0, 0), // S_SKULL_DIE5
    st(SPR_SKUL, 10, 6, Action::None, S_NULL, 0, 0), // S_SKULL_DIE6
    st(SPR_SPID, 0, 10, Action::Look, S_SPID_STND2, 0, 0), // S_SPID_STND
    st(SPR_SPID, 1, 10, Action::Look, S_SPID_STND, 0, 0), // S_SPID_STND2
    st(SPR_SPID, 0, 3, Action::Metal, S_SPID_RUN2, 0, 0), // S_SPID_RUN1
    st(SPR_SPID, 0, 3, Action::Chase, S_SPID_RUN3, 0, 0), // S_SPID_RUN2
    st(SPR_SPID, 1, 3, Action::Chase, S_SPID_RUN4, 0, 0), // S_SPID_RUN3
    st(SPR_SPID, 1, 3, Action::Chase, S_SPID_RUN5, 0, 0), // S_SPID_RUN4
    st(SPR_SPID, 2, 3, Action::Metal, S_SPID_RUN6, 0, 0), // S_SPID_RUN5
    st(SPR_SPID, 2, 3, Action::Chase, S_SPID_RUN7, 0, 0), // S_SPID_RUN6
    st(SPR_SPID, 3, 3, Action::Chase, S_SPID_RUN8, 0, 0), // S_SPID_RUN7
    st(SPR_SPID, 3, 3, Action::Chase, S_SPID_RUN9, 0, 0), // S_SPID_RUN8
    st(SPR_SPID, 4, 3, Action::Metal, S_SPID_RUN10, 0, 0), // S_SPID_RUN9
    st(SPR_SPID, 4, 3, Action::Chase, S_SPID_RUN11, 0, 0), // S_SPID_RUN10
    st(SPR_SPID, 5, 3, Action::Chase, S_SPID_RUN12, 0, 0), // S_SPID_RUN11
    st(SPR_SPID, 5, 3, Action::Chase, S_SPID_RUN1, 0, 0), // S_SPID_RUN12
    st(SPR_SPID, 32768, 20, Action::FaceTarget, S_SPID_ATK2, 0, 0), // S_SPID_ATK1
    st(SPR_SPID, 32774, 4, Action::SPosAttack, S_SPID_ATK3, 0, 0), // S_SPID_ATK2
    st(SPR_SPID, 32775, 4, Action::SPosAttack, S_SPID_ATK4, 0, 0), // S_SPID_ATK3
    st(SPR_SPID, 32775, 1, Action::SpidRefire, S_SPID_ATK2, 0, 0), // S_SPID_ATK4
    st(SPR_SPID, 8, 3, Action::None, S_SPID_PAIN2, 0, 0), // S_SPID_PAIN
    st(SPR_SPID, 8, 3, Action::Pain, S_SPID_RUN1, 0, 0), // S_SPID_PAIN2
    st(SPR_SPID, 9, 20, Action::Scream, S_SPID_DIE2, 0, 0), // S_SPID_DIE1
    st(SPR_SPID, 10, 10, Action::Fall, S_SPID_DIE3, 0, 0), // S_SPID_DIE2
    st(SPR_SPID, 11, 10, Action::None, S_SPID_DIE4, 0, 0), // S_SPID_DIE3
    st(SPR_SPID, 12, 10, Action::None, S_SPID_DIE5, 0, 0), // S_SPID_DIE4
    st(SPR_SPID, 13, 10, Action::None, S_SPID_DIE6, 0, 0), // S_SPID_DIE5
    st(SPR_SPID, 14, 10, Action::None, S_SPID_DIE7, 0, 0), // S_SPID_DIE6
    st(SPR_SPID, 15, 10, Action::None, S_SPID_DIE8, 0, 0), // S_SPID_DIE7
    st(SPR_SPID, 16, 10, Action::None, S_SPID_DIE9, 0, 0), // S_SPID_DIE8
    st(SPR_SPID, 17, 10, Action::None, S_SPID_DIE10, 0, 0), // S_SPID_DIE9
    st(SPR_SPID, 18, 30, Action::None, S_SPID_DIE11, 0, 0), // S_SPID_DIE10
    st(SPR_SPID, 18, -1, Action::BossDeath, S_NULL, 0, 0), // S_SPID_DIE11
    st(SPR_BSPI, 0, 10, Action::Look, S_BSPI_STND2, 0, 0), // S_BSPI_STND
    st(SPR_BSPI, 1, 10, Action::Look, S_BSPI_STND, 0, 0), // S_BSPI_STND2
    st(SPR_BSPI, 0, 20, Action::None, S_BSPI_RUN1, 0, 0), // S_BSPI_SIGHT
    st(SPR_BSPI, 0, 3, Action::BabyMetal, S_BSPI_RUN2, 0, 0), // S_BSPI_RUN1
    st(SPR_BSPI, 0, 3, Action::Chase, S_BSPI_RUN3, 0, 0), // S_BSPI_RUN2
    st(SPR_BSPI, 1, 3, Action::Chase, S_BSPI_RUN4, 0, 0), // S_BSPI_RUN3
    st(SPR_BSPI, 1, 3, Action::Chase, S_BSPI_RUN5, 0, 0), // S_BSPI_RUN4
    st(SPR_BSPI, 2, 3, Action::Chase, S_BSPI_RUN6, 0, 0), // S_BSPI_RUN5
    st(SPR_BSPI, 2, 3, Action::Chase, S_BSPI_RUN7, 0, 0), // S_BSPI_RUN6
    st(SPR_BSPI, 3, 3, Action::BabyMetal, S_BSPI_RUN8, 0, 0), // S_BSPI_RUN7
    st(SPR_BSPI, 3, 3, Action::Chase, S_BSPI_RUN9, 0, 0), // S_BSPI_RUN8
    st(SPR_BSPI, 4, 3, Action::Chase, S_BSPI_RUN10, 0, 0), // S_BSPI_RUN9
    st(SPR_BSPI, 4, 3, Action::Chase, S_BSPI_RUN11, 0, 0), // S_BSPI_RUN10
    st(SPR_BSPI, 5, 3, Action::Chase, S_BSPI_RUN12, 0, 0), // S_BSPI_RUN11
    st(SPR_BSPI, 5, 3, Action::Chase, S_BSPI_RUN1, 0, 0), // S_BSPI_RUN12
    st(SPR_BSPI, 32768, 20, Action::FaceTarget, S_BSPI_ATK2, 0, 0), // S_BSPI_ATK1
    st(SPR_BSPI, 32774, 4, Action::BspiAttack, S_BSPI_ATK3, 0, 0), // S_BSPI_ATK2
    st(SPR_BSPI, 32775, 4, Action::None, S_BSPI_ATK4, 0, 0), // S_BSPI_ATK3
    st(SPR_BSPI, 32775, 1, Action::SpidRefire, S_BSPI_ATK2, 0, 0), // S_BSPI_ATK4
    st(SPR_BSPI, 8, 3, Action::None, S_BSPI_PAIN2, 0, 0), // S_BSPI_PAIN
    st(SPR_BSPI, 8, 3, Action::Pain, S_BSPI_RUN1, 0, 0), // S_BSPI_PAIN2
    st(SPR_BSPI, 9, 20, Action::Scream, S_BSPI_DIE2, 0, 0), // S_BSPI_DIE1
    st(SPR_BSPI, 10, 7, Action::Fall, S_BSPI_DIE3, 0, 0), // S_BSPI_DIE2
    st(SPR_BSPI, 11, 7, Action::None, S_BSPI_DIE4, 0, 0), // S_BSPI_DIE3
    st(SPR_BSPI, 12, 7, Action::None, S_BSPI_DIE5, 0, 0), // S_BSPI_DIE4
    st(SPR_BSPI, 13, 7, Action::None, S_BSPI_DIE6, 0, 0), // S_BSPI_DIE5
    st(SPR_BSPI, 14, 7, Action::None, S_BSPI_DIE7, 0, 0), // S_BSPI_DIE6
    st(SPR_BSPI, 15, -1, Action::BossDeath, S_NULL, 0, 0), // S_BSPI_DIE7
    st(SPR_BSPI, 15, 5, Action::None, S_BSPI_RAISE2, 0, 0), // S_BSPI_RAISE1
    st(SPR_BSPI, 14, 5, Action::None, S_BSPI_RAISE3, 0, 0), // S_BSPI_RAISE2
    st(SPR_BSPI, 13, 5, Action::None, S_BSPI_RAISE4, 0, 0), // S_BSPI_RAISE3
    st(SPR_BSPI, 12, 5, Action::None, S_BSPI_RAISE5, 0, 0), // S_BSPI_RAISE4
    st(SPR_BSPI, 11, 5, Action::None, S_BSPI_RAISE6, 0, 0), // S_BSPI_RAISE5
    st(SPR_BSPI, 10, 5, Action::None, S_BSPI_RAISE7, 0, 0), // S_BSPI_RAISE6
    st(SPR_BSPI, 9, 5, Action::None, S_BSPI_RUN1, 0, 0), // S_BSPI_RAISE7
    st(SPR_APLS, 32768, 5, Action::None, S_ARACH_PLAZ2, 0, 0), // S_ARACH_PLAZ
    st(SPR_APLS, 32769, 5, Action::None, S_ARACH_PLAZ, 0, 0), // S_ARACH_PLAZ2
    st(SPR_APBX, 32768, 5, Action::None, S_ARACH_PLEX2, 0, 0), // S_ARACH_PLEX
    st(SPR_APBX, 32769, 5, Action::None, S_ARACH_PLEX3, 0, 0), // S_ARACH_PLEX2
    st(SPR_APBX, 32770, 5, Action::None, S_ARACH_PLEX4, 0, 0), // S_ARACH_PLEX3
    st(SPR_APBX, 32771, 5, Action::None, S_ARACH_PLEX5, 0, 0), // S_ARACH_PLEX4
    st(SPR_APBX, 32772, 5, Action::None, S_NULL, 0, 0), // S_ARACH_PLEX5
    st(SPR_CYBR, 0, 10, Action::Look, S_CYBER_STND2, 0, 0), // S_CYBER_STND
    st(SPR_CYBR, 1, 10, Action::Look, S_CYBER_STND, 0, 0), // S_CYBER_STND2
    st(SPR_CYBR, 0, 3, Action::Hoof, S_CYBER_RUN2, 0, 0), // S_CYBER_RUN1
    st(SPR_CYBR, 0, 3, Action::Chase, S_CYBER_RUN3, 0, 0), // S_CYBER_RUN2
    st(SPR_CYBR, 1, 3, Action::Chase, S_CYBER_RUN4, 0, 0), // S_CYBER_RUN3
    st(SPR_CYBR, 1, 3, Action::Chase, S_CYBER_RUN5, 0, 0), // S_CYBER_RUN4
    st(SPR_CYBR, 2, 3, Action::Chase, S_CYBER_RUN6, 0, 0), // S_CYBER_RUN5
    st(SPR_CYBR, 2, 3, Action::Chase, S_CYBER_RUN7, 0, 0), // S_CYBER_RUN6
    st(SPR_CYBR, 3, 3, Action::Metal, S_CYBER_RUN8, 0, 0), // S_CYBER_RUN7
    st(SPR_CYBR, 3, 3, Action::Chase, S_CYBER_RUN1, 0, 0), // S_CYBER_RUN8
    st(SPR_CYBR, 4, 6, Action::FaceTarget, S_CYBER_ATK2, 0, 0), // S_CYBER_ATK1
    st(SPR_CYBR, 5, 12, Action::CyberAttack, S_CYBER_ATK3, 0, 0), // S_CYBER_ATK2
    st(SPR_CYBR, 4, 12, Action::FaceTarget, S_CYBER_ATK4, 0, 0), // S_CYBER_ATK3
    st(SPR_CYBR, 5, 12, Action::CyberAttack, S_CYBER_ATK5, 0, 0), // S_CYBER_ATK4
    st(SPR_CYBR, 4, 12, Action::FaceTarget, S_CYBER_ATK6, 0, 0), // S_CYBER_ATK5
    st(SPR_CYBR, 5, 12, Action::CyberAttack, S_CYBER_RUN1, 0, 0), // S_CYBER_ATK6
    st(SPR_CYBR, 6, 10, Action::Pain, S_CYBER_RUN1, 0, 0), // S_CYBER_PAIN
    st(SPR_CYBR, 7, 10, Action::None, S_CYBER_DIE2, 0, 0), // S_CYBER_DIE1
    st(SPR_CYBR, 8, 10, Action::Scream, S_CYBER_DIE3, 0, 0), // S_CYBER_DIE2
    st(SPR_CYBR, 9, 10, Action::None, S_CYBER_DIE4, 0, 0), // S_CYBER_DIE3
    st(SPR_CYBR, 10, 10, Action::None, S_CYBER_DIE5, 0, 0), // S_CYBER_DIE4
    st(SPR_CYBR, 11, 10, Action::None, S_CYBER_DIE6, 0, 0), // S_CYBER_DIE5
    st(SPR_CYBR, 12, 10, Action::Fall, S_CYBER_DIE7, 0, 0), // S_CYBER_DIE6
    st(SPR_CYBR, 13, 10, Action::None, S_CYBER_DIE8, 0, 0), // S_CYBER_DIE7
    st(SPR_CYBR, 14, 10, Action::None, S_CYBER_DIE9, 0, 0), // S_CYBER_DIE8
    st(SPR_CYBR, 15, 30, Action::None, S_CYBER_DIE10, 0, 0), // S_CYBER_DIE9
    st(SPR_CYBR, 15, -1, Action::BossDeath, S_NULL, 0, 0), // S_CYBER_DIE10
    st(SPR_PAIN, 0, 10, Action::Look, S_PAIN_STND, 0, 0), // S_PAIN_STND
    st(SPR_PAIN, 0, 3, Action::Chase, S_PAIN_RUN2, 0, 0), // S_PAIN_RUN1
    st(SPR_PAIN, 0, 3, Action::Chase, S_PAIN_RUN3, 0, 0), // S_PAIN_RUN2
    st(SPR_PAIN, 1, 3, Action::Chase, S_PAIN_RUN4, 0, 0), // S_PAIN_RUN3
    st(SPR_PAIN, 1, 3, Action::Chase, S_PAIN_RUN5, 0, 0), // S_PAIN_RUN4
    st(SPR_PAIN, 2, 3, Action::Chase, S_PAIN_RUN6, 0, 0), // S_PAIN_RUN5
    st(SPR_PAIN, 2, 3, Action::Chase, S_PAIN_RUN1, 0, 0), // S_PAIN_RUN6
    st(SPR_PAIN, 3, 5, Action::FaceTarget, S_PAIN_ATK2, 0, 0), // S_PAIN_ATK1
    st(SPR_PAIN, 4, 5, Action::FaceTarget, S_PAIN_ATK3, 0, 0), // S_PAIN_ATK2
    st(SPR_PAIN, 32773, 5, Action::FaceTarget, S_PAIN_ATK4, 0, 0), // S_PAIN_ATK3
    st(SPR_PAIN, 32773, 0, Action::PainAttack, S_PAIN_RUN1, 0, 0), // S_PAIN_ATK4
    st(SPR_PAIN, 6, 6, Action::None, S_PAIN_PAIN2, 0, 0), // S_PAIN_PAIN
    st(SPR_PAIN, 6, 6, Action::Pain, S_PAIN_RUN1, 0, 0), // S_PAIN_PAIN2
    st(SPR_PAIN, 32775, 8, Action::None, S_PAIN_DIE2, 0, 0), // S_PAIN_DIE1
    st(SPR_PAIN, 32776, 8, Action::Scream, S_PAIN_DIE3, 0, 0), // S_PAIN_DIE2
    st(SPR_PAIN, 32777, 8, Action::None, S_PAIN_DIE4, 0, 0), // S_PAIN_DIE3
    st(SPR_PAIN, 32778, 8, Action::None, S_PAIN_DIE5, 0, 0), // S_PAIN_DIE4
    st(SPR_PAIN, 32779, 8, Action::PainDie, S_PAIN_DIE6, 0, 0), // S_PAIN_DIE5
    st(SPR_PAIN, 32780, 8, Action::None, S_NULL, 0, 0), // S_PAIN_DIE6
    st(SPR_PAIN, 12, 8, Action::None, S_PAIN_RAISE2, 0, 0), // S_PAIN_RAISE1
    st(SPR_PAIN, 11, 8, Action::None, S_PAIN_RAISE3, 0, 0), // S_PAIN_RAISE2
    st(SPR_PAIN, 10, 8, Action::None, S_PAIN_RAISE4, 0, 0), // S_PAIN_RAISE3
    st(SPR_PAIN, 9, 8, Action::None, S_PAIN_RAISE5, 0, 0), // S_PAIN_RAISE4
    st(SPR_PAIN, 8, 8, Action::None, S_PAIN_RAISE6, 0, 0), // S_PAIN_RAISE5
    st(SPR_PAIN, 7, 8, Action::None, S_PAIN_RUN1, 0, 0), // S_PAIN_RAISE6
    st(SPR_SSWV, 0, 10, Action::Look, S_SSWV_STND2, 0, 0), // S_SSWV_STND
    st(SPR_SSWV, 1, 10, Action::Look, S_SSWV_STND, 0, 0), // S_SSWV_STND2
    st(SPR_SSWV, 0, 3, Action::Chase, S_SSWV_RUN2, 0, 0), // S_SSWV_RUN1
    st(SPR_SSWV, 0, 3, Action::Chase, S_SSWV_RUN3, 0, 0), // S_SSWV_RUN2
    st(SPR_SSWV, 1, 3, Action::Chase, S_SSWV_RUN4, 0, 0), // S_SSWV_RUN3
    st(SPR_SSWV, 1, 3, Action::Chase, S_SSWV_RUN5, 0, 0), // S_SSWV_RUN4
    st(SPR_SSWV, 2, 3, Action::Chase, S_SSWV_RUN6, 0, 0), // S_SSWV_RUN5
    st(SPR_SSWV, 2, 3, Action::Chase, S_SSWV_RUN7, 0, 0), // S_SSWV_RUN6
    st(SPR_SSWV, 3, 3, Action::Chase, S_SSWV_RUN8, 0, 0), // S_SSWV_RUN7
    st(SPR_SSWV, 3, 3, Action::Chase, S_SSWV_RUN1, 0, 0), // S_SSWV_RUN8
    st(SPR_SSWV, 4, 10, Action::FaceTarget, S_SSWV_ATK2, 0, 0), // S_SSWV_ATK1
    st(SPR_SSWV, 5, 10, Action::FaceTarget, S_SSWV_ATK3, 0, 0), // S_SSWV_ATK2
    st(SPR_SSWV, 32774, 4, Action::CPosAttack, S_SSWV_ATK4, 0, 0), // S_SSWV_ATK3
    st(SPR_SSWV, 5, 6, Action::FaceTarget, S_SSWV_ATK5, 0, 0), // S_SSWV_ATK4
    st(SPR_SSWV, 32774, 4, Action::CPosAttack, S_SSWV_ATK6, 0, 0), // S_SSWV_ATK5
    st(SPR_SSWV, 5, 1, Action::CPosRefire, S_SSWV_ATK2, 0, 0), // S_SSWV_ATK6
    st(SPR_SSWV, 7, 3, Action::None, S_SSWV_PAIN2, 0, 0), // S_SSWV_PAIN
    st(SPR_SSWV, 7, 3, Action::Pain, S_SSWV_RUN1, 0, 0), // S_SSWV_PAIN2
    st(SPR_SSWV, 8, 5, Action::None, S_SSWV_DIE2, 0, 0), // S_SSWV_DIE1
    st(SPR_SSWV, 9, 5, Action::Scream, S_SSWV_DIE3, 0, 0), // S_SSWV_DIE2
    st(SPR_SSWV, 10, 5, Action::Fall, S_SSWV_DIE4, 0, 0), // S_SSWV_DIE3
    st(SPR_SSWV, 11, 5, Action::None, S_SSWV_DIE5, 0, 0), // S_SSWV_DIE4
    st(SPR_SSWV, 12, -1, Action::None, S_NULL, 0, 0), // S_SSWV_DIE5
    st(SPR_SSWV, 13, 5, Action::None, S_SSWV_XDIE2, 0, 0), // S_SSWV_XDIE1
    st(SPR_SSWV, 14, 5, Action::XScream, S_SSWV_XDIE3, 0, 0), // S_SSWV_XDIE2
    st(SPR_SSWV, 15, 5, Action::Fall, S_SSWV_XDIE4, 0, 0), // S_SSWV_XDIE3
    st(SPR_SSWV, 16, 5, Action::None, S_SSWV_XDIE5, 0, 0), // S_SSWV_XDIE4
    st(SPR_SSWV, 17, 5, Action::None, S_SSWV_XDIE6, 0, 0), // S_SSWV_XDIE5
    st(SPR_SSWV, 18, 5, Action::None, S_SSWV_XDIE7, 0, 0), // S_SSWV_XDIE6
    st(SPR_SSWV, 19, 5, Action::None, S_SSWV_XDIE8, 0, 0), // S_SSWV_XDIE7
    st(SPR_SSWV, 20, 5, Action::None, S_SSWV_XDIE9, 0, 0), // S_SSWV_XDIE8
    st(SPR_SSWV, 21, -1, Action::None, S_NULL, 0, 0), // S_SSWV_XDIE9
    st(SPR_SSWV, 12, 5, Action::None, S_SSWV_RAISE2, 0, 0), // S_SSWV_RAISE1
    st(SPR_SSWV, 11, 5, Action::None, S_SSWV_RAISE3, 0, 0), // S_SSWV_RAISE2
    st(SPR_SSWV, 10, 5, Action::None, S_SSWV_RAISE4, 0, 0), // S_SSWV_RAISE3
    st(SPR_SSWV, 9, 5, Action::None, S_SSWV_RAISE5, 0, 0), // S_SSWV_RAISE4
    st(SPR_SSWV, 8, 5, Action::None, S_SSWV_RUN1, 0, 0), // S_SSWV_RAISE5
    st(SPR_KEEN, 0, -1, Action::None, S_KEENSTND, 0, 0), // S_KEENSTND
    st(SPR_KEEN, 0, 6, Action::None, S_COMMKEEN2, 0, 0), // S_COMMKEEN
    st(SPR_KEEN, 1, 6, Action::None, S_COMMKEEN3, 0, 0), // S_COMMKEEN2
    st(SPR_KEEN, 2, 6, Action::Scream, S_COMMKEEN4, 0, 0), // S_COMMKEEN3
    st(SPR_KEEN, 3, 6, Action::None, S_COMMKEEN5, 0, 0), // S_COMMKEEN4
    st(SPR_KEEN, 4, 6, Action::None, S_COMMKEEN6, 0, 0), // S_COMMKEEN5
    st(SPR_KEEN, 5, 6, Action::None, S_COMMKEEN7, 0, 0), // S_COMMKEEN6
    st(SPR_KEEN, 6, 6, Action::None, S_COMMKEEN8, 0, 0), // S_COMMKEEN7
    st(SPR_KEEN, 7, 6, Action::None, S_COMMKEEN9, 0, 0), // S_COMMKEEN8
    st(SPR_KEEN, 8, 6, Action::None, S_COMMKEEN10, 0, 0), // S_COMMKEEN9
    st(SPR_KEEN, 9, 6, Action::None, S_COMMKEEN11, 0, 0), // S_COMMKEEN10
    st(SPR_KEEN, 10, 6, Action::KeenDie, S_COMMKEEN12, 0, 0), // S_COMMKEEN11
    st(SPR_KEEN, 11, -1, Action::None, S_NULL, 0, 0), // S_COMMKEEN12
    st(SPR_KEEN, 12, 4, Action::None, S_KEENPAIN2, 0, 0), // S_KEENPAIN
    st(SPR_KEEN, 12, 8, Action::Pain, S_KEENSTND, 0, 0), // S_KEENPAIN2
    st(SPR_BBRN, 0, -1, Action::None, S_NULL, 0, 0), // S_BRAIN
    st(SPR_BBRN, 1, 36, Action::BrainPain, S_BRAIN, 0, 0), // S_BRAIN_PAIN
    st(SPR_BBRN, 0, 100, Action::BrainScream, S_BRAIN_DIE2, 0, 0), // S_BRAIN_DIE1
    st(SPR_BBRN, 0, 10, Action::None, S_BRAIN_DIE3, 0, 0), // S_BRAIN_DIE2
    st(SPR_BBRN, 0, 10, Action::None, S_BRAIN_DIE4, 0, 0), // S_BRAIN_DIE3
    st(SPR_BBRN, 0, -1, Action::BrainDie, S_NULL, 0, 0), // S_BRAIN_DIE4
    st(SPR_SSWV, 0, 10, Action::Look, S_BRAINEYE, 0, 0), // S_BRAINEYE
    st(SPR_SSWV, 0, 181, Action::BrainAwake, S_BRAINEYE1, 0, 0), // S_BRAINEYESEE
    st(SPR_SSWV, 0, 150, Action::BrainSpit, S_BRAINEYE1, 0, 0), // S_BRAINEYE1
    st(SPR_BOSF, 32768, 3, Action::SpawnSound, S_SPAWN2, 0, 0), // S_SPAWN1
    st(SPR_BOSF, 32769, 3, Action::SpawnFly, S_SPAWN3, 0, 0), // S_SPAWN2
    st(SPR_BOSF, 32770, 3, Action::SpawnFly, S_SPAWN4, 0, 0), // S_SPAWN3
    st(SPR_BOSF, 32771, 3, Action::SpawnFly, S_SPAWN1, 0, 0), // S_SPAWN4
    st(SPR_FIRE, 32768, 4, Action::Fire, S_SPAWNFIRE2, 0, 0), // S_SPAWNFIRE1
    st(SPR_FIRE, 32769, 4, Action::Fire, S_SPAWNFIRE3, 0, 0), // S_SPAWNFIRE2
    st(SPR_FIRE, 32770, 4, Action::Fire, S_SPAWNFIRE4, 0, 0), // S_SPAWNFIRE3
    st(SPR_FIRE, 32771, 4, Action::Fire, S_SPAWNFIRE5, 0, 0), // S_SPAWNFIRE4
    st(SPR_FIRE, 32772, 4, Action::Fire, S_SPAWNFIRE6, 0, 0), // S_SPAWNFIRE5
    st(SPR_FIRE, 32773, 4, Action::Fire, S_SPAWNFIRE7, 0, 0), // S_SPAWNFIRE6
    st(SPR_FIRE, 32774, 4, Action::Fire, S_SPAWNFIRE8, 0, 0), // S_SPAWNFIRE7
    st(SPR_FIRE, 32775, 4, Action::Fire, S_NULL, 0, 0), // S_SPAWNFIRE8
    st(SPR_MISL, 32769, 10, Action::None, S_BRAINEXPLODE2, 0, 0), // S_BRAINEXPLODE1
    st(SPR_MISL, 32770, 10, Action::None, S_BRAINEXPLODE3, 0, 0), // S_BRAINEXPLODE2
    st(SPR_MISL, 32771, 10, Action::BrainExplode, S_NULL, 0, 0), // S_BRAINEXPLODE3
    st(SPR_ARM1, 0, 6, Action::None, S_ARM1A, 0, 0), // S_ARM1
    st(SPR_ARM1, 32769, 7, Action::None, S_ARM1, 0, 0), // S_ARM1A
    st(SPR_ARM2, 0, 6, Action::None, S_ARM2A, 0, 0), // S_ARM2
    st(SPR_ARM2, 32769, 6, Action::None, S_ARM2, 0, 0), // S_ARM2A
    st(SPR_BAR1, 0, 6, Action::None, S_BAR2, 0, 0), // S_BAR1
    st(SPR_BAR1, 1, 6, Action::None, S_BAR1, 0, 0), // S_BAR2
    st(SPR_BEXP, 32768, 5, Action::None, S_BEXP2, 0, 0), // S_BEXP
    st(SPR_BEXP, 32769, 5, Action::Scream, S_BEXP3, 0, 0), // S_BEXP2
    st(SPR_BEXP, 32770, 5, Action::None, S_BEXP4, 0, 0), // S_BEXP3
    st(SPR_BEXP, 32771, 10, Action::Explode, S_BEXP5, 0, 0), // S_BEXP4
    st(SPR_BEXP, 32772, 10, Action::None, S_NULL, 0, 0), // S_BEXP5
    st(SPR_FCAN, 32768, 4, Action::None, S_BBAR2, 0, 0), // S_BBAR1
    st(SPR_FCAN, 32769, 4, Action::None, S_BBAR3, 0, 0), // S_BBAR2
    st(SPR_FCAN, 32770, 4, Action::None, S_BBAR1, 0, 0), // S_BBAR3
    st(SPR_BON1, 0, 6, Action::None, S_BON1A, 0, 0), // S_BON1
    st(SPR_BON1, 1, 6, Action::None, S_BON1B, 0, 0), // S_BON1A
    st(SPR_BON1, 2, 6, Action::None, S_BON1C, 0, 0), // S_BON1B
    st(SPR_BON1, 3, 6, Action::None, S_BON1D, 0, 0), // S_BON1C
    st(SPR_BON1, 2, 6, Action::None, S_BON1E, 0, 0), // S_BON1D
    st(SPR_BON1, 1, 6, Action::None, S_BON1, 0, 0), // S_BON1E
    st(SPR_BON2, 0, 6, Action::None, S_BON2A, 0, 0), // S_BON2
    st(SPR_BON2, 1, 6, Action::None, S_BON2B, 0, 0), // S_BON2A
    st(SPR_BON2, 2, 6, Action::None, S_BON2C, 0, 0), // S_BON2B
    st(SPR_BON2, 3, 6, Action::None, S_BON2D, 0, 0), // S_BON2C
    st(SPR_BON2, 2, 6, Action::None, S_BON2E, 0, 0), // S_BON2D
    st(SPR_BON2, 1, 6, Action::None, S_BON2, 0, 0), // S_BON2E
    st(SPR_BKEY, 0, 10, Action::None, S_BKEY2, 0, 0), // S_BKEY
    st(SPR_BKEY, 32769, 10, Action::None, S_BKEY, 0, 0), // S_BKEY2
    st(SPR_RKEY, 0, 10, Action::None, S_RKEY2, 0, 0), // S_RKEY
    st(SPR_RKEY, 32769, 10, Action::None, S_RKEY, 0, 0), // S_RKEY2
    st(SPR_YKEY, 0, 10, Action::None, S_YKEY2, 0, 0), // S_YKEY
    st(SPR_YKEY, 32769, 10, Action::None, S_YKEY, 0, 0), // S_YKEY2
    st(SPR_BSKU, 0, 10, Action::None, S_BSKULL2, 0, 0), // S_BSKULL
    st(SPR_BSKU, 32769, 10, Action::None, S_BSKULL, 0, 0), // S_BSKULL2
    st(SPR_RSKU, 0, 10, Action::None, S_RSKULL2, 0, 0), // S_RSKULL
    st(SPR_RSKU, 32769, 10, Action::None, S_RSKULL, 0, 0), // S_RSKULL2
    st(SPR_YSKU, 0, 10, Action::None, S_YSKULL2, 0, 0), // S_YSKULL
    st(SPR_YSKU, 32769, 10, Action::None, S_YSKULL, 0, 0), // S_YSKULL2
    st(SPR_STIM, 0, -1, Action::None, S_NULL, 0, 0), // S_STIM
    st(SPR_MEDI, 0, -1, Action::None, S_NULL, 0, 0), // S_MEDI
    st(SPR_SOUL, 32768, 6, Action::None, S_SOUL2, 0, 0), // S_SOUL
    st(SPR_SOUL, 32769, 6, Action::None, S_SOUL3, 0, 0), // S_SOUL2
    st(SPR_SOUL, 32770, 6, Action::None, S_SOUL4, 0, 0), // S_SOUL3
    st(SPR_SOUL, 32771, 6, Action::None, S_SOUL5, 0, 0), // S_SOUL4
    st(SPR_SOUL, 32770, 6, Action::None, S_SOUL6, 0, 0), // S_SOUL5
    st(SPR_SOUL, 32769, 6, Action::None, S_SOUL, 0, 0), // S_SOUL6
    st(SPR_PINV, 32768, 6, Action::None, S_PINV2, 0, 0), // S_PINV
    st(SPR_PINV, 32769, 6, Action::None, S_PINV3, 0, 0), // S_PINV2
    st(SPR_PINV, 32770, 6, Action::None, S_PINV4, 0, 0), // S_PINV3
    st(SPR_PINV, 32771, 6, Action::None, S_PINV, 0, 0), // S_PINV4
    st(SPR_PSTR, 32768, -1, Action::None, S_NULL, 0, 0), // S_PSTR
    st(SPR_PINS, 32768, 6, Action::None, S_PINS2, 0, 0), // S_PINS
    st(SPR_PINS, 32769, 6, Action::None, S_PINS3, 0, 0), // S_PINS2
    st(SPR_PINS, 32770, 6, Action::None, S_PINS4, 0, 0), // S_PINS3
    st(SPR_PINS, 32771, 6, Action::None, S_PINS, 0, 0), // S_PINS4
    st(SPR_MEGA, 32768, 6, Action::None, S_MEGA2, 0, 0), // S_MEGA
    st(SPR_MEGA, 32769, 6, Action::None, S_MEGA3, 0, 0), // S_MEGA2
    st(SPR_MEGA, 32770, 6, Action::None, S_MEGA4, 0, 0), // S_MEGA3
    st(SPR_MEGA, 32771, 6, Action::None, S_MEGA, 0, 0), // S_MEGA4
    st(SPR_SUIT, 32768, -1, Action::None, S_NULL, 0, 0), // S_SUIT
    st(SPR_PMAP, 32768, 6, Action::None, S_PMAP2, 0, 0), // S_PMAP
    st(SPR_PMAP, 32769, 6, Action::None, S_PMAP3, 0, 0), // S_PMAP2
    st(SPR_PMAP, 32770, 6, Action::None, S_PMAP4, 0, 0), // S_PMAP3
    st(SPR_PMAP, 32771, 6, Action::None, S_PMAP5, 0, 0), // S_PMAP4
    st(SPR_PMAP, 32770, 6, Action::None, S_PMAP6, 0, 0), // S_PMAP5
    st(SPR_PMAP, 32769, 6, Action::None, S_PMAP, 0, 0), // S_PMAP6
    st(SPR_PVIS, 32768, 6, Action::None, S_PVIS2, 0, 0), // S_PVIS
    st(SPR_PVIS, 1, 6, Action::None, S_PVIS, 0, 0), // S_PVIS2
    st(SPR_CLIP, 0, -1, Action::None, S_NULL, 0, 0), // S_CLIP
    st(SPR_AMMO, 0, -1, Action::None, S_NULL, 0, 0), // S_AMMO
    st(SPR_ROCK, 0, -1, Action::None, S_NULL, 0, 0), // S_ROCK
    st(SPR_BROK, 0, -1, Action::None, S_NULL, 0, 0), // S_BROK
    st(SPR_CELL, 0, -1, Action::None, S_NULL, 0, 0), // S_CELL
    st(SPR_CELP, 0, -1, Action::None, S_NULL, 0, 0), // S_CELP
    st(SPR_SHEL, 0, -1, Action::None, S_NULL, 0, 0), // S_SHEL
    st(SPR_SBOX, 0, -1, Action::None, S_NULL, 0, 0), // S_SBOX
    st(SPR_BPAK, 0, -1, Action::None, S_NULL, 0, 0), // S_BPAK
    st(SPR_BFUG, 0, -1, Action::None, S_NULL, 0, 0), // S_BFUG
    st(SPR_MGUN, 0, -1, Action::None, S_NULL, 0, 0), // S_MGUN
    st(SPR_CSAW, 0, -1, Action::None, S_NULL, 0, 0), // S_CSAW
    st(SPR_LAUN, 0, -1, Action::None, S_NULL, 0, 0), // S_LAUN
    st(SPR_PLAS, 0, -1, Action::None, S_NULL, 0, 0), // S_PLAS
    st(SPR_SHOT, 0, -1, Action::None, S_NULL, 0, 0), // S_SHOT
    st(SPR_SGN2, 0, -1, Action::None, S_NULL, 0, 0), // S_SHOT2
    st(SPR_COLU, 32768, -1, Action::None, S_NULL, 0, 0), // S_COLU
    st(SPR_SMT2, 0, -1, Action::None, S_NULL, 0, 0), // S_STALAG
    st(SPR_GOR1, 0, 10, Action::None, S_BLOODYTWITCH2, 0, 0), // S_BLOODYTWITCH
    st(SPR_GOR1, 1, 15, Action::None, S_BLOODYTWITCH3, 0, 0), // S_BLOODYTWITCH2
    st(SPR_GOR1, 2, 8, Action::None, S_BLOODYTWITCH4, 0, 0), // S_BLOODYTWITCH3
    st(SPR_GOR1, 1, 6, Action::None, S_BLOODYTWITCH, 0, 0), // S_BLOODYTWITCH4
    st(SPR_PLAY, 13, -1, Action::None, S_NULL, 0, 0), // S_DEADTORSO
    st(SPR_PLAY, 18, -1, Action::None, S_NULL, 0, 0), // S_DEADBOTTOM
    st(SPR_POL2, 0, -1, Action::None, S_NULL, 0, 0), // S_HEADSONSTICK
    st(SPR_POL5, 0, -1, Action::None, S_NULL, 0, 0), // S_GIBS
    st(SPR_POL4, 0, -1, Action::None, S_NULL, 0, 0), // S_HEADONASTICK
    st(SPR_POL3, 32768, 6, Action::None, S_HEADCANDLES2, 0, 0), // S_HEADCANDLES
    st(SPR_POL3, 32769, 6, Action::None, S_HEADCANDLES, 0, 0), // S_HEADCANDLES2
    st(SPR_POL1, 0, -1, Action::None, S_NULL, 0, 0), // S_DEADSTICK
    st(SPR_POL6, 0, 6, Action::None, S_LIVESTICK2, 0, 0), // S_LIVESTICK
    st(SPR_POL6, 1, 8, Action::None, S_LIVESTICK, 0, 0), // S_LIVESTICK2
    st(SPR_GOR2, 0, -1, Action::None, S_NULL, 0, 0), // S_MEAT2
    st(SPR_GOR3, 0, -1, Action::None, S_NULL, 0, 0), // S_MEAT3
    st(SPR_GOR4, 0, -1, Action::None, S_NULL, 0, 0), // S_MEAT4
    st(SPR_GOR5, 0, -1, Action::None, S_NULL, 0, 0), // S_MEAT5
    st(SPR_SMIT, 0, -1, Action::None, S_NULL, 0, 0), // S_STALAGTITE
    st(SPR_COL1, 0, -1, Action::None, S_NULL, 0, 0), // S_TALLGRNCOL
    st(SPR_COL2, 0, -1, Action::None, S_NULL, 0, 0), // S_SHRTGRNCOL
    st(SPR_COL3, 0, -1, Action::None, S_NULL, 0, 0), // S_TALLREDCOL
    st(SPR_COL4, 0, -1, Action::None, S_NULL, 0, 0), // S_SHRTREDCOL
    st(SPR_CAND, 32768, -1, Action::None, S_NULL, 0, 0), // S_CANDLESTIK
    st(SPR_CBRA, 32768, -1, Action::None, S_NULL, 0, 0), // S_CANDELABRA
    st(SPR_COL6, 0, -1, Action::None, S_NULL, 0, 0), // S_SKULLCOL
    st(SPR_TRE1, 0, -1, Action::None, S_NULL, 0, 0), // S_TORCHTREE
    st(SPR_TRE2, 0, -1, Action::None, S_NULL, 0, 0), // S_BIGTREE
    st(SPR_ELEC, 0, -1, Action::None, S_NULL, 0, 0), // S_TECHPILLAR
    st(SPR_CEYE, 32768, 6, Action::None, S_EVILEYE2, 0, 0), // S_EVILEYE
    st(SPR_CEYE, 32769, 6, Action::None, S_EVILEYE3, 0, 0), // S_EVILEYE2
    st(SPR_CEYE, 32770, 6, Action::None, S_EVILEYE4, 0, 0), // S_EVILEYE3
    st(SPR_CEYE, 32769, 6, Action::None, S_EVILEYE, 0, 0), // S_EVILEYE4
    st(SPR_FSKU, 32768, 6, Action::None, S_FLOATSKULL2, 0, 0), // S_FLOATSKULL
    st(SPR_FSKU, 32769, 6, Action::None, S_FLOATSKULL3, 0, 0), // S_FLOATSKULL2
    st(SPR_FSKU, 32770, 6, Action::None, S_FLOATSKULL, 0, 0), // S_FLOATSKULL3
    st(SPR_COL5, 0, 14, Action::None, S_HEARTCOL2, 0, 0), // S_HEARTCOL
    st(SPR_COL5, 1, 14, Action::None, S_HEARTCOL, 0, 0), // S_HEARTCOL2
    st(SPR_TBLU, 32768, 4, Action::None, S_BLUETORCH2, 0, 0), // S_BLUETORCH
    st(SPR_TBLU, 32769, 4, Action::None, S_BLUETORCH3, 0, 0), // S_BLUETORCH2
    st(SPR_TBLU, 32770, 4, Action::None, S_BLUETORCH4, 0, 0), // S_BLUETORCH3
    st(SPR_TBLU, 32771, 4, Action::None, S_BLUETORCH, 0, 0), // S_BLUETORCH4
    st(SPR_TGRN, 32768, 4, Action::None, S_GREENTORCH2, 0, 0), // S_GREENTORCH
    st(SPR_TGRN, 32769, 4, Action::None, S_GREENTORCH3, 0, 0), // S_GREENTORCH2
    st(SPR_TGRN, 32770, 4, Action::None, S_GREENTORCH4, 0, 0), // S_GREENTORCH3
    st(SPR_TGRN, 32771, 4, Action::None, S_GREENTORCH, 0, 0), // S_GREENTORCH4
    st(SPR_TRED, 32768, 4, Action::None, S_REDTORCH2, 0, 0), // S_REDTORCH
    st(SPR_TRED, 32769, 4, Action::None, S_REDTORCH3, 0, 0), // S_REDTORCH2
    st(SPR_TRED, 32770, 4, Action::None, S_REDTORCH4, 0, 0), // S_REDTORCH3
    st(SPR_TRED, 32771, 4, Action::None, S_REDTORCH, 0, 0), // S_REDTORCH4
    st(SPR_SMBT, 32768, 4, Action::None, S_BTORCHSHRT2, 0, 0), // S_BTORCHSHRT
    st(SPR_SMBT, 32769, 4, Action::None, S_BTORCHSHRT3, 0, 0), // S_BTORCHSHRT2
    st(SPR_SMBT, 32770, 4, Action::None, S_BTORCHSHRT4, 0, 0), // S_BTORCHSHRT3
    st(SPR_SMBT, 32771, 4, Action::None, S_BTORCHSHRT, 0, 0), // S_BTORCHSHRT4
    st(SPR_SMGT, 32768, 4, Action::None, S_GTORCHSHRT2, 0, 0), // S_GTORCHSHRT
    st(SPR_SMGT, 32769, 4, Action::None, S_GTORCHSHRT3, 0, 0), // S_GTORCHSHRT2
    st(SPR_SMGT, 32770, 4, Action::None, S_GTORCHSHRT4, 0, 0), // S_GTORCHSHRT3
    st(SPR_SMGT, 32771, 4, Action::None, S_GTORCHSHRT, 0, 0), // S_GTORCHSHRT4
    st(SPR_SMRT, 32768, 4, Action::None, S_RTORCHSHRT2, 0, 0), // S_RTORCHSHRT
    st(SPR_SMRT, 32769, 4, Action::None, S_RTORCHSHRT3, 0, 0), // S_RTORCHSHRT2
    st(SPR_SMRT, 32770, 4, Action::None, S_RTORCHSHRT4, 0, 0), // S_RTORCHSHRT3
    st(SPR_SMRT, 32771, 4, Action::None, S_RTORCHSHRT, 0, 0), // S_RTORCHSHRT4
    st(SPR_HDB1, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGNOGUTS
    st(SPR_HDB2, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGBNOBRAIN
    st(SPR_HDB3, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGTLOOKDN
    st(SPR_HDB4, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGTSKULL
    st(SPR_HDB5, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGTLOOKUP
    st(SPR_HDB6, 0, -1, Action::None, S_NULL, 0, 0), // S_HANGTNOBRAIN
    st(SPR_POB1, 0, -1, Action::None, S_NULL, 0, 0), // S_COLONGIBS
    st(SPR_POB2, 0, -1, Action::None, S_NULL, 0, 0), // S_SMALLPOOL
    st(SPR_BRS1, 0, -1, Action::None, S_NULL, 0, 0), // S_BRAINSTEM
    st(SPR_TLMP, 32768, 4, Action::None, S_TECHLAMP2, 0, 0), // S_TECHLAMP
    st(SPR_TLMP, 32769, 4, Action::None, S_TECHLAMP3, 0, 0), // S_TECHLAMP2
    st(SPR_TLMP, 32770, 4, Action::None, S_TECHLAMP4, 0, 0), // S_TECHLAMP3
    st(SPR_TLMP, 32771, 4, Action::None, S_TECHLAMP, 0, 0), // S_TECHLAMP4
    st(SPR_TLP2, 32768, 4, Action::None, S_TECH2LAMP2, 0, 0), // S_TECH2LAMP
    st(SPR_TLP2, 32769, 4, Action::None, S_TECH2LAMP3, 0, 0), // S_TECH2LAMP2
    st(SPR_TLP2, 32770, 4, Action::None, S_TECH2LAMP4, 0, 0), // S_TECH2LAMP3
    st(SPR_TLP2, 32771, 4, Action::None, S_TECH2LAMP, 0, 0), // S_TECH2LAMP4
];

/// `mobjinfo[NUMMOBJTYPES]`.
#[rustfmt::skip]
pub static MOBJINFO: [MobjInfo; NUMMOBJTYPES] = [
    // MT_PLAYER
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PLAY,
        spawnhealth: 100,
        seestate: S_PLAY_RUN1,
        seesound: sfx::SFX_NONE,
        reactiontime: 0,
        attacksound: sfx::SFX_NONE,
        painstate: S_PLAY_PAIN,
        painchance: 255,
        painsound: sfx::SFX_PLPAIN,
        meleestate: S_NULL,
        missilestate: S_PLAY_ATK1,
        deathstate: S_PLAY_DIE1,
        xdeathstate: S_PLAY_XDIE1,
        deathsound: sfx::SFX_PLDETH,
        speed: 0,
        radius: 1048576,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_POSSESSED
    MobjInfo {
        doomednum: 3004,
        spawnstate: S_POSS_STND,
        spawnhealth: 20,
        seestate: S_POSS_RUN1,
        seesound: sfx::SFX_POSIT1,
        reactiontime: 8,
        attacksound: sfx::SFX_PISTOL,
        painstate: S_POSS_PAIN,
        painchance: 200,
        painsound: sfx::SFX_POPAIN,
        meleestate: 0,
        missilestate: S_POSS_ATK1,
        deathstate: S_POSS_DIE1,
        xdeathstate: S_POSS_XDIE1,
        deathsound: sfx::SFX_PODTH1,
        speed: 8,
        radius: 1310720,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_POSS_RAISE1,
    },
    // MT_SHOTGUY
    MobjInfo {
        doomednum: 9,
        spawnstate: S_SPOS_STND,
        spawnhealth: 30,
        seestate: S_SPOS_RUN1,
        seesound: sfx::SFX_POSIT2,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_SPOS_PAIN,
        painchance: 170,
        painsound: sfx::SFX_POPAIN,
        meleestate: 0,
        missilestate: S_SPOS_ATK1,
        deathstate: S_SPOS_DIE1,
        xdeathstate: S_SPOS_XDIE1,
        deathsound: sfx::SFX_PODTH2,
        speed: 8,
        radius: 1310720,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SPOS_RAISE1,
    },
    // MT_VILE
    MobjInfo {
        doomednum: 64,
        spawnstate: S_VILE_STND,
        spawnhealth: 700,
        seestate: S_VILE_RUN1,
        seesound: sfx::SFX_VILSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_VILE_PAIN,
        painchance: 10,
        painsound: sfx::SFX_VIPAIN,
        meleestate: 0,
        missilestate: S_VILE_ATK1,
        deathstate: S_VILE_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_VILDTH,
        speed: 15,
        radius: 1310720,
        height: 3670016,
        mass: 500,
        damage: 0,
        activesound: sfx::SFX_VILACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_NULL,
    },
    // MT_FIRE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_FIRE1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_UNDEAD
    MobjInfo {
        doomednum: 66,
        spawnstate: S_SKEL_STND,
        spawnhealth: 300,
        seestate: S_SKEL_RUN1,
        seesound: sfx::SFX_SKESIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_SKEL_PAIN,
        painchance: 100,
        painsound: sfx::SFX_POPAIN,
        meleestate: S_SKEL_FIST1,
        missilestate: S_SKEL_MISS1,
        deathstate: S_SKEL_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_SKEDTH,
        speed: 10,
        radius: 1310720,
        height: 3670016,
        mass: 500,
        damage: 0,
        activesound: sfx::SFX_SKEACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SKEL_RAISE1,
    },
    // MT_TRACER
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TRACER,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_SKEATK,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_TRACEEXP1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BAREXP,
        speed: 655360,
        radius: 720896,
        height: 524288,
        mass: 100,
        damage: 10,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_SMOKE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SMOKE1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_FATSO
    MobjInfo {
        doomednum: 67,
        spawnstate: S_FATT_STND,
        spawnhealth: 600,
        seestate: S_FATT_RUN1,
        seesound: sfx::SFX_MANSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_FATT_PAIN,
        painchance: 80,
        painsound: sfx::SFX_MNPAIN,
        meleestate: 0,
        missilestate: S_FATT_ATK1,
        deathstate: S_FATT_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_MANDTH,
        speed: 8,
        radius: 3145728,
        height: 4194304,
        mass: 1000,
        damage: 0,
        activesound: sfx::SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_FATT_RAISE1,
    },
    // MT_FATSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_FATSHOT1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_FIRSHT,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_FATSHOTX1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 1310720,
        radius: 393216,
        height: 524288,
        mass: 100,
        damage: 8,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_CHAINGUY
    MobjInfo {
        doomednum: 65,
        spawnstate: S_CPOS_STND,
        spawnhealth: 70,
        seestate: S_CPOS_RUN1,
        seesound: sfx::SFX_POSIT2,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_CPOS_PAIN,
        painchance: 170,
        painsound: sfx::SFX_POPAIN,
        meleestate: 0,
        missilestate: S_CPOS_ATK1,
        deathstate: S_CPOS_DIE1,
        xdeathstate: S_CPOS_XDIE1,
        deathsound: sfx::SFX_PODTH2,
        speed: 8,
        radius: 1310720,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_CPOS_RAISE1,
    },
    // MT_TROOP
    MobjInfo {
        doomednum: 3001,
        spawnstate: S_TROO_STND,
        spawnhealth: 60,
        seestate: S_TROO_RUN1,
        seesound: sfx::SFX_BGSIT1,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_TROO_PAIN,
        painchance: 200,
        painsound: sfx::SFX_POPAIN,
        meleestate: S_TROO_ATK1,
        missilestate: S_TROO_ATK1,
        deathstate: S_TROO_DIE1,
        xdeathstate: S_TROO_XDIE1,
        deathsound: sfx::SFX_BGDTH1,
        speed: 8,
        radius: 1310720,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_BGACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_TROO_RAISE1,
    },
    // MT_SERGEANT
    MobjInfo {
        doomednum: 3002,
        spawnstate: S_SARG_STND,
        spawnhealth: 150,
        seestate: S_SARG_RUN1,
        seesound: sfx::SFX_SGTSIT,
        reactiontime: 8,
        attacksound: sfx::SFX_SGTATK,
        painstate: S_SARG_PAIN,
        painchance: 180,
        painsound: sfx::SFX_DMPAIN,
        meleestate: S_SARG_ATK1,
        missilestate: 0,
        deathstate: S_SARG_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_SGTDTH,
        speed: 10,
        radius: 1966080,
        height: 3670016,
        mass: 400,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SARG_RAISE1,
    },
    // MT_SHADOWS
    MobjInfo {
        doomednum: 58,
        spawnstate: S_SARG_STND,
        spawnhealth: 150,
        seestate: S_SARG_RUN1,
        seesound: sfx::SFX_SGTSIT,
        reactiontime: 8,
        attacksound: sfx::SFX_SGTATK,
        painstate: S_SARG_PAIN,
        painchance: 180,
        painsound: sfx::SFX_DMPAIN,
        meleestate: S_SARG_ATK1,
        missilestate: 0,
        deathstate: S_SARG_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_SGTDTH,
        speed: 10,
        radius: 1966080,
        height: 3670016,
        mass: 400,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_SHADOW | MF_COUNTKILL,
        raisestate: S_SARG_RAISE1,
    },
    // MT_HEAD
    MobjInfo {
        doomednum: 3005,
        spawnstate: S_HEAD_STND,
        spawnhealth: 400,
        seestate: S_HEAD_RUN1,
        seesound: sfx::SFX_CACSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_HEAD_PAIN,
        painchance: 128,
        painsound: sfx::SFX_DMPAIN,
        meleestate: 0,
        missilestate: S_HEAD_ATK1,
        deathstate: S_HEAD_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_CACDTH,
        speed: 8,
        radius: 2031616,
        height: 3670016,
        mass: 400,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL,
        raisestate: S_HEAD_RAISE1,
    },
    // MT_BRUISER
    MobjInfo {
        doomednum: 3003,
        spawnstate: S_BOSS_STND,
        spawnhealth: 1000,
        seestate: S_BOSS_RUN1,
        seesound: sfx::SFX_BRSSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_BOSS_PAIN,
        painchance: 50,
        painsound: sfx::SFX_DMPAIN,
        meleestate: S_BOSS_ATK1,
        missilestate: S_BOSS_ATK1,
        deathstate: S_BOSS_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BRSDTH,
        speed: 8,
        radius: 1572864,
        height: 4194304,
        mass: 1000,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BOSS_RAISE1,
    },
    // MT_BRUISERSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BRBALL1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_FIRSHT,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_BRBALLX1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 983040,
        radius: 393216,
        height: 524288,
        mass: 100,
        damage: 8,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_KNIGHT
    MobjInfo {
        doomednum: 69,
        spawnstate: S_BOS2_STND,
        spawnhealth: 500,
        seestate: S_BOS2_RUN1,
        seesound: sfx::SFX_KNTSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_BOS2_PAIN,
        painchance: 50,
        painsound: sfx::SFX_DMPAIN,
        meleestate: S_BOS2_ATK1,
        missilestate: S_BOS2_ATK1,
        deathstate: S_BOS2_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_KNTDTH,
        speed: 8,
        radius: 1572864,
        height: 4194304,
        mass: 1000,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BOS2_RAISE1,
    },
    // MT_SKULL
    MobjInfo {
        doomednum: 3006,
        spawnstate: S_SKULL_STND,
        spawnhealth: 100,
        seestate: S_SKULL_RUN1,
        seesound: 0,
        reactiontime: 8,
        attacksound: sfx::SFX_SKLATK,
        painstate: S_SKULL_PAIN,
        painchance: 256,
        painsound: sfx::SFX_DMPAIN,
        meleestate: 0,
        missilestate: S_SKULL_ATK1,
        deathstate: S_SKULL_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 8,
        radius: 1048576,
        height: 3670016,
        mass: 50,
        damage: 3,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_SPIDER
    MobjInfo {
        doomednum: 7,
        spawnstate: S_SPID_STND,
        spawnhealth: 3000,
        seestate: S_SPID_RUN1,
        seesound: sfx::SFX_SPISIT,
        reactiontime: 8,
        attacksound: sfx::SFX_SHOTGN,
        painstate: S_SPID_PAIN,
        painchance: 40,
        painsound: sfx::SFX_DMPAIN,
        meleestate: 0,
        missilestate: S_SPID_ATK1,
        deathstate: S_SPID_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_SPIDTH,
        speed: 12,
        radius: 8388608,
        height: 6553600,
        mass: 1000,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_NULL,
    },
    // MT_BABY
    MobjInfo {
        doomednum: 68,
        spawnstate: S_BSPI_STND,
        spawnhealth: 500,
        seestate: S_BSPI_SIGHT,
        seesound: sfx::SFX_BSPSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_BSPI_PAIN,
        painchance: 128,
        painsound: sfx::SFX_DMPAIN,
        meleestate: 0,
        missilestate: S_BSPI_ATK1,
        deathstate: S_BSPI_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BSPDTH,
        speed: 12,
        radius: 4194304,
        height: 4194304,
        mass: 600,
        damage: 0,
        activesound: sfx::SFX_BSPACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BSPI_RAISE1,
    },
    // MT_CYBORG
    MobjInfo {
        doomednum: 16,
        spawnstate: S_CYBER_STND,
        spawnhealth: 4000,
        seestate: S_CYBER_RUN1,
        seesound: sfx::SFX_CYBSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_CYBER_PAIN,
        painchance: 20,
        painsound: sfx::SFX_DMPAIN,
        meleestate: 0,
        missilestate: S_CYBER_ATK1,
        deathstate: S_CYBER_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_CYBDTH,
        speed: 16,
        radius: 2621440,
        height: 7208960,
        mass: 1000,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_NULL,
    },
    // MT_PAIN
    MobjInfo {
        doomednum: 71,
        spawnstate: S_PAIN_STND,
        spawnhealth: 400,
        seestate: S_PAIN_RUN1,
        seesound: sfx::SFX_PESIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_PAIN_PAIN,
        painchance: 128,
        painsound: sfx::SFX_PEPAIN,
        meleestate: 0,
        missilestate: S_PAIN_ATK1,
        deathstate: S_PAIN_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_PEDTH,
        speed: 8,
        radius: 2031616,
        height: 3670016,
        mass: 400,
        damage: 0,
        activesound: sfx::SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL,
        raisestate: S_PAIN_RAISE1,
    },
    // MT_WOLFSS
    MobjInfo {
        doomednum: 84,
        spawnstate: S_SSWV_STND,
        spawnhealth: 50,
        seestate: S_SSWV_RUN1,
        seesound: sfx::SFX_SSSIT,
        reactiontime: 8,
        attacksound: 0,
        painstate: S_SSWV_PAIN,
        painchance: 170,
        painsound: sfx::SFX_POPAIN,
        meleestate: 0,
        missilestate: S_SSWV_ATK1,
        deathstate: S_SSWV_DIE1,
        xdeathstate: S_SSWV_XDIE1,
        deathsound: sfx::SFX_SSDTH,
        speed: 8,
        radius: 1310720,
        height: 3670016,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SSWV_RAISE1,
    },
    // MT_KEEN
    MobjInfo {
        doomednum: 72,
        spawnstate: S_KEENSTND,
        spawnhealth: 100,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_KEENPAIN,
        painchance: 256,
        painsound: sfx::SFX_KEENPN,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_COMMKEEN,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_KEENDT,
        speed: 0,
        radius: 1048576,
        height: 4718592,
        mass: 10000000,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_NULL,
    },
    // MT_BOSSBRAIN
    MobjInfo {
        doomednum: 88,
        spawnstate: S_BRAIN,
        spawnhealth: 250,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_BRAIN_PAIN,
        painchance: 255,
        painsound: sfx::SFX_BOSPN,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_BRAIN_DIE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BOSDTH,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 10000000,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SHOOTABLE,
        raisestate: S_NULL,
    },
    // MT_BOSSSPIT
    MobjInfo {
        doomednum: 89,
        spawnstate: S_BRAINEYE,
        spawnhealth: 1000,
        seestate: S_BRAINEYESEE,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 2097152,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        raisestate: S_NULL,
    },
    // MT_BOSSTARGET
    MobjInfo {
        doomednum: 87,
        spawnstate: S_NULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 2097152,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        raisestate: S_NULL,
    },
    // MT_SPAWNSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SPAWN1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_BOSPIT,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 655360,
        radius: 393216,
        height: 2097152,
        mass: 100,
        damage: 3,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY | MF_NOCLIP,
        raisestate: S_NULL,
    },
    // MT_SPAWNFIRE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SPAWNFIRE1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_BARREL
    MobjInfo {
        doomednum: 2035,
        spawnstate: S_BAR1,
        spawnhealth: 20,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_BEXP,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BAREXP,
        speed: 0,
        radius: 655360,
        height: 2752512,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SHOOTABLE | MF_NOBLOOD,
        raisestate: S_NULL,
    },
    // MT_TROOPSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TBALL1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_FIRSHT,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_TBALLX1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 655360,
        radius: 393216,
        height: 524288,
        mass: 100,
        damage: 3,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_HEADSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_RBALL1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_FIRSHT,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_RBALLX1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 655360,
        radius: 393216,
        height: 524288,
        mass: 100,
        damage: 5,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_ROCKET
    MobjInfo {
        doomednum: -1,
        spawnstate: S_ROCKET,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_RLAUNC,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_EXPLODE1,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_BAREXP,
        speed: 1310720,
        radius: 720896,
        height: 524288,
        mass: 100,
        damage: 20,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_PLASMA
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PLASBALL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_PLASMA,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_PLASEXP,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 1638400,
        radius: 851968,
        height: 524288,
        mass: 100,
        damage: 5,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_BFG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BFGSHOT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: 0,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_BFGLAND,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_RXPLOD,
        speed: 1638400,
        radius: 851968,
        height: 524288,
        mass: 100,
        damage: 100,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_ARACHPLAZ
    MobjInfo {
        doomednum: -1,
        spawnstate: S_ARACH_PLAZ,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_PLASMA,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_ARACH_PLEX,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_FIRXPL,
        speed: 1638400,
        radius: 851968,
        height: 524288,
        mass: 100,
        damage: 5,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_PUFF
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PUFF1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_BLOOD
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BLOOD1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP,
        raisestate: S_NULL,
    },
    // MT_TFOG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TFOG,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_IFOG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_IFOG,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_TELEPORTMAN
    MobjInfo {
        doomednum: 14,
        spawnstate: S_NULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        raisestate: S_NULL,
    },
    // MT_EXTRABFG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BFGEXP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC0
    MobjInfo {
        doomednum: 2018,
        spawnstate: S_ARM1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC1
    MobjInfo {
        doomednum: 2019,
        spawnstate: S_ARM2,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC2
    MobjInfo {
        doomednum: 2014,
        spawnstate: S_BON1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MISC3
    MobjInfo {
        doomednum: 2015,
        spawnstate: S_BON2,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MISC4
    MobjInfo {
        doomednum: 5,
        spawnstate: S_BKEY,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC5
    MobjInfo {
        doomednum: 13,
        spawnstate: S_RKEY,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC6
    MobjInfo {
        doomednum: 6,
        spawnstate: S_YKEY,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC7
    MobjInfo {
        doomednum: 39,
        spawnstate: S_YSKULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC8
    MobjInfo {
        doomednum: 38,
        spawnstate: S_RSKULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC9
    MobjInfo {
        doomednum: 40,
        spawnstate: S_BSKULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        raisestate: S_NULL,
    },
    // MT_MISC10
    MobjInfo {
        doomednum: 2011,
        spawnstate: S_STIM,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC11
    MobjInfo {
        doomednum: 2012,
        spawnstate: S_MEDI,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC12
    MobjInfo {
        doomednum: 2013,
        spawnstate: S_SOUL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_INV
    MobjInfo {
        doomednum: 2022,
        spawnstate: S_PINV,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MISC13
    MobjInfo {
        doomednum: 2023,
        spawnstate: S_PSTR,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_INS
    MobjInfo {
        doomednum: 2024,
        spawnstate: S_PINS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MISC14
    MobjInfo {
        doomednum: 2025,
        spawnstate: S_SUIT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC15
    MobjInfo {
        doomednum: 2026,
        spawnstate: S_PMAP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MISC16
    MobjInfo {
        doomednum: 2045,
        spawnstate: S_PVIS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_MEGA
    MobjInfo {
        doomednum: 83,
        spawnstate: S_MEGA,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL | MF_COUNTITEM,
        raisestate: S_NULL,
    },
    // MT_CLIP
    MobjInfo {
        doomednum: 2007,
        spawnstate: S_CLIP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC17
    MobjInfo {
        doomednum: 2048,
        spawnstate: S_AMMO,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC18
    MobjInfo {
        doomednum: 2010,
        spawnstate: S_ROCK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC19
    MobjInfo {
        doomednum: 2046,
        spawnstate: S_BROK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC20
    MobjInfo {
        doomednum: 2047,
        spawnstate: S_CELL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC21
    MobjInfo {
        doomednum: 17,
        spawnstate: S_CELP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC22
    MobjInfo {
        doomednum: 2008,
        spawnstate: S_SHEL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC23
    MobjInfo {
        doomednum: 2049,
        spawnstate: S_SBOX,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC24
    MobjInfo {
        doomednum: 8,
        spawnstate: S_BPAK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC25
    MobjInfo {
        doomednum: 2006,
        spawnstate: S_BFUG,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_CHAINGUN
    MobjInfo {
        doomednum: 2002,
        spawnstate: S_MGUN,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC26
    MobjInfo {
        doomednum: 2005,
        spawnstate: S_CSAW,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC27
    MobjInfo {
        doomednum: 2003,
        spawnstate: S_LAUN,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC28
    MobjInfo {
        doomednum: 2004,
        spawnstate: S_PLAS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_SHOTGUN
    MobjInfo {
        doomednum: 2001,
        spawnstate: S_SHOT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_SUPERSHOTGUN
    MobjInfo {
        doomednum: 82,
        spawnstate: S_SHOT2,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPECIAL,
        raisestate: S_NULL,
    },
    // MT_MISC29
    MobjInfo {
        doomednum: 85,
        spawnstate: S_TECHLAMP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC30
    MobjInfo {
        doomednum: 86,
        spawnstate: S_TECH2LAMP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC31
    MobjInfo {
        doomednum: 2028,
        spawnstate: S_COLU,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC32
    MobjInfo {
        doomednum: 30,
        spawnstate: S_TALLGRNCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC33
    MobjInfo {
        doomednum: 31,
        spawnstate: S_SHRTGRNCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC34
    MobjInfo {
        doomednum: 32,
        spawnstate: S_TALLREDCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC35
    MobjInfo {
        doomednum: 33,
        spawnstate: S_SHRTREDCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC36
    MobjInfo {
        doomednum: 37,
        spawnstate: S_SKULLCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC37
    MobjInfo {
        doomednum: 36,
        spawnstate: S_HEARTCOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC38
    MobjInfo {
        doomednum: 41,
        spawnstate: S_EVILEYE,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC39
    MobjInfo {
        doomednum: 42,
        spawnstate: S_FLOATSKULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC40
    MobjInfo {
        doomednum: 43,
        spawnstate: S_TORCHTREE,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC41
    MobjInfo {
        doomednum: 44,
        spawnstate: S_BLUETORCH,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC42
    MobjInfo {
        doomednum: 45,
        spawnstate: S_GREENTORCH,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC43
    MobjInfo {
        doomednum: 46,
        spawnstate: S_REDTORCH,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC44
    MobjInfo {
        doomednum: 55,
        spawnstate: S_BTORCHSHRT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC45
    MobjInfo {
        doomednum: 56,
        spawnstate: S_GTORCHSHRT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC46
    MobjInfo {
        doomednum: 57,
        spawnstate: S_RTORCHSHRT,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC47
    MobjInfo {
        doomednum: 47,
        spawnstate: S_STALAGTITE,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC48
    MobjInfo {
        doomednum: 48,
        spawnstate: S_TECHPILLAR,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC49
    MobjInfo {
        doomednum: 34,
        spawnstate: S_CANDLESTIK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC50
    MobjInfo {
        doomednum: 35,
        spawnstate: S_CANDELABRA,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC51
    MobjInfo {
        doomednum: 49,
        spawnstate: S_BLOODYTWITCH,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4456448,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC52
    MobjInfo {
        doomednum: 50,
        spawnstate: S_MEAT2,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 5505024,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC53
    MobjInfo {
        doomednum: 51,
        spawnstate: S_MEAT3,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 5505024,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC54
    MobjInfo {
        doomednum: 52,
        spawnstate: S_MEAT4,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4456448,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC55
    MobjInfo {
        doomednum: 53,
        spawnstate: S_MEAT5,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 3407872,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC56
    MobjInfo {
        doomednum: 59,
        spawnstate: S_MEAT2,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 5505024,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC57
    MobjInfo {
        doomednum: 60,
        spawnstate: S_MEAT4,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 4456448,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC58
    MobjInfo {
        doomednum: 61,
        spawnstate: S_MEAT3,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 3407872,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC59
    MobjInfo {
        doomednum: 62,
        spawnstate: S_MEAT5,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 3407872,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC60
    MobjInfo {
        doomednum: 63,
        spawnstate: S_BLOODYTWITCH,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 4456448,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC61
    MobjInfo {
        doomednum: 22,
        spawnstate: S_HEAD_DIE6,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC62
    MobjInfo {
        doomednum: 15,
        spawnstate: S_PLAY_DIE7,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC63
    MobjInfo {
        doomednum: 18,
        spawnstate: S_POSS_DIE5,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC64
    MobjInfo {
        doomednum: 21,
        spawnstate: S_SARG_DIE6,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC65
    MobjInfo {
        doomednum: 23,
        spawnstate: S_SKULL_DIE6,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC66
    MobjInfo {
        doomednum: 20,
        spawnstate: S_TROO_DIE5,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC67
    MobjInfo {
        doomednum: 19,
        spawnstate: S_SPOS_DIE5,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC68
    MobjInfo {
        doomednum: 10,
        spawnstate: S_PLAY_XDIE9,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC69
    MobjInfo {
        doomednum: 12,
        spawnstate: S_PLAY_XDIE9,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC70
    MobjInfo {
        doomednum: 28,
        spawnstate: S_HEADSONSTICK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC71
    MobjInfo {
        doomednum: 24,
        spawnstate: S_GIBS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: 0,
        raisestate: S_NULL,
    },
    // MT_MISC72
    MobjInfo {
        doomednum: 27,
        spawnstate: S_HEADONASTICK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC73
    MobjInfo {
        doomednum: 29,
        spawnstate: S_HEADCANDLES,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC74
    MobjInfo {
        doomednum: 25,
        spawnstate: S_DEADSTICK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC75
    MobjInfo {
        doomednum: 26,
        spawnstate: S_LIVESTICK,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC76
    MobjInfo {
        doomednum: 54,
        spawnstate: S_BIGTREE,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 2097152,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC77
    MobjInfo {
        doomednum: 70,
        spawnstate: S_BBAR1,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID,
        raisestate: S_NULL,
    },
    // MT_MISC78
    MobjInfo {
        doomednum: 73,
        spawnstate: S_HANGNOGUTS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 5767168,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC79
    MobjInfo {
        doomednum: 74,
        spawnstate: S_HANGBNOBRAIN,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 5767168,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC80
    MobjInfo {
        doomednum: 75,
        spawnstate: S_HANGTLOOKDN,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4194304,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC81
    MobjInfo {
        doomednum: 76,
        spawnstate: S_HANGTSKULL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4194304,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC82
    MobjInfo {
        doomednum: 77,
        spawnstate: S_HANGTLOOKUP,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4194304,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC83
    MobjInfo {
        doomednum: 78,
        spawnstate: S_HANGTNOBRAIN,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1048576,
        height: 4194304,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        raisestate: S_NULL,
    },
    // MT_MISC84
    MobjInfo {
        doomednum: 79,
        spawnstate: S_COLONGIBS,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP,
        raisestate: S_NULL,
    },
    // MT_MISC85
    MobjInfo {
        doomednum: 80,
        spawnstate: S_SMALLPOOL,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP,
        raisestate: S_NULL,
    },
    // MT_MISC86
    MobjInfo {
        doomednum: 81,
        spawnstate: S_BRAINSTEM,
        spawnhealth: 1000,
        seestate: S_NULL,
        seesound: sfx::SFX_NONE,
        reactiontime: 8,
        attacksound: sfx::SFX_NONE,
        painstate: S_NULL,
        painchance: 0,
        painsound: sfx::SFX_NONE,
        meleestate: S_NULL,
        missilestate: S_NULL,
        deathstate: S_NULL,
        xdeathstate: S_NULL,
        deathsound: sfx::SFX_NONE,
        speed: 0,
        radius: 1310720,
        height: 1048576,
        mass: 100,
        damage: 0,
        activesound: sfx::SFX_NONE,
        flags: MF_NOBLOCKMAP,
        raisestate: S_NULL,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(NUMSTATES, 967);
        assert_eq!(NUMMOBJTYPES, 137);
        assert_eq!(NUMSPRITES, 138);
        assert_eq!(STATES.len(), NUMSTATES);
        assert_eq!(MOBJINFO.len(), NUMMOBJTYPES);
    }

    #[test]
    fn spot_values() {
        // {SPR_PLAY,0,-1,{NULL},S_NULL,0,0},	// S_PLAY
        let s = STATES[S_PLAY as usize];
        assert_eq!(s.sprite, SPR_PLAY);
        assert_eq!((s.frame, s.tics, s.nextstate), (0, -1, S_NULL));
        assert_eq!(s.action, Action::None);
        // {SPR_PISG,0,1,{A_WeaponReady},S_PISTOL,0,0},// S_PISTOL
        let s = STATES[S_PISTOL as usize];
        assert_eq!(s.sprite, SPR_PISG);
        assert_eq!((s.frame, s.tics, s.nextstate), (0, 1, S_PISTOL));
        assert_eq!(s.action, Action::WeaponReady);
        // {SPR_TLMP,32768,4,{NULL},S_TECHLAMP2,0,0},	// S_TECHLAMP
        let s = STATES[S_TECHLAMP as usize];
        assert_eq!((s.sprite, s.frame, s.tics), (SPR_TLMP, 32768, 4));
        assert_eq!(s.nextstate, S_TECHLAMP2);
        assert_eq!(STATES[S_BRAINSTEM as usize].sprite, SPR_BRS1);
        assert_eq!(SPRNAMES[SPR_TROO as usize], "TROO");
        assert_eq!(SPRNAMES[SPR_TLP2 as usize], "TLP2");

        let m = MOBJINFO[MT_POSSESSED as usize];
        assert_eq!(m.doomednum, 3004);
        assert_eq!((m.radius, m.height, m.speed), (20 * 65536, 56 * 65536, 8));
        assert_eq!(m.flags, 2 | 4 | 0x400000);
        assert_eq!(m.spawnstate, S_POSS_STND);
        assert_eq!(m.attacksound, crate::sounds::SFX_PISTOL);
        assert_eq!(m.meleestate, 0);
        assert_eq!(m.raisestate, S_POSS_RAISE1);
        let p = MOBJINFO[MT_PLAYER as usize];
        assert_eq!(p.doomednum, -1);
        assert_eq!(p.flags, MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP | MF_NOTDMATCH);
        assert_eq!(MF_TRANSLATION, 0xc000000);
        assert_eq!(MF_TRANSSHIFT, 26);
    }
}
