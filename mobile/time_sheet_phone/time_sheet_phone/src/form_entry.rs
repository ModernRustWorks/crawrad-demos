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
//! - `FormEntryData` is written once if missing, right after the
//!   designer import, and never touched again — add your own
//!   fields there and read them as `self.data.<field>`.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_entry_designer::*;
use crate::form_main::sheet;

mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormEntryData {
    /// The entry to change; `None` writes a new one.
    id: Option<String>,
    /// What a new entry starts with.
    day: String,
    project: String,
}

impl FormEntry {
    /// `form_entry.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `ds_entry.on_new_record`
    pub fn fill_new(&mut self) {
        self.start_entry();
    }

    /// `ds_entry.on_data_change`
    pub fn show_entry(&mut self) {
        self.show_refusal();
    }

    /// `ds_entry.on_error`
    pub fn show_error(&mut self, message: &str) {
        self.tell(message);
    }

    /// `ds_projects.on_data_change`
    pub fn fill_projects(&mut self) {
        self.offer_projects();
    }

    /// `minutes.on_field_get_text`
    pub fn write_time(&mut self, _value: &crawrad_binding::FieldValue, text: &mut String) {
        sheet::time_shown(text);
    }

    /// `minutes.on_field_set_text`
    pub fn read_time(&mut self, text: &mut String) {
        sheet::time_read(text);
    }

    /// `minutes.on_field_validate`
    pub fn check_time(&mut self, value: &crawrad_binding::FieldValue, error: &mut String) {
        sheet::time_checked(&value.to_transport_string(), error);
    }

    /// `started.on_field_set_text`
    pub fn read_start(&mut self, text: &mut String) {
        sheet::start_read(text);
    }

    /// `started.on_field_validate`
    pub fn check_start(&mut self, value: &crawrad_binding::FieldValue, error: &mut String) {
        sheet::start_checked(&value.to_transport_string(), error);
    }

    /// `btn_save.on_click`
    pub fn save(&mut self) {
        self.keep();
    }

    /// `btn_cancel.on_click`, and after the entry is saved or deleted
    pub fn leave(&mut self) {
        self.close();
    }

    /// `btn_delete.on_click`
    pub fn ask_delete(&mut self) {
        self.ask();
    }

    /// `dlg_delete.on_close`
    pub fn delete(&mut self) {
        self.answered();
    }

    // New event handlers go here.
}
