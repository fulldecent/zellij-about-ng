//! Release notes, tips, and setup for Zellij.
//!
//! The pane title is the breadcrumb. The host opens this plugin for the about
//! alias, including release notes, startup tips, the window welcome, and
//! launcher repair.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use zellij_tile::prelude::desktop_integration::{Item, Outcome, Request, Response};
use zellij_tile::prelude::*;

use crate::chrome::{chrome_from, Chrome};
use crate::content::HOME_MANAGER;
use crate::model::{About, Effect, Screen};
use crate::paint::{paint, Act, Hit};

mod chrome;
mod content;
mod model;
mod paint;

const GRANT: &str = "Grant Change Application State.";

#[derive(Default)]
struct State {
    about: About,
    chrome: Chrome,
    granted: bool,
    notice: Option<String>,
    plugin_id: Option<u32>,
    titled: Option<String>,
    waiting_hide: bool,
    from_repair: bool,
    asked_status: bool,
    hits: Vec<Hit>,
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.about = About::from_config(&configuration, nanos());
        self.about.version = get_zellij_version();
        self.plugin_id = Some(get_plugin_ids().plugin_id);
        request_permission(&[PermissionType::ChangeApplicationState]);
        subscribe(&[
            EventType::Key,
            EventType::Mouse,
            EventType::ModeUpdate,
            EventType::PermissionRequestResult,
            EventType::FailedToWriteConfigToDisk,
            EventType::ConfigWasWrittenToDisk,
            EventType::DesktopIntegration,
        ]);
        set_selectable(true);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => self.on_permission(status),
            Event::ModeUpdate(info) => self.apply_mode(&info),
            Event::Key(key) => {
                let effect = self.about.on_key(&key);
                self.run(effect)
            }
            Event::Mouse(mouse) => self.on_mouse(mouse),
            Event::DesktopIntegration(json) => self.on_desktop(&json),
            Event::FailedToWriteConfigToDisk(path) => {
                self.waiting_hide = false;
                let mut lines = vec!["Could not save the configuration.".to_owned()];
                if let Some(path) = path {
                    lines.push(path);
                }
                lines.push("show_startup_tips false".to_owned());
                lines.push(HOME_MANAGER.to_owned());
                self.about.note("About", lines, true);
                true
            }
            Event::ConfigWasWrittenToDisk => {
                if self.waiting_hide {
                    close_self();
                }
                self.waiting_hide = false;
                false
            }
            _ => false,
        }
    }

    fn render(&mut self, rows: usize, cols: usize) {
        if rows == 0 || cols == 0 {
            return;
        }
        self.retitle();
        let frame = paint(
            &self.about,
            &self.chrome,
            rows,
            cols,
            self.notice.as_deref(),
        );
        show_cursor(None);
        self.hits = frame.hits;
        print!("\u{1b}[?7l");
        for (y, line) in frame.lines.iter().enumerate() {
            print!("\u{1b}[{};1H{line}", y + 1);
        }
        for (text, x, y) in frame.overlay {
            print_text_with_coordinates(text, x, y, Some(cols), None);
        }
        print!("\u{1b}[?7h");
        let _ = io::stdout().flush();
    }
}

impl State {
    fn on_permission(&mut self, status: PermissionStatus) -> bool {
        self.granted = status == PermissionStatus::Granted;
        if self.granted && self.notice.as_deref() == Some(GRANT) {
            self.notice = None;
        }
        if self.granted && self.wants_status() && !self.asked_status {
            // The first snapshot frame has no grant. Asking before that would
            // send a command the snapshot host does not answer.
            request_desktop_integration(&Request::Status);
            self.asked_status = true;
        }
        true
    }

    fn wants_status(&self) -> bool {
        !self.about.opened_as_tip
            && !matches!(
                self.about.screen,
                Screen::Welcome { .. } | Screen::Repair { .. }
            )
    }

    fn apply_mode(&mut self, info: &ModeInfo) -> bool {
        let chrome = chrome_from(&info.style);
        let locked = info.base_mode == Some(InputMode::Locked);
        let session_name = info.session_name.clone().filter(|name| !name.is_empty());
        let changed = chrome != self.chrome
            || locked != self.about.locked
            || session_name != self.about.session_name;
        self.chrome = chrome;
        self.about.locked = locked;
        self.about.session_name = session_name;
        changed
    }

    fn on_mouse(&mut self, mouse: Mouse) -> bool {
        let Mouse::LeftClick(line, column) = mouse else {
            return false;
        };
        let line = line.max(0) as usize;
        let Some(act) = self.hit_at(line, column) else {
            return false;
        };
        let effect = match act {
            Act::Choice(index) => self.about.activate(index),
            Act::Bar(bar) => self.about.bar(bar),
        };
        self.run(effect)
    }

    fn hit_at(&self, line: usize, column: usize) -> Option<Act> {
        self.hits.iter().find_map(|hit| {
            if hit.y == line && column >= hit.x0 && column < hit.x1 {
                Some(hit.act)
            } else {
                None
            }
        })
    }

    fn on_desktop(&mut self, json: &str) -> bool {
        match Response::from_json(json) {
            Response::Status(status) => {
                self.about.launcher_installable = status
                    .item(Item::Launcher)
                    .is_some_and(|item| item.available && item.changeable && !item.installed);
                true
            }
            Response::Applied(outcomes) => {
                let close = self.closing_note();
                self.from_repair = false;
                self.about
                    .note(note_title(close), applied_lines(&outcomes), close);
                true
            }
            Response::Error(message) => {
                let close = self.closing_note();
                self.from_repair = false;
                self.about.note(note_title(close), vec![message], close);
                true
            }
            Response::Done(_) => false,
        }
    }

    fn closing_note(&self) -> bool {
        self.from_repair || matches!(self.about.screen, Screen::Repair { .. })
    }

    fn run(&mut self, effect: Effect) -> bool {
        if needs_grant(&effect) && !self.granted {
            self.notice = Some(GRANT.to_owned());
            return true;
        }
        if self.notice.as_deref() == Some(GRANT) {
            self.notice = None;
        }
        match effect {
            Effect::None => true,
            Effect::Close => {
                close_self();
                false
            }
            Effect::Setup => {
                let mut configuration = BTreeMap::new();
                configuration.insert("rerun_setup".to_owned(), "true".to_owned());
                // The alias, so a later configuration plugin is the one that opens.
                open_plugin_pane_floating("configuration", configuration, None, BTreeMap::new());
                true
            }
            Effect::Settings(page) => {
                let mut configuration = BTreeMap::new();
                if let Some(page) = page {
                    configuration.insert("page".to_owned(), page.to_owned());
                }
                open_plugin_pane_floating("configuration", configuration, None, BTreeMap::new());
                true
            }
            Effect::Inbox => {
                run_action(actions::Action::ToggleSessionCard, BTreeMap::new());
                true
            }
            Effect::Sessions => {
                // The alias. A zellij: prefix would skip it and load the built-in.
                open_plugin_pane_floating(
                    "session-manager",
                    BTreeMap::new(),
                    None,
                    BTreeMap::new(),
                );
                true
            }
            Effect::Window => {
                if let Some(name) = self.about.session_name.clone() {
                    open_session_terminal(&name, false);
                }
                true
            }
            Effect::InstallLauncher => {
                self.from_repair = false;
                request_desktop_integration(&Request::Apply {
                    install: vec![Item::Launcher],
                    remove: Vec::new(),
                    overwrite_binary: false,
                });
                true
            }
            Effect::Repair(answer) => {
                self.from_repair = true;
                request_desktop_integration(&Request::Repair(answer));
                true
            }
            Effect::HideTips => {
                reconfigure("show_startup_tips false".to_owned(), true);
                self.waiting_hide = true;
                true
            }
        }
    }

    fn retitle(&mut self) {
        let title = self.about.title();
        if self.titled.as_deref() == Some(title.as_str()) {
            return;
        }
        let id = self.plugin_id.unwrap_or_else(|| get_plugin_ids().plugin_id);
        rename_plugin_pane(id, &title);
        self.titled = Some(title);
    }
}

fn needs_grant(effect: &Effect) -> bool {
    !matches!(effect, Effect::None | Effect::Close)
}

fn note_title(close: bool) -> &'static str {
    if close {
        "Zellij Launcher"
    } else {
        "About"
    }
}

fn applied_lines(outcomes: &[Outcome]) -> Vec<String> {
    if outcomes.is_empty() {
        return vec!["Done.".to_owned()];
    }
    outcomes
        .iter()
        .map(|outcome| {
            if outcome.message.is_empty() {
                let verb = if outcome.succeeded {
                    if outcome.install {
                        "Installed"
                    } else {
                        "Removed"
                    }
                } else {
                    "Could not change"
                };
                format!("{verb} {}.", outcome.item.label())
            } else {
                outcome.message.clone()
            }
        })
        .collect()
}

fn nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u128::from(duration.subsec_nanos()))
        .unwrap_or(0)
}
