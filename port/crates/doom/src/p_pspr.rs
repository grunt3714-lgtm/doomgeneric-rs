//! `p_pspr.c`: the player weapon psprites — `P_SetPsprite`, `P_CalcSwing`,
//! `P_BringUpWeapon`, `P_CheckAmmo`, `P_FireWeapon`, `P_DropWeapon`, the
//! `A_*` weapon actions and `P_SetupPsprites` / `P_MovePsprites`.
//!
//! The C stores `state_t*` in `psp->state`; the port stores the state index
//! (`None` for NULL) in [`PspDef::state`]. `P_SetPsprite`'s inner loop calls
//! the state's `acp2` action with an explicit psprite position, so the action
//! bodies in this module take `(player, pos)`.

use crate::engine::Engine;
use crate::game::{PST_DEAD, BT_ATTACK};
use crate::info::{
    self, Action, AM_CLIP, AM_CELL, AM_MISL, AM_SHELL, MISSILERANGE, MOBJINFO, NUMAMMO, NUMPSPRITES,
    PS_FLASH, PS_WEAPON, S_CHAIN1, S_NULL, S_PLAY, S_PLAY_ATK1, S_PLAY_ATK2, STATES,
    WEAPONINFO, WP_BFG, WP_CHAINSAW, WP_CHAINGUN, WP_FIST, WP_MISSILE, WP_NOCHANGE, WP_PLASMA,
    WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN,
};
use crate::m_fixed::fixed_mul;
use crate::p_inter::DEH_BFG_CELLS_PER_SHOT;
use crate::p_mobj::MELEERANGE;
use crate::p_setup::FRACUNIT;
use crate::tables_math::{
    finecosine, finesine, point_to_angle2, ANG90, ANG180, ANGLETOFINESHIFT, FINEANGLES, FINEMASK,
};

/// `LOWERSPEED` / `RAISESPEED` (p_pspr.c).
pub const LOWERSPEED: i32 = 6 * FRACUNIT;
pub const RAISESPEED: i32 = 6 * FRACUNIT;
/// `WEAPONBOTTOM` / `WEAPONTOP` (p_pspr.c).
pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;

impl Engine {
    // ---- P_SetPsprite ----

    /// `P_SetPsprite` (p_pspr.c). `state` is `None` for the C's `NULL`.
    pub fn p_set_psprite(&mut self, pos: usize, state: Option<u16>) {
        let p = self.consoleplayer as usize;
        let pu = p as u32;
        let mut state = state;
        loop {
            if state.is_none() {
                // C P_SetPsprite (p_pspr.c:60): `if (!stnum) { psp->state =
                // NULL; break; }` — the tics field is NOT touched here.
                self.players[p].psprites[pos].state = None;
                return;
            }
            let st = &STATES[state.unwrap() as usize];
            self.players[p].psprites[pos].state = state;
            self.players[p].psprites[pos].tics = st.tics;
            // `P_SetPsprite` (p_pspr.c:66-70): a state with `misc1` set carries an
            // explicit psprite coordinate (`misc1`/`misc2` << FRACBITS into sx/sy).
            // Shift through i64 like p_setup::fx so the sign-extend-then-shift can
            // never trip a debug overflow check; the result fits i32 for the
            // short-range values the INFO lump stores here.
            if st.misc1 != 0 {
                self.players[p].psprites[pos].sx =
                    ((st.misc1 as i64) << crate::p_setup::FRACBITS) as i32;
                self.players[p].psprites[pos].sy =
                    ((st.misc2 as i64) << crate::p_setup::FRACBITS) as i32;
            }
            if st.action != Action::NULL {
                self.p_do_psprite_action(pu, st.action);
            }
            state = if st.nextstate == S_NULL {
                None
            } else {
                Some(st.nextstate)
            };
            if self.players[p].psprites[pos].tics != 0 {
                return;
            }
        }
    }

    /// The `acp2` half of `state_t.action`, dispatched from [`p_set_psprite`].
    pub fn p_do_psprite_action(&mut self, p: u32, action: Action) {
        match action {
            Action::A_Lower => self.a_lower(p),
            Action::A_Raise => self.a_raise(p),
            Action::A_GunFlash => self.a_gun_flash(p),
            Action::A_WeaponReady => self.a_weapon_ready(p),
            Action::A_ReFire => self.a_re_fire(p),
            Action::A_CheckReload => self.a_check_reload(p),
            // Weapon-fire actions ride PSprite states (the atkstate chain
            // P_FireWeapon sets), so they must dispatch here too -- the mobj
            // dispatcher in p_enemy.rs never sees them. Before this, every
            // fire action fell into `_ => {}` and the port could not fire.
            Action::A_Punch => self.a_punch(p),
            Action::A_Saw => self.a_saw(p),
            Action::A_FirePistol => self.a_fire_pistol(p),
            Action::A_FireShotgun => self.a_fire_shotgun(p),
            Action::A_FireShotgun2 => self.a_fire_shotgun2(p),
            Action::A_FireCGun => self.a_fire_cgun(p),
            Action::A_FireMissile => self.a_fire_missile(p),
            Action::A_FirePlasma => self.a_fire_plasma(p),
            Action::A_FireBFG => self.a_fire_bfg(p),
            Action::A_BFGsound => self.a_bfg_sound(p),
            Action::A_OpenShotgun2 => self.a_open_shotgun2(p),
            Action::A_LoadShotgun2 => self.a_load_shotgun2(p),
            Action::A_CloseShotgun2 => self.a_close_shotgun2(p),
            Action::A_Light0 => self.a_light(p, 0),
            Action::A_Light1 => self.a_light(p, 1),
            Action::A_Light2 => self.a_light(p, 2),
            _ => {}
        }
    }

    // ---- P_CalcSwing ----

    /// `P_CalcSwing` (p_pspr.c).
    pub fn p_calc_swing(&mut self) {
        let mut swing = self.players[self.consoleplayer as usize].bob;
        if swing < 0 {
            swing = -swing;
        }
        swing *= 3;
        let angle = (FINEANGLES / 70 * self.leveltime) & FINEMASK;
        self.swingx = fixed_mul(swing, finesine(angle));
        let angle = (angle + FINEANGLES / 2) & FINEMASK;
        self.swingy = -fixed_mul(self.swingx, finesine(angle));
    }

    // ---- P_BringUpWeapon ----

    /// `P_BringUpWeapon` (p_pspr.c).
    pub fn p_bring_up_weapon(&mut self, player: u32) {
        let p = player as usize;
        if self.players[p].readyweapon == WP_CHAINSAW {
            let mo = self.players[p].mo.unwrap() as i32;
            self.s_start_sound(mo, info::sfx_sawup);
        }
        self.players[p].pendingweapon = info::WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].upstate);
        self.p_set_psprite(PS_WEAPON, state);
    }

    // ---- P_CheckAmmo ----

    /// `P_CheckAmmo` (p_pspr.c:152). Returns true if there is enough ammo to
    /// fire; if not, picks the next weapon (sets `pendingweapon`) and lowers
    /// the current weapon, returning false.
    pub fn p_check_ammo(&mut self, player: u32) -> bool {
        let p = player as usize;
        let ammo = WEAPONINFO[self.players[p].readyweapon as usize].ammo;
        // Minimal amount for one shot varies by weapon.
        let count = if self.players[p].readyweapon == WP_BFG {
            DEH_BFG_CELLS_PER_SHOT
        } else if self.players[p].readyweapon == WP_SUPERSHOTGUN {
            2 // Double barrel.
        } else {
            1 // Regular.
        };
        // Some weapons need no ammunition anyway; return if current amount is
        // sufficient. (The || short-circuits so AM_NOAMMO, which is outside
        // the ammo array bounds, is never indexed.)
        if ammo == info::AM_NOAMMO || self.players[p].ammo[ammo as usize] >= count {
            return true;
        }
        // Out of ammo: pick a weapon to change to (preference order per ref).
        // The ref's `do { ... } while (pendingweapon == wp_nochange)` runs
        // exactly once: every branch assigns a concrete weapon, so the
        // wp_nochange retest is never true.
        loop {
            if self.players[p].weaponowned[WP_PLASMA as usize] != 0
                && self.players[p].ammo[AM_CELL as usize] != 0
                && self.gamemode != crate::stubs::MODE_SHAREWARE
            {
                self.players[p].pendingweapon = WP_PLASMA;
            } else if self.players[p].weaponowned[WP_SUPERSHOTGUN as usize] != 0
                && self.players[p].ammo[AM_SHELL as usize] > 2
                && self.gamemode == crate::stubs::MODE_COMMERCIAL
            {
                self.players[p].pendingweapon = WP_SUPERSHOTGUN;
            } else if self.players[p].weaponowned[WP_CHAINGUN as usize] != 0
                && self.players[p].ammo[AM_CLIP as usize] != 0
            {
                self.players[p].pendingweapon = WP_CHAINGUN;
            } else if self.players[p].weaponowned[WP_SHOTGUN as usize] != 0
                && self.players[p].ammo[AM_SHELL as usize] != 0
            {
                self.players[p].pendingweapon = WP_SHOTGUN;
            } else if self.players[p].ammo[AM_CLIP as usize] != 0 {
                self.players[p].pendingweapon = WP_PISTOL;
            } else if self.players[p].weaponowned[WP_CHAINSAW as usize] != 0 {
                self.players[p].pendingweapon = WP_CHAINSAW;
            } else if self.players[p].weaponowned[WP_MISSILE as usize] != 0
                && self.players[p].ammo[AM_MISL as usize] != 0
            {
                self.players[p].pendingweapon = WP_MISSILE;
            } else if self.players[p].weaponowned[WP_BFG as usize] != 0
                && self.players[p].ammo[AM_CELL as usize] > 40
                && self.gamemode != crate::stubs::MODE_SHAREWARE
            {
                self.players[p].pendingweapon = WP_BFG;
            } else {
                // If everything fails.
                self.players[p].pendingweapon = WP_FIST;
            }
            if self.players[p].pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        // Now set the appropriate weapon overlay.
        let downstate = Some(WEAPONINFO[self.players[p].readyweapon as usize].downstate);
        self.p_set_psprite(PS_WEAPON, downstate);
        false
    }

    // ---- P_FireWeapon / P_DropWeapon ----

    /// `P_FireWeapon` (p_pspr.c:237).
    pub fn p_fire_weapon(&mut self, player: u32) {
        if !self.p_check_ammo(player) {
            return;
        }
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let atkstate = WEAPONINFO[self.players[p].readyweapon as usize].atkstate;
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        self.p_set_psprite(PS_WEAPON, Some(atkstate));
        self.p_noise_alert(mo, mo);
    }

    /// `P_DropWeapon` (p_pspr.c).
    pub fn p_drop_weapon(&mut self, player: u32) {
        let p = player as usize;
        let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].downstate);
        self.p_set_psprite(PS_WEAPON, state);
    }

    /// `DecreaseAmmo` (p_pspr.c), inlined as a method.
    fn decrease_ammo(&mut self, player: u32, ammonum: i32, amount: i32) {
        let p = player as usize;
        if ammonum >= NUMAMMO as i32 {
            // overflow into maxammo (chain ammo)
            self.players[p].maxammo[(ammonum - NUMAMMO as i32) as usize] -= amount;
        }
        self.players[p].ammo[ammonum as usize] -= amount;
        if self.players[p].ammo[ammonum as usize] < 0 {
            self.players[p].ammo[ammonum as usize] = 0;
        }
    }

    // ---- A_WeaponReady and friends ----

    /// `A_WeaponReady` (p_pspr.c).
    pub fn a_weapon_ready(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let st = self.thinkers[mo as usize].state;
        if st == S_PLAY_ATK1 as i32 || st == S_PLAY_ATK2 as i32 {
            self.p_set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW
            && self.players[p].psprites[PS_WEAPON].state == Some(info::S_SAW)
        {
            self.s_start_sound(mo as i32, info::sfx_sawidl);
        }
        // check for change
        //  if player is dead, put the weapon away
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].downstate);
            self.p_set_psprite(PS_WEAPON, state);
            return;
        }
        // check for fire
        //  the missile launcher and bfg do not auto fire
        if self.players[p].cmd.buttons & BT_ATTACK != 0 {
            if !self.players[p].attackdown
                || (self.players[p].readyweapon != WP_MISSILE
                    && self.players[p].readyweapon != WP_BFG)
            {
                if std::env::var_os("DOOM1771_COMBAT").is_some() {
                    eprintln!(
                        "COMBAT edge lt={} wp={} ad={}",
                        self.leveltime, self.players[p].readyweapon, self.players[p].attackdown
                    );
                }
                self.players[p].attackdown = true;
                self.p_fire_weapon(player);
                return;
            }
        } else {
            self.players[p].attackdown = false;
        }
        // bob the weapon based on movement speed
        let angle = (128 * self.leveltime) & FINEMASK;
        let bob = self.players[p].bob;
        let sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let sy = WEAPONTOP + fixed_mul(bob, finesine(angle & (FINEANGLES / 2 - 1)));
        self.players[p].psprites[PS_WEAPON].sx = sx;
        self.players[p].psprites[PS_WEAPON].sy = sy;
    }

    /// `A_ReFire` (p_pspr.c:334).
    pub fn a_re_fire(&mut self, player: u32) {
        let p = player as usize;
        // check for fire; if a weapon change is pending, let it go through
        // instead.
        if self.players[p].cmd.buttons & BT_ATTACK != 0
            && self.players[p].pendingweapon == WP_NOCHANGE
            && self.players[p].health != 0
        {
            self.players[p].refire += 1;
            self.p_fire_weapon(player);
        } else {
            self.players[p].refire = 0;
            self.p_check_ammo(player);
        }
    }

    /// `A_CheckReload` (p_pspr.c:356). The ref's body is just `P_CheckAmmo`
    /// (the `#if 0` DSNR block is disabled).
    pub fn a_check_reload(&mut self, player: u32) {
        self.p_check_ammo(player);
    }

    /// `A_Lower` (p_pspr.c).
    pub fn a_lower(&mut self, player: u32) {
        let p = player as usize;
        let mut sy = self.players[p].psprites[PS_WEAPON].sy;
        sy += LOWERSPEED;
        self.players[p].psprites[PS_WEAPON].sy = sy;
        // still lowering
        if sy < WEAPONBOTTOM {
            return;
        }
        // player is dead: stay down
        if self.players[p].playerstate == PST_DEAD {
            self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
            return;
        }
        // out of health: holster the weapon
        if self.players[p].health == 0 {
            self.p_set_psprite(PS_WEAPON, None);
            return;
        }
        // the old weapon has been lowered off the screen, so change the weapon
        // and start raising it
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.p_bring_up_weapon(player);
    }

    /// `A_Raise` (p_pspr.c).
    pub fn a_raise(&mut self, player: u32) {
        let p = player as usize;
        self.players[p].psprites[PS_WEAPON].sy -= RAISESPEED;
        if self.players[p].psprites[PS_WEAPON].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[PS_WEAPON].sy = WEAPONTOP;
        // The weapon has been raised all the way, so change to the ready state.
        let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].readystate);
        self.p_set_psprite(PS_WEAPON, state);
    }

    /// `A_GunFlash` (p_pspr.c).
    pub fn a_gun_flash(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.p_set_psprite(PS_FLASH, Some(flashstate));
    }

    // ---- melee ----

    /// `A_Punch` (p_pspr.c).
    pub fn a_punch(&mut self, player: u32) {
        let p = player as usize;
        let mut damage = (self.random.p_random() % 10 + 1) << 1;
        if self.players[p].powers[info::PW_STRENGTH as usize] != 0 {
            damage *= 10;
        }
        let mo = self.players[p].mo.unwrap() as u32;
        // ref: angle += (P_Random()-P_Random())<<18, then slope via P_AimLineAttack
        let angle = self.thinkers[mo as usize].angle
            + ((self.random.p_random() - self.random.p_random()) << 18);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE);
        self.p_line_attack(mo, angle, MELEERANGE, slope, damage);
        if self.linetarget.is_some() {
            self.thinkers[mo as usize].angle = point_to_angle2(
                self.thinkers[mo as usize].x,
                self.thinkers[mo as usize].y,
                self.thinkers[self.linetarget.unwrap() as usize].x,
                self.thinkers[self.linetarget.unwrap() as usize].y,
            ) as i32;
            self.s_start_sound(mo as i32, info::sfx_punch);
        }
    }

    /// `A_Saw` (p_pspr.c).
    pub fn a_saw(&mut self, player: u32) {
        let p = player as usize;
        let damage = 2 * (self.random.p_random() % 10 + 1);
        let mo = self.players[p].mo.unwrap() as u32;
        let mut angle = self.thinkers[mo as usize].angle;
        angle = angle.wrapping_add((self.random.p_random() - self.random.p_random()) << 18);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE + 1);
        self.p_line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let target = match self.linetarget {
            Some(t) => t,
            None => {
                self.s_start_sound(mo as i32, info::sfx_sawful);
                return;
            }
        };
        self.s_start_sound(mo as i32, info::sfx_sawhit);
        let angle = point_to_angle2(
            self.thinkers[mo as usize].x,
            self.thinkers[mo as usize].y,
            self.thinkers[target as usize].x,
            self.thinkers[target as usize].y,
        ) as i32;
        let cur = self.thinkers[mo as usize].angle;
        if (angle.wrapping_sub(cur)) > ANG180 as i32 {
            if (angle.wrapping_sub(cur)) < -((ANG90 as i32) / 20) {
                self.thinkers[mo as usize].angle = angle.wrapping_add((ANG90 as i32) / 21);
            } else {
                self.thinkers[mo as usize].angle = cur.wrapping_sub((ANG90 as i32) / 20);
            }
        } else if (angle.wrapping_sub(cur)) > (ANG90 as i32) / 20 {
            self.thinkers[mo as usize].angle = angle.wrapping_sub((ANG90 as i32) / 21);
        } else {
            self.thinkers[mo as usize].angle = cur.wrapping_add((ANG90 as i32) / 20);
        }
        self.thinkers[mo as usize].flags |= info::MF_JUSTATTACKED;
    }

    // ---- missiles ----

    /// `A_FireMissile` (p_pspr.c).
    pub fn a_fire_missile(&mut self, player: u32) {
        let p = player as usize;
        self.decrease_ammo(player, AM_MISL, 1);
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_spawn_player_missile(mo, info::MT_ROCKET);
        // ref A_FireMissile plays no sound here; the missile's own states do
    }

    /// `A_FireBFG` (p_pspr.c).
    pub fn a_fire_bfg(&mut self, player: u32) {
        let p = player as usize;
        self.decrease_ammo(player, AM_CELL, DEH_BFG_CELLS_PER_SHOT);
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_spawn_player_missile(mo, info::MT_BFG);
    }

    /// `A_FirePlasma` (p_pspr.c).
    pub fn a_fire_plasma(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.decrease_ammo(player, AM_CELL, 1);
        // ref: the P_Random is for the flash-state offset (flashstate+(P&1)),
        // not a sound chance; then the missile spawns. No mobj-state change.
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        let off = (self.random.p_random() & 1) as u16;
        self.p_set_psprite(PS_FLASH, Some(flashstate.wrapping_add(off)));
        self.p_spawn_player_missile(mo, info::MT_PLASMA);
    }

    // ---- bullets ----

    /// `P_BulletSlope` (p_pspr.c).
    fn p_bullet_slope(&mut self, actor: u32) -> i32 {
        let mut an = self.p_aim_line_attack(actor, self.thinkers[actor as usize].angle, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = self.p_aim_line_attack(
                actor,
                self.thinkers[actor as usize].angle.wrapping_add(1 << 26),
                16 * 64 * FRACUNIT,
            );
            if self.linetarget.is_none() {
                an = self.p_aim_line_attack(
                    actor,
                    self.thinkers[actor as usize].angle.wrapping_sub(1 << 26),
                    16 * 64 * FRACUNIT,
                );
            }
        }
        an
    }

    /// `P_GunShot` (p_pspr.c). NOTE: the C's P_GunShot plays NO sound; the
    /// weapon sound is played once by the calling A_Fire* function.
    fn p_gun_shot(&mut self, player: u32, accurate: bool, damage: i32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // ref P_GunShot rolls damage FIRST, then (if !accurate) the spread:
        // damage = 5*(P_Random()%3+1); angle += (P_Random()-P_Random())<<18.
        let roll = self.random.p_random() % 3 + 1;
        let damage = damage * roll;
        let angle = if accurate {
            self.thinkers[mo as usize].angle
        } else {
            self.thinkers[mo as usize].angle + ((self.random.p_random() - self.random.p_random()) << 18)
        };
        if std::env::var_os("DOOM1771_COMBAT").is_some() {
            eprintln!(
                "COMBAT gun_shot lt={} acc={} roll={} dmg={} slope={}",
                self.leveltime, accurate, roll, damage, self.bulletslope
            );
        }
        self.p_line_attack(mo, angle, MISSILERANGE, self.bulletslope, damage);
    }

    /// `A_FirePistol` (p_pspr.c).
    pub fn a_fire_pistol(&mut self, player: u32) {
        if std::env::var_os("DOOM1771_COMBAT").is_some() {
            eprintln!("COMBAT fire_pistol lt={}", self.leveltime);
        }
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // ref plays the weapon sound first, from the player mobj
        self.s_start_sound(mo as i32, info::sfx_pistol);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.decrease_ammo(player, AM_CLIP, 1);
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        self.p_set_psprite(PS_FLASH, Some(flashstate));
        self.bulletslope = self.p_bullet_slope(mo);
        self.p_gun_shot(player, self.players[p].refire == 0, 5);
    }

    /// `A_FireShotgun` (p_pspr.c).
    pub fn a_fire_shotgun(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // ref plays the weapon sound once, before the 7 pellets
        self.s_start_sound(mo as i32, info::sfx_shotgn);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.decrease_ammo(player, AM_SHELL, 1);
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        self.p_set_psprite(PS_FLASH, Some(flashstate));
        self.bulletslope = self.p_bullet_slope(mo);
        for _ in 0..7 {
            self.p_gun_shot(player, false, 5);
        }
    }

    /// `A_FireShotgun2` (p_pspr.c).
    pub fn a_fire_shotgun2(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // ref plays the weapon sound first, from the player mobj
        self.s_start_sound(mo as i32, info::sfx_dshtgn);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.decrease_ammo(player, AM_SHELL, 2);
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        self.p_set_psprite(PS_FLASH, Some(flashstate));
        self.bulletslope = self.p_bullet_slope(mo);
        for _ in 0..20 {
            // ref order per pellet: damage roll, angle spread, slope spread
            let dmg = 5 * (self.random.p_random() % 3 + 1);
            let angle = self.thinkers[mo as usize].angle
                + ((self.random.p_random() - self.random.p_random()) << 19);
            let slope = self.bulletslope
                + ((self.random.p_random() - self.random.p_random()) << 5);
            self.p_line_attack(mo, angle, MISSILERANGE, slope, dmg);
        }
    }

    /// `A_FireCGun` (p_pspr.c).
    pub fn a_fire_cgun(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // ref plays the weapon sound first (even before the ammo re-check)
        self.s_start_sound(mo as i32, info::sfx_pistol);
        // ref re-checks ammo here: refire can re-enter without p_check_ammo
        let ammo = WEAPONINFO[self.players[p].readyweapon as usize].ammo;
        if self.players[p].ammo[ammo as usize] == 0 {
            return;
        }
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.decrease_ammo(player, AM_CLIP, 1);
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        let st = self.players[p].psprites[PS_WEAPON].state.unwrap_or(S_CHAIN1);
        let offset = (st as i32) - (S_CHAIN1 as i32);
        self.p_set_psprite(PS_FLASH, Some(flashstate.wrapping_add(offset as u16)));
        self.bulletslope = self.p_bullet_slope(mo);
        self.p_gun_shot(player, self.players[p].refire == 0, 5);
    }

    // ---- lights ----

    /// `A_Light0` / `A_Light1` / `A_Light2` (p_pspr.c).
    pub fn a_light(&mut self, player: u32, level: i32) {
        self.players[player as usize].extralight = level;
    }

    // ---- BFG spray ----

    /// `A_BFGSpray` (p_pspr.c:790) -- the BFG ball's `S_BFGLAND3` action.
    ///
    /// `mobj` is the BFG **ball**. The C never reads `mo->player` (a missile
    /// has none); it aims and damages through `mo->target`, the originator of
    /// the missile (the firing player's mobj), sweeping 40 angles around the
    /// ball's own `mo->angle`. Each linetarget gets an `MT_EXTRABFG` explosion
    /// spawned at the *linetarget's* position and takes
    /// `sum_{j<15} ((P_Random()&7)+1)` damage attributed to `mo->target`.
    pub fn a_bfg_spray(&mut self, mobj: u32) {
        let mo = mobj as usize;
        for i in 0..40 {
            // an = mo->angle - ANG90/2 + ANG90/40*i  (angle_t is u32, wrapping)
            let an = (self.thinkers[mo].angle as u32)
                .wrapping_sub(ANG90 / 2)
                .wrapping_add((ANG90 / 40) * (i as u32)) as i32;
            // C: P_AimLineAttack (mo->target, an, 16*64*FRACUNIT);
            let originator = self.thinkers[mo].target;
            if let Some(t) = originator {
                self.p_aim_line_attack(t, an, 16 * 64 * FRACUNIT);
                // C: if (!linetarget) continue;
                if let Some(lt) = self.linetarget {
                    let lti = lt as usize;
                    // C: P_SpawnMobj (linetarget->x, linetarget->y,
                    //     linetarget->z + (linetarget->height>>2), MT_EXTRABFG);
                    let x = self.thinkers[lti].x;
                    let y = self.thinkers[lti].y;
                    let z = self.thinkers[lti].z.wrapping_add(self.thinkers[lti].height >> 2);
                    self.p_spawn_mobj(x, y, z, info::MT_EXTRABFG);
                    // C: damage = 0; for (j=0;j<15;j++) damage += (P_Random()&7)+1;
                    let mut damage = 0;
                    for _ in 0..15 {
                        damage += (self.random.p_random() & 7) + 1;
                    }
                    // C: P_DamageMobj (linetarget, mo->target, mo->target, damage);
                    self.p_damage_mobj(lt, originator, originator, damage);
                }
            }
        }
    }

    /// `A_BFGsound` (p_pspr.c).
    pub fn a_bfg_sound(&mut self, player: u32) {
        let mo = self.players[player as usize].mo.unwrap() as u32;
        self.s_start_sound(mo as i32, info::sfx_bfg);
    }

    // ---- P_SetupPsprites / P_MovePsprites ----

    /// `P_SetupPsprites` (p_pspr.c).
    pub fn p_setup_psprites(&mut self, player: u32) {
        let p = player as usize;
        for i in 0..NUMPSPRITES {
            // C P_SetupPsprites (p_pspr.c:237) clears the state only; the
            // tics field keeps its previous value (0 at level start).
            self.players[p].psprites[i].state = None;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.p_bring_up_weapon(player);
    }

    /// `P_MovePsprites` (p_pspr.c).
    pub fn p_move_psprites(&mut self, player: u32) {
        let p = player as usize;
        for i in 0..NUMPSPRITES {
            // C P_MovePsprites (p_pspr.c:205): the STATE gates activity (a
            // null state is not active); within an active sprite, a tics
            // count of -1 means "state never changes". Gating on tics == -1
            // alone also decremented hidden sprites' tics, diverging the
            // archived psp tics field (save-009: psp[1].tics -1 vs ref 0).
            if self.players[p].psprites[i].state.is_none() {
                continue;
            }
            if self.players[p].psprites[i].tics != -1 {
                self.players[p].psprites[i].tics -= 1;
                if self.players[p].psprites[i].tics == 0 {
                    let next = self.players[p].psprites[i].state.map(|s| STATES[s as usize].nextstate);
                    let next = if next == Some(S_NULL) { None } else { next };
                    self.p_set_psprite(i, next);
                }
            }
        }
        // copy the weapon's offset onto the flash
        self.players[p].psprites[PS_FLASH].sx = self.players[p].psprites[PS_WEAPON].sx;
        self.players[p].psprites[PS_FLASH].sy = self.players[p].psprites[PS_WEAPON].sy;
    }
}