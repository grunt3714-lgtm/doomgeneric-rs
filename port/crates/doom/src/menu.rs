//! `m_menu.c`: menu state, `M_Init`, `M_Ticker`, `M_Drawer`, `M_Responder`.
//!
//! Title-screen scope: `menuactive` is false and no keys ever arrive, so the
//! menu never opens. `M_Ticker`'s skull animation is the only part that runs
//! (via `BuildNewTic` → `RunMenu`); its effect is unobservable in the trace
//! but implemented exactly. The menu data (`MainDef`) and the responder are
//! the menu task's engine — marked, not guessed.

use crate::engine::Engine;

impl Engine {
    /// `M_Init` (m_menu.c): reset the menu state. `currentMenu = &MainDef`
    /// and `itemOn = lastOn` need the menu tables, which are unimplemented;
    /// at the title screen the menu is never opened, so the values never
    /// matter. `screenSize = screenblocks - 3`.
    pub fn m_init(&mut self) {
        self.menuactive = false;
        self.item_on = 0;
        self.last_on = 0;
        self.which_skull = 0;
        self.skull_anim_counter = 10;
        self.screen_size = self.screenblocks - 3;
        self.message_to_print = 0;
        self.message_string = None;
        self.quick_save_slot = -1;
        self.message_last_menu_active = false;
    }

    /// `M_Ticker` (m_menu.c): the doomsquank skull animation counter runs
    /// every tic; the menu-animation part is guarded by `menuactive`
    /// (false at the title screen, and the menu engine is unimplemented).
    pub fn m_ticker(&mut self) {
        if --self.skull_anim_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_anim_counter = 8;
        }
        // if (menuactive) { ...menu animation... } — menu task.
    }

    /// `M_Drawer` (m_menu.c): clears `inhelpscreens`, draws the pending
    /// message (none at the title screen), and returns while `menuactive`
    /// is false.
    pub fn m_drawer(&mut self) {
        self.inhelpscreens = false;
        if self.message_to_print != 0 {
            // M_DrawMessage — no message is ever pending at the title screen.
            self.i_error("M_Drawer: M_DrawMessage unimplemented");
        }
        if !self.menuactive {
            return;
        }
        self.i_error("M_Drawer: menu drawing unimplemented (menu task)");
    }

    /// `M_Responder` (m_menu.c): with `menuactive` false the menu does not
    /// consume the event. (Reached only if a key arrives — never in the
    /// title cases.)
    pub fn m_responder(&mut self, _ev: &crate::game::Event) -> bool {
        if !self.menuactive {
            return false;
        }
        self.i_error("M_Responder: menu keys unimplemented (menu task)");
    }

    /// `M_StartControlPanel` (m_menu.c): opens the main menu — the menu
    /// task's entry point; unimplemented here.
    pub fn m_start_control_panel(&mut self) {
        self.i_error("M_StartControlPanel unimplemented (menu task)");
    }
}