//! What the screen of one entry shows and does.

use crawrad_binding::DatasetState;

use crate::form_entry_designer::{FormEntry, ModalResult, Strings};
use crate::form_main::store;

impl FormEntry {
    /// The screen for a new entry on `day`.
    pub fn new_on(day: String, project: String) -> Self {
        let mut form = Self::default();
        form.data.day = day;
        form.data.project = project;
        form
    }

    /// The screen that changes the entry `id`.
    pub fn of(id: String) -> Self {
        let mut form = Self::default();
        form.data.id = Some(id);
        form
    }

    pub(super) fn start(&mut self) {
        self.conn1.url = store::url();
        let id = self.data.id.clone().unwrap_or_default();
        self.ds_entry.set_param("id", id.as_str());
        let new = id.is_empty();
        self.lbl_entry.text = if new { "New entry" } else { "Entry" }.to_string();
        self.btn_delete.visible = !new;
        if new {
            self.ds_entry.insert();
        }
    }

    pub(super) fn start_entry(&mut self) {
        let filled = [
            self.ds_entry.day.set_text(&self.data.day),
            self.ds_entry.project.set_text(&self.data.project),
        ];
        let refused = filled.into_iter().find_map(Result::err);
        self.lbl_error.text = refused.unwrap_or_default();
    }

    pub(super) fn offer_projects(&mut self) {
        let mut names = Strings::new();
        for row in self.ds_projects.rows().iter() {
            names.push(row["name"].as_str());
        }
        self.cbo_project.items = names;
    }

    /// Says under the boxes what is refused, while it is typed.
    pub(super) fn show_refusal(&mut self) {
        self.lbl_error.text = self.refused().unwrap_or_default();
    }

    fn refused(&self) -> Option<String> {
        let entry = &self.ds_entry;
        entry.started.error().or_else(|| entry.minutes.error())
    }

    /// Saves, and the screen closes; with nothing changed it only closes.
    pub(super) fn keep(&mut self) {
        if self.ds_entry.state() != DatasetState::Browse {
            self.ds_entry.post();
        } else {
            self.close();
        }
    }

    /// A refusal of the database, in the words of the person.
    pub(super) fn tell(&mut self, message: &str) {
        let needed = [
            (self.ds_entry.project.text(), "a project"),
            (self.ds_entry.minutes.text(), "the time worked"),
        ];
        let missing = needed.iter().find(|(text, _)| text.trim().is_empty());
        self.lbl_error.text = match (self.refused(), missing) {
            (Some(why), _) => why,
            (None, Some((_, what))) => format!("The entry needs {what}."),
            (None, None) => message.to_string(),
        };
    }

    pub(super) fn ask(&mut self) {
        self.dlg_delete.execute();
    }

    pub(super) fn answered(&mut self) {
        if self.dlg_delete.modal_result == ModalResult::Yes {
            self.ds_entry.delete();
        }
    }
}
