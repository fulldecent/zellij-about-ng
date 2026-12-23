//! Release notes, tips, and setup for Zellij.
//!
//! The pane title is the breadcrumb. The host opens this plugin for the about
//! alias, including release notes, startup tips, the window welcome, and
//! launcher repair.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use zellij_tile::prelude::*;

use crate::chrome::{chrome_from, Chrome};
use crate::content::HOME_MANAGER;
use crate::model::{About, Effect, Screen};
use crate::paint::{paint, Act, Hit};

mod chrome;
mod content;
mod model;
mod paint;

const GRANT: &str = "Grant Read Application State, Change Application State, Open Terminals Or Plugins, Run Actions As User, and Reconfigure.";

fn permissions() -> &'static [PermissionType] {
    &[
        PermissionType::ReadApplicationState,
        PermissionType::ChangeApplicationState,
        PermissionType::OpenTerminalsOrPlugins,
        PermissionType::RunActionsAsUser,
        PermissionType::Reconfigure,
    ]
}

#[derive(Default)]
struct State {
    about: About,
    chrome: Chrome,
    granted: bool,
    notice: Option<String>,
    plugin_id: Option<u32>,
    titled: Option<String>,
    waiting_hide: bool,
    hits: Vec<Hit>,
    pointer: Option<(usize, usize)>,
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.about = About::from_config(&configuration, nanos());
        self.about.version = get_zellij_version();
        self.plugin_id = Some(get_plugin_ids().plugin_id);
        // ModeUpdate needs Read Application State. Opening a plugin needs Open
        // Terminals Or Plugins. The inbox action needs Run Actions As User.
        // Hiding tips needs Reconfigure. A file: plugin cannot call desktop
        // integration. That stays with the built-in about plugin.
        request_permission(permissions());
        subscribe(&[
            EventType::Key,
            EventType::Mouse,
            EventType::ModeUpdate,
            EventType::PermissionRequestResult,
            EventType::FailedToWriteConfigToDisk,
            EventType::ConfigWasWrittenToDisk,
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
            Event::FailedToWriteConfigToDisk(path) => {
                if !self.waiting_hide {
                    return false;
                }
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
            self.pointer,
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
        true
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
        match mouse {
            Mouse::Hover(line, column) => {
                let next = if line < 0 {
                    None
                } else {
                    Some((line as usize, column))
                };
                let changed = self.pointer != next;
                self.pointer = next;
                changed
            }
            Mouse::LeftClick(line, column) if line >= 0 => {
                let line = line as usize;
                self.pointer = Some((line, column));
                let Some(act) = self.hit_at(line, column) else {
                    return true;
                };
                let effect = match act {
                    Act::Choice(index) => self.about.activate(index),
                    Act::Bar(bar) => self.about.bar(bar),
                };
                self.run(effect)
            }
            _ => false,
        }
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

    fn run(&mut self, effect: Effect) -> bool {
        if needs_grant(&effect) && !self.granted {
            request_permission(permissions());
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
                // zellij: loads the built-in. A file: plugin cannot change the desktop integration.
                open_plugin_pane_floating("zellij:about", BTreeMap::new(), None, BTreeMap::new());
                true
            }
            Effect::OpenBuiltinRepair => {
                let (missing, current) = match &self.about.screen {
                    Screen::Repair { missing, current } => (missing.clone(), current.clone()),
                    _ => (String::new(), String::new()),
                };
                let mut configuration = BTreeMap::new();
                configuration.insert("page".to_owned(), "repair".to_owned());
                configuration.insert("missing".to_owned(), missing);
                configuration.insert("current".to_owned(), current);
                open_plugin_pane_floating("zellij:about", configuration, None, BTreeMap::new());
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
        // Rename needs Change Application State. Caching a rejected title would
        // skip the rename after the grant.
        if !self.granted {
            return;
        }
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

fn nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u128::from(duration.subsec_nanos()))
        .unwrap_or(0)
}
