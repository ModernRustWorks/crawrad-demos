//! What the main screen shows and what its gestures do.

use std::time::{SystemTime, UNIX_EPOCH};

use crawrad_runtime::clock::{time_of_day, today};

use super::sheet::{self, Week};
use super::store::{self, Running};
use crate::form_entry_designer::FormEntry;
use crate::form_main_designer::{Canvas, Color, FormMain, Strings, TextAlign};
use crate::form_projects_designer::FormProjects;

const TEXT: Color = rgb(0x1E, 0x2A, 0x33);
const DIM: Color = rgb(0x64, 0x74, 0x8B);
const LINE: Color = rgb(0xDD, 0xE3, 0xEA);
const TEAL: Color = rgb(0x0F, 0x76, 0x6E);
const RED: Color = rgb(0xB4, 0x23, 0x18);
/// The room between two cards, and the height of the chart above the list.
const GAP: f32 = 12.0;
const DAYS_TALL: f32 = 190.0;
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

/// A number the database added up.
fn minutes(text: &str) -> i64 {
    text.parse().unwrap_or(0)
}

impl FormMain {
    /// Opens the sheet on the week of today, with the clock as it was left.
    pub(super) fn start(&mut self) {
        let url = store::url();
        match store::prepare(&url).and_then(|()| store::running(&url)) {
            Ok(running) => self.data.running = running,
            Err(why) => self
                .toast1
                .show(format!("The sheet cannot be opened: {why}")),
        }
        self.conn1.url = url;
        if let Some(clock) = &self.data.running {
            self.edt_doing.text.clone_from(&clock.note);
        }
        self.go_to_today();
        self.show_clock_state();
    }

    /// The entries and the projects may have changed on the other screens.
    pub(super) fn read_again(&mut self) {
        self.ds_projects.refresh();
        self.ds_entries.refresh();
        self.ds_days.refresh();
    }

    /// The chart above the list, or beside it on a tablet that lies down.
    pub(super) fn share_room(&mut self) {
        let (left, top) = (self.pnl_days.left, self.pnl_days.top);
        let wide = self.btn_new.left + self.btn_new.width - left;
        let tall = self.btn_new.top - GAP - top;
        let (days, list) = (&mut self.pnl_days, &mut self.pnl_list);
        if wide > tall * 1.5 {
            days.width = (wide - GAP) / 2.0;
            days.height = tall;
            (list.left, list.top) = (left + days.width + GAP, top);
            (list.width, list.height) = (days.width, tall);
        } else {
            (days.width, days.height) = (wide, DAYS_TALL);
            (list.left, list.top) = (left, top + DAYS_TALL + GAP);
            (list.width, list.height) = (wide, tall - DAYS_TALL - GAP);
        }
    }

    pub(super) fn go_to_today(&mut self) {
        self.go_to(Week::of(&today()).unwrap_or_default());
    }

    pub(super) fn go_to(&mut self, week: Week) {
        self.data.week = week;
        self.lbl_week.text = week.title();
        let (start, end) = (week.day(0), week.day(7));
        for dataset in [&mut self.ds_entries.dataset, &mut self.ds_days.dataset] {
            dataset.set_param("start", start.as_str());
            dataset.set_param("end", end.as_str());
        }
    }

    // ---- the clock ----

    pub(super) fn turn_clock(&mut self) {
        if self.data.running.is_some() {
            self.stop_clock();
        } else {
            self.start_clock();
        }
    }

    fn start_clock(&mut self) {
        let project = self.cbo_doing.text.trim().to_string();
        if project.is_empty() {
            self.toast1.show("Choose a project first.");
            return;
        }
        let clock = Running {
            since: now(),
            day: today(),
            started: time_of_day().chars().take(5).collect(),
            project,
            note: self.edt_doing.text.trim().to_string(),
        };
        if let Err(why) = store::keep_running(&self.conn1.url, Some(&clock)) {
            self.toast1.show(format!("The clock cannot start: {why}"));
            return;
        }
        self.data.running = Some(clock);
        self.show_clock_state();
    }

    /// Saves the time worked: `fill_from_clock` fills the record.
    fn stop_clock(&mut self) {
        self.data.stopping = true;
        self.ds_entries.insert();
        self.ds_entries.post();
    }

    pub(super) fn show_clock(&mut self) {
        let since = self.data.running.as_ref().map(|clock| clock.since);
        let worked = since.map_or(0, |since| now().saturating_sub(since));
        self.lbl_clock.text = sheet::clock(worked);
    }

    /// The button and the boxes say whether the clock runs.
    fn show_clock_state(&mut self) {
        let runs = self.data.running.is_some();
        let (text, colour) = if runs { ("Stop", RED) } else { ("Start", TEAL) };
        self.btn_clock.text = text.to_string();
        self.btn_clock.font.color = colour.into();
        self.edt_doing.readonly = runs;
        self.cbo_doing.enabled = !runs;
        self.tmr_clock.enabled = runs;
        self.show_clock();
    }

    /// The entry of the clock that was stopped.
    pub(super) fn fill_from_clock(&mut self) {
        let Some(clock) = self.data.running.clone().filter(|_| self.data.stopping) else {
            return;
        };
        let worked = sheet::minutes_worked(now().saturating_sub(clock.since));
        let entry = &mut self.ds_entries;
        let filled = [
            entry.day.set_text(&clock.day),
            entry.started.set_text(&clock.started),
            entry.project.set_text(&clock.project),
            entry.note.set_text(&clock.note),
            entry.minutes.set_text(&worked.to_string()),
        ];
        if let Some(why) = filled.into_iter().find_map(Result::err) {
            self.toast1.show(why);
        }
    }

    pub(super) fn let_clock_go(&mut self) {
        if !std::mem::take(&mut self.data.stopping) {
            return;
        }
        let mut worked = self.ds_entries.minutes.text();
        sheet::time_shown(&mut worked);
        let project = self.ds_entries.project.text();
        self.toast1
            .show(match store::keep_running(&self.conn1.url, None) {
                Ok(()) => format!("{worked} on {project}, saved."),
                Err(why) => why,
            });
        self.data.running = None;
        self.edt_doing.text.clear();
        self.show_clock_state();
        self.go_to_today();
        self.ds_days.refresh();
    }

    /// A refusal of the database. The clock goes on: its time is not lost.
    pub(super) fn tell(&mut self, message: &str) {
        self.toast1.show(message);
        if std::mem::take(&mut self.data.stopping) {
            self.ds_entries.cancel();
        }
    }

    // ---- the other screens ----

    pub(super) fn show_new(&mut self) {
        let day = self.data.week.day_for_new(&today());
        FormEntry::new_on(day, self.cbo_doing.text.clone()).push();
    }

    pub(super) fn show_chosen(&mut self) {
        if !self.ds_entries.rows().is_empty() {
            FormEntry::of(self.ds_entries.id.text()).push();
        }
    }

    pub(super) fn show_projects(&mut self) {
        FormProjects::default().push();
    }

    pub(super) fn offer_projects(&mut self) {
        let mut names = Strings::new();
        for row in self.ds_projects.rows().iter() {
            names.push(row["name"].as_str());
        }
        let known = names.contains(&self.cbo_doing.text);
        if let Some(clock) = &self.data.running {
            self.cbo_doing.text.clone_from(&clock.project);
        } else if !known {
            self.cbo_doing.text = names
                .iter()
                .next()
                .map(ToString::to_string)
                .unwrap_or_default();
        }
        self.cbo_doing.items = names;
        self.show_total();
    }

    /// The time of the week, beside what was planned for it.
    pub(super) fn show_total(&mut self) {
        let worked: i64 = self
            .ds_days
            .rows()
            .iter()
            .map(|row| minutes(&row["total"]))
            .sum();
        let projects = self.ds_projects.rows();
        let planned: f64 = projects
            .iter()
            .map(|row| row["planned"].parse().unwrap_or(0.0))
            .sum();
        let worked = sheet::time(worked);
        self.lbl_total.text = if planned > 0.0 {
            let planned = sheet::time((planned * 60.0).round() as i64);
            format!("{worked} of {planned} planned")
        } else {
            format!("{worked} worked")
        };
    }

    // ---- the picture of the week ----

    /// One column for each day, with a piece for each project.
    pub(super) fn paint_week(&self, canvas: &mut Canvas) {
        let rows = self.ds_days.rows();
        let projects = self.ds_projects.rows();
        let colour = |name: &str| {
            let project = projects.iter().find(|row| row["name"] == name);
            let own = project.and_then(|row| sheet::colour(&row["color"]));
            own.map_or(DIM, |[r, g, b]| rgb(r, g, b))
        };
        let days: Vec<String> = (0..7).map(|at| self.data.week.day(at)).collect();
        let of = |day: &str| -> i64 {
            let day = rows.iter().filter(|row| row["day"] == day);
            day.map(|row| minutes(&row["total"])).sum()
        };
        let most = days.iter().map(|day| of(day)).max().unwrap_or(0).max(60);

        canvas.set_font_size(9.0);
        let mut x = 0.0;
        for row in projects.iter() {
            let name = row["name"].as_str();
            if !rows.iter().any(|row| row["project"] == name) {
                continue;
            }
            canvas.set_fill_style(colour(name));
            canvas.fill_round_rect(x, 3.0, 10.0, 10.0, 3.0);
            canvas.set_fill_style(DIM);
            canvas.fill_text(name, x + 16.0, 0.0);
            x += canvas.measure_text(name) + 34.0;
        }

        let (top, floor) = (42.0, canvas.height() - 20.0);
        let step = canvas.width() / 7.0;
        let wide = (step * 0.5).min(56.0);
        canvas.set_text_align(TextAlign::Center);
        for (at, day) in days.iter().enumerate() {
            let middle = step * (at as f32 + 0.5);
            let mut y = floor;
            for row in rows.iter().filter(|row| row["day"] == *day) {
                let tall = (floor - top) * minutes(&row["total"]) as f32 / most as f32;
                canvas.set_fill_style(colour(&row["project"]));
                // a thin gap keeps two projects of near colours apart
                canvas.fill_rect(middle - wide / 2.0, y - tall, wide, (tall - 1.0).max(1.0));
                y -= tall;
            }
            let worked = of(day);
            if worked > 0 {
                canvas.set_fill_style(TEXT);
                canvas.fill_text(&sheet::time(worked), middle, y - 17.0);
            }
            canvas.set_fill_style(DIM);
            let name = format!("{} {}", DAYS[at], sheet::day_of_month(day));
            canvas.fill_text(&name, middle, floor + 4.0);
        }
        canvas.set_fill_style(LINE);
        canvas.fill_rect(0.0, floor, canvas.width(), 1.0);
    }
}
