//! **This file is yours.** CrawRAD does not regenerate it, and it
//! never removes code you wrote.
//!
//! It does write to the file, though — better you know than be
//! surprised:
//!
//! - wiring a new event in the Object Inspector inserts the
//!   handler at the marker below, leaving the rest alone;
//! - generating takes empty event handlers back out, and
//!   saving generates — so saving takes them out too. It does
//!   not matter whether the event is still wired: the wiring
//!   is dropped in the same step, so the form still compiles.
//!   This only ever reaches a handler that is still the empty
//!   one CrawRAD wrote, under the very name CrawRAD gave it.
//!   Type one character into the body, even a comment; rename
//!   the function; or write a line of your own right above it,
//!   such as a doc comment or an attribute — any of these and
//!   it is yours: it stays for good.
//!   Methods you wrote yourself are never looked at, whatever
//!   you name them and whatever you write above them;
//! - renaming the form moves this file along with it and
//!   replaces the form's type name throughout — in your code
//!   AND in your comments — because otherwise it would not
//!   compile;
//! - `FormMainData` is written once if missing, right after the
//!   designer import, and never touched again — add your own
//!   fields there and read them as `self.data.<field>`.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_main_designer::*;

pub mod sheet;
pub mod store;
mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormMainData {
    week: sheet::Week,
    /// The clock, while it runs.
    running: Option<store::Running>,
    /// The clock was stopped and its entry is being saved.
    stopping: bool,
}

impl FormMain {
    /// `form_main.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `form_main.on_activate`
    pub fn come_back(&mut self) {
        self.read_again();
    }

    /// `btn_clock.on_click`
    pub fn start_or_stop(&mut self) {
        self.turn_clock();
    }

    /// `tmr_clock.on_timer`
    pub fn tick(&mut self) {
        self.show_clock();
    }

    /// `btn_before.on_click`
    pub fn week_before(&mut self) {
        self.go_to(self.data.week.plus(-1));
    }

    /// `btn_after.on_click`
    pub fn week_after(&mut self) {
        self.go_to(self.data.week.plus(1));
    }

    /// `lbl_week.on_click`
    pub fn week_of_today(&mut self) {
        self.go_to_today();
    }

    /// `pbx_days.on_paint`
    pub fn paint_days(&mut self, canvas: &mut Canvas) {
        self.paint_week(canvas);
    }

    /// `btn_new.on_click`
    pub fn new_entry(&mut self) {
        self.show_new();
    }

    /// `grd_entries.on_click`
    pub fn open_entry(&mut self) {
        self.show_chosen();
    }

    /// `btn_projects.on_click`
    pub fn open_projects(&mut self) {
        self.show_projects();
    }

    /// `ds_entries.on_new_record`
    pub fn fill_new(&mut self) {
        self.fill_from_clock();
    }

    /// `ds_entries.on_after_post`
    pub fn entry_saved(&mut self) {
        self.let_clock_go();
    }

    /// `ds_entries.on_error`
    pub fn show_error(&mut self, message: &str) {
        self.tell(message);
    }

    /// `ds_days.on_data_change`
    pub fn show_sums(&mut self) {
        self.show_total();
    }

    /// `ds_projects.on_data_change`
    pub fn fill_projects(&mut self) {
        self.offer_projects();
    }

    /// `minutes.on_field_get_text`
    pub fn write_time(&mut self, _value: &crawrad_binding::FieldValue, text: &mut String) {
        sheet::time_shown(text);
    }

    /// `form_main.on_resize`
    pub fn arrange(&mut self) {
        self.share_room();
    }

    // New event handlers go here.
}
