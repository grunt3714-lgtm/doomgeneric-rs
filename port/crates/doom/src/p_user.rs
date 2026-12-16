//! `p_user.c`: the player's per-tic update — `P_Thrust`, `P_CalcHeight`,
//! `P_MovePlayer` and `P_PlayerThink`.
//!
//! The weapon / psprite / special-sector parts of `P_PlayerThink` belong to
//! tasks 1770/1771; the movement-relevant steps (turn, thrust, run state,
//! view bob, use-lines, powers tick-down) are implemented here.

use crate::engine::Engine;
use crate::game::{PST_DEAD, PST_LIVE, BT_CHANGE, BT_SPECIAL, BT_USE};
use crate::info;
use crate::m_fixed::fixed_mul;
use crate::p_mobj::{CF_NOCLIP, CF_NOMOMENTUM, MAXBOB, VIEWHEIGHT};
use crate::p_setup::FRACUNIT;
use crate::tables_math::{finesine, finecosine, ANG180, ANG5, ANG90, FINEANGLES, FINEMASK};

impl Engine {
    /// `P_Thrust` (p_user.c): add momentum along `angle`.
    pub fn p_thrust(&mut self, mo: u32, angle: i32, move_: i32) {
        let angle = angle >> 19;
        self.thinkers[mo as usize].momx =
            self.thinkers[mo as usize].momx.wrapping_add(fixed_mul(move_, finecosine(angle)));
        self.thinkers[mo as usize].momy =
            self.thinkers[mo as usize].momy.wrapping_add(fixed_mul(move_, finesine(angle)));
    }

    /// `P_CalcHeight` (p_user.c:70): view height / bob / viewz.
    ///
    /// Mirrors the C exactly: `player->bob` is the RAW clamped bob (written
    /// up top, before the NOMOMENTUM/onground branch), while the sine-adjusted
    /// bob lives only in a local `bob` used for `viewz`. The port previously
    /// reassigned the raw bob to the sine-adjusted value and wrote THAT into
    /// `player->bob`, and never wrote it at all on the NOMOMENTUM branch.
    pub fn p_calc_height(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // player->bob = FixedMul(mo->momx,mo->momx) + FixedMul(mo->momy,mo->momy);
        // player->bob >>= 2; if (player->bob > MAXBOB) player->bob = MAXBOB;
        let mut rawbob = fixed_mul(self.thinkers[mo as usize].momx, self.thinkers[mo as usize].momx)
            + fixed_mul(self.thinkers[mo as usize].momy, self.thinkers[mo as usize].momy);
        rawbob >>= 2;
        if rawbob > MAXBOB {
            rawbob = MAXBOB;
        }
        self.players[p].bob = rawbob;
        if self.players[p].cheats & CF_NOMOMENTUM != 0 || !self.onground {
            // player->viewz = mo->z + VIEWHEIGHT; clamp to ceilingz-4*FRACUNIT;
            // then overwritten with mo->z + viewheight.
            let mut viewz = self.thinkers[mo as usize].z + VIEWHEIGHT;
            if viewz > self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT) {
                viewz = self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT);
            }
            self.players[p].viewz = self.thinkers[mo as usize].z + self.players[p].viewheight;
            let _ = viewz;
            return;
        }
        let angle = (FINEANGLES / 20 * self.leveltime) & FINEMASK;
        // bob = FixedMul(player->bob/2, finesine[angle]);
        let bob = fixed_mul(rawbob / 2, finesine(angle));
        // move viewheight
        if self.players[p].playerstate == PST_LIVE {
            self.players[p].viewheight += self.players[p].deltaviewheight;
            if self.players[p].viewheight > VIEWHEIGHT {
                self.players[p].viewheight = VIEWHEIGHT;
                self.players[p].deltaviewheight = 0;
            }
            if self.players[p].viewheight < VIEWHEIGHT / 2 {
                self.players[p].viewheight = VIEWHEIGHT / 2;
                if self.players[p].deltaviewheight <= 0 {
                    self.players[p].deltaviewheight = 1;
                }
            }
            if self.players[p].deltaviewheight != 0 {
                self.players[p].deltaviewheight += FRACUNIT / 4;
                if self.players[p].deltaviewheight == 0 {
                    self.players[p].deltaviewheight = 1;
                }
            }
        }
        let mut viewz = self.thinkers[mo as usize].z + self.players[p].viewheight + bob;
        if viewz > self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT) {
            viewz = self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT);
        }
        self.players[p].viewz = viewz;
    }

    /// `P_MovePlayer` (p_user.c).
    pub fn p_move_player(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let cmd = self.players[p].cmd;
        self.thinkers[mo as usize].angle = self.thinkers[mo as usize].angle
            .wrapping_add((cmd.angleturn as i32) << 16);
        self.onground = self.thinkers[mo as usize].z <= self.thinkers[mo as usize].floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.p_thrust(mo, self.thinkers[mo as usize].angle, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.p_thrust(
                mo,
                self.thinkers[mo as usize].angle.wrapping_sub(ANG90 as i32),
                (cmd.sidemove as i32) * 2048,
            );
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0)
            && self.thinkers[mo as usize].state == info::S_PLAY as i32
        {
            self.p_set_mobj_state(mo, info::S_PLAY_RUN1);
        }
    }

    /// `P_PlayerThink` (p_user.c:232).
    pub fn p_player_think(&mut self, player: u32) {
        const BT_WEAPONMASK: u8 = 8 + 16 + 32;
        const BT_WEAPONSHIFT: u8 = 3;
        const INVERSECOLORMAP: i32 = 32;
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        // fixme: do this in the cheat code
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.thinkers[mo as usize].flags |= crate::info::MF_NOCLIP;
        } else {
            self.thinkers[mo as usize].flags &= !crate::info::MF_NOCLIP;
        }
        // chain saw run forward
        if self.thinkers[mo as usize].flags & crate::info::MF_JUSTATTACKED != 0 {
            self.players[p].cmd.angleturn = 0;
            self.players[p].cmd.forwardmove = (0xc800 / 512) as i8;
            self.players[p].cmd.sidemove = 0;
            self.thinkers[mo as usize].flags &= !crate::info::MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PST_DEAD {
            self.p_death_think(player);
            return;
        }
        // Move around. Reactiontime is used to prevent movement for a bit
        // after a teleport.
        if self.thinkers[mo as usize].reactiontime != 0 {
            self.thinkers[mo as usize].reactiontime -= 1;
        } else {
            self.p_move_player(player);
        }
        self.p_calc_height(player);
        {
            let has_special = {
                let lvl = self.level.as_ref().unwrap();
                let sub = self.thinkers[mo as usize].subsector.unwrap() as usize;
                let sec = lvl.subsectors[sub].sector.unwrap();
                lvl.sectors[sec].special != 0
            };
            if has_special {
                self.p_player_in_special_sector(player);
            }
        }
        // Check for weapon change.
        // A special event has no other buttons.
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        if self.players[p].cmd.buttons & BT_CHANGE != 0 {
            // The actual changing of the weapon is done when the weapon
            // psprite can do it (read: not in the middle of an attack).
            let mut newweapon =
                ((self.players[p].cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if newweapon == info::WP_FIST
                && self.players[p].weaponowned[info::WP_CHAINSAW as usize] != 0
                && !(self.players[p].readyweapon == info::WP_CHAINSAW
                    && self.players[p].powers[info::PW_STRENGTH as usize] != 0)
            {
                newweapon = info::WP_CHAINSAW;
            }
            if self.gamemode == crate::stubs::MODE_COMMERCIAL
                && newweapon == info::WP_SHOTGUN
                && self.players[p].weaponowned[info::WP_SUPERSHOTGUN as usize] != 0
                && self.players[p].readyweapon != info::WP_SUPERSHOTGUN
            {
                newweapon = info::WP_SUPERSHOTGUN;
            }
            if self.players[p].weaponowned[newweapon as usize] != 0
                && newweapon != self.players[p].readyweapon
            {
                // Do not go to plasma or BFG in shareware, even if cheated.
                if (newweapon != info::WP_PLASMA && newweapon != info::WP_BFG)
                    || self.gamemode != crate::stubs::MODE_SHAREWARE
                {
                    self.players[p].pendingweapon = newweapon;
                }
            }
        }
        // check for use
        // C (p_user.c:315): `player->usedown` — the latch is PER PLAYER
        // (d_player.h:120), so one player's released button must not clear
        // another's press.
        if self.players[p].cmd.buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.p_use_lines(player);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        // cycle psprites
        self.p_move_psprites(player);

        // Counters, time dependend power ups.
        // Strength counts up to diminish fade.
        if self.players[p].powers[info::PW_STRENGTH as usize] != 0 {
            self.players[p].powers[info::PW_STRENGTH as usize] += 1;
        }
        if self.players[p].powers[info::PW_INVULNERABILITY as usize] != 0 {
            self.players[p].powers[info::PW_INVULNERABILITY as usize] -= 1;
        }
        if self.players[p].powers[info::PW_INVISIBILITY as usize] != 0 {
            self.players[p].powers[info::PW_INVISIBILITY as usize] -= 1;
            if self.players[p].powers[info::PW_INVISIBILITY as usize] == 0 {
                self.thinkers[mo as usize].flags &= !crate::info::MF_SHADOW;
            }
        }
        if self.players[p].powers[info::PW_INFRARED as usize] != 0 {
            self.players[p].powers[info::PW_INFRARED as usize] -= 1;
        }
        if self.players[p].powers[info::PW_IRONFEET as usize] != 0 {
            self.players[p].powers[info::PW_IRONFEET as usize] -= 1;
        }
        if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].bonuscount != 0 {
            self.players[p].bonuscount -= 1;
        }
        // Handling colormaps.
        let inv = self.players[p].powers[info::PW_INVULNERABILITY as usize];
        let ir = self.players[p].powers[info::PW_INFRARED as usize];
        self.players[p].fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { INVERSECOLORMAP } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 { 1 } else { 0 }
        } else {
            0
        };
    }

    /// `P_DeathThink` (p_user.c:176): fall on your face when dying.
    pub fn p_death_think(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_move_psprites(player);
        // fall to the ground
        if self.players[p].viewheight > 6 * FRACUNIT {
            self.players[p].viewheight -= FRACUNIT;
        }
        if self.players[p].viewheight < 6 * FRACUNIT {
            self.players[p].viewheight = 6 * FRACUNIT;
        }
        self.players[p].deltaviewheight = 0;
        self.onground = self.thinkers[mo as usize].z <= self.thinkers[mo as usize].floorz;
        self.p_calc_height(player);

        match self.players[p].attacker {
            Some(att) if att != mo => {
                let (mx, my) = (self.thinkers[mo as usize].x, self.thinkers[mo as usize].y);
                let (ax, ay) = (self.thinkers[att as usize].x, self.thinkers[att as usize].y);
                let angle = self.r_point_to_angle2(mx, my, ax, ay);
                let delta = angle.wrapping_sub(self.thinkers[mo as usize].angle as u32);
                if delta < ANG5 || delta > (ANG5.wrapping_neg()) {
                    // Looking at killer, so fade damage flash down.
                    self.thinkers[mo as usize].angle = angle as i32;
                    if self.players[p].damagecount != 0 {
                        self.players[p].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.thinkers[mo as usize].angle =
                        self.thinkers[mo as usize].angle.wrapping_add(ANG5 as i32);
                } else {
                    self.thinkers[mo as usize].angle =
                        self.thinkers[mo as usize].angle.wrapping_sub(ANG5 as i32);
                }
            }
            _ => {
                if self.players[p].damagecount != 0 {
                    self.players[p].damagecount -= 1;
                }
            }
        }

        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].playerstate = crate::game::PST_REBORN;
        }
    }
}
