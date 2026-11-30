//! Screens and keys for the about window.
//!
//! The host contract is the `about` alias in Zellij 0.46.1: `is_release_notes`,
//! `is_startup_tip`, `desktop_tip`, and the `page` values `window_welcome` and
//! `repair`.

use std::collections::BTreeMap;

use zellij_tile::prelude::desktop_integration::RepairAnswer;
use zellij_tile::prelude::*;

use crate::content::{self, Feature, FEATURES};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Feature(Feature),
    Tip,
    Welcome {
        only_missing: bool,
        missing: Vec<String>,
    },
    Repair {
        missing: String,
        current: String,
    },
    Note {
        title: String,
        lines: Vec<String>,
        close_on_esc: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Feature(Feature),
    Settings(&'static str),
    SettingsHome,
    Inbox,
    Sessions,
    Window,
    InstallLauncher,
    Setup,
}

impl Choice {
    pub fn label(self) -> &'static str {
        match self {
            Choice::Feature(feature) => feature.label(),
            Choice::Settings("zellij_terminal") => "Zellij Terminal",
            Choice::Settings("attention") => "Attention",
            Choice::Settings("right_click_menu") => "Right-Click Menu",
            Choice::Settings("mouse_bindings") => "Mouse Bindings",
            Choice::Settings(_) => "Settings",
            Choice::SettingsHome => "Open Settings",
            Choice::Inbox => "Open Inbox",
            Choice::Sessions => "Open Sessions",
            Choice::Window => "Open In A Window",
            Choice::InstallLauncher => "Add To App Menu",
            Choice::Setup => "Setup",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    Up,
    Down,
    Open,
    Tips,
    Setup,
    Close,
    Back,
    HideTips,
    Fix,
    NotNow,
    Never,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Close,
    Setup,
    Settings(Option<&'static str>),
    Inbox,
    Sessions,
    Window,
    InstallLauncher,
    Repair(RepairAnswer),
    HideTips,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    pub screen: Screen,
    pub selection: usize,
    pub tip: usize,
    pub opened_as_tip: bool,
    pub release_notes: bool,
    pub locked: bool,
    pub in_desktop: bool,
    pub launcher_installable: bool,
    pub version: String,
    pub session_name: Option<String>,
}

impl Default for About {
    fn default() -> Self {
        Self {
            screen: Screen::Home,
            selection: 0,
            tip: 0,
            opened_as_tip: false,
            release_notes: false,
            locked: false,
            in_desktop: false,
            launcher_installable: false,
            version: String::new(),
            session_name: None,
        }
    }
}

impl About {
    pub fn from_config(configuration: &BTreeMap<String, String>, nanos: u128) -> Self {
        let page = configuration.get("page").map(String::as_str).unwrap_or("");
        let (screen, opened_as_tip, tip) = if page == "window_welcome" {
            (
                Screen::Welcome {
                    only_missing: flag(configuration, "only_missing_services"),
                    missing: lines_of(configuration.get("missing_services")),
                },
                false,
                0,
            )
        } else if page == "repair" {
            (
                Screen::Repair {
                    missing: configuration.get("missing").cloned().unwrap_or_default(),
                    current: configuration.get("current").cloned().unwrap_or_default(),
                },
                false,
                0,
            )
        } else if flag(configuration, "is_startup_tip") {
            let tip = if flag(configuration, "desktop_tip") {
                content::DESKTOP_TIP
            } else {
                (nanos as usize) % content::TIP_COUNT
            };
            (Screen::Tip, true, tip)
        } else {
            (Screen::Home, false, 0)
        };
        Self {
            screen,
            tip,
            opened_as_tip,
            release_notes: flag(configuration, "is_release_notes"),
            in_desktop: flag(configuration, "in_desktop_terminal"),
            ..Self::default()
        }
    }

    pub fn title(&self) -> String {
        match &self.screen {
            Screen::Home if self.release_notes => "About > Release Notes".to_owned(),
            Screen::Home => "About".to_owned(),
            Screen::Feature(feature) => format!("About > {}", feature.crumb()),
            Screen::Tip => "About > Tip".to_owned(),
            Screen::Welcome { only_missing, .. } => {
                if *only_missing {
                    "Desktop".to_owned()
                } else {
                    "Welcome".to_owned()
                }
            }
            Screen::Repair { .. } => "Zellij Launcher".to_owned(),
            Screen::Note { title, .. } => title.clone(),
        }
    }

    pub fn choices(&self) -> Vec<Choice> {
        match self.screen {
            Screen::Home => FEATURES.into_iter().map(Choice::Feature).collect(),
            Screen::Feature(Feature::Terminal) => {
                let mut choices = Vec::new();
                if !self.in_desktop && self.session_name.is_some() {
                    choices.push(Choice::Window);
                }
                if self.launcher_installable {
                    choices.push(Choice::InstallLauncher);
                }
                choices.push(Choice::Setup);
                choices.push(Choice::Settings("zellij_terminal"));
                choices
            }
            Screen::Feature(Feature::Inbox) => {
                vec![Choice::Inbox, Choice::Settings("attention")]
            }
            Screen::Feature(Feature::Previews) => vec![Choice::Sessions],
            Screen::Feature(Feature::Mouse) => vec![
                Choice::Settings("right_click_menu"),
                Choice::Settings("mouse_bindings"),
            ],
            Screen::Feature(Feature::Settings) => vec![Choice::SettingsHome],
            Screen::Tip | Screen::Welcome { .. } | Screen::Repair { .. } | Screen::Note { .. } => {
                Vec::new()
            }
        }
    }

    pub fn bars(&self) -> Vec<(Bar, &'static str, &'static str)> {
        match self.screen {
            Screen::Home => vec![
                (Bar::Up, "↑", "Move"),
                (Bar::Down, "↓", "Move"),
                (Bar::Open, "ENTER", "Open"),
                (Bar::Tips, "?", "Tips"),
                (Bar::Setup, "S", "Setup"),
                (Bar::Close, "ESC", "Close"),
            ],
            Screen::Feature(_) => vec![
                (Bar::Up, "↑", "Move"),
                (Bar::Down, "↓", "Move"),
                (Bar::Open, "ENTER", "Open"),
                (Bar::Back, "ESC", "Back"),
            ],
            Screen::Tip => {
                let leave = if self.opened_as_tip {
                    (Bar::Close, "ESC", "Close")
                } else {
                    (Bar::Back, "ESC", "Back")
                };
                vec![
                    (Bar::Up, "↑", "Browse"),
                    (Bar::Down, "↓", "Browse"),
                    leave,
                    (Bar::HideTips, "^C", "Hide Tips"),
                ]
            }
            Screen::Welcome { .. } => vec![(Bar::Close, "ESC", "Close")],
            Screen::Repair { .. } => vec![
                (Bar::Fix, "Y", "Fix"),
                (Bar::NotNow, "N", "Not Now"),
                (Bar::Never, "V", "Never"),
            ],
            Screen::Note { close_on_esc, .. } => {
                if close_on_esc {
                    vec![(Bar::Close, "ESC", "Close")]
                } else {
                    vec![(Bar::Back, "ESC", "Back")]
                }
            }
        }
    }

    pub fn on_key(&mut self, key: &KeyWithModifier) -> Effect {
        if key.bare_key == BareKey::Char('?') && self.tips_allowed() {
            self.screen = Screen::Tip;
            self.selection = 0;
            return Effect::None;
        }
        if key.has_modifiers(&[KeyModifier::Ctrl])
            && matches!(key.bare_key, BareKey::Char('c') | BareKey::Char('C'))
            && matches!(self.screen, Screen::Tip)
        {
            return Effect::HideTips;
        }
        if !key.has_no_modifiers() {
            return Effect::None;
        }
        match key.bare_key {
            BareKey::Up => self.bar(Bar::Up),
            BareKey::Down => self.bar(Bar::Down),
            BareKey::Enter => self.bar(Bar::Open),
            BareKey::Esc => self.leave(),
            BareKey::Char('s') if matches!(self.screen, Screen::Home | Screen::Feature(_)) => {
                Effect::Setup
            }
            BareKey::Char('y') if matches!(self.screen, Screen::Repair { .. }) => {
                Effect::Repair(RepairAnswer::Yes)
            }
            BareKey::Char('n') if matches!(self.screen, Screen::Repair { .. }) => {
                Effect::Repair(RepairAnswer::No)
            }
            BareKey::Char('v') if matches!(self.screen, Screen::Repair { .. }) => {
                Effect::Repair(RepairAnswer::Never)
            }
            BareKey::Char('w') if self.window_key() => Effect::Window,
            BareKey::Char('i') if self.install_key() => Effect::InstallLauncher,
            _ => Effect::None,
        }
    }

    pub fn bar(&mut self, bar: Bar) -> Effect {
        match bar {
            Bar::Up => {
                self.move_selection(-1);
                Effect::None
            }
            Bar::Down => {
                self.move_selection(1);
                Effect::None
            }
            Bar::Open => self.open_selection(),
            Bar::Tips => {
                if self.tips_allowed() {
                    self.screen = Screen::Tip;
                    self.selection = 0;
                }
                Effect::None
            }
            Bar::Setup => Effect::Setup,
            Bar::Close => Effect::Close,
            Bar::Back => self.leave(),
            Bar::HideTips => Effect::HideTips,
            Bar::Fix => Effect::Repair(RepairAnswer::Yes),
            Bar::NotNow => Effect::Repair(RepairAnswer::No),
            Bar::Never => Effect::Repair(RepairAnswer::Never),
        }
    }

    pub fn activate(&mut self, index: usize) -> Effect {
        let choices = self.choices();
        if index >= choices.len() {
            return Effect::None;
        }
        self.selection = index;
        self.open_selection()
    }

    pub fn note(&mut self, title: impl Into<String>, lines: Vec<String>, close_on_esc: bool) {
        self.screen = Screen::Note {
            title: title.into(),
            lines,
            close_on_esc,
        };
        self.selection = 0;
    }

    fn tips_allowed(&self) -> bool {
        !self.opened_as_tip
            && matches!(self.screen, Screen::Home | Screen::Feature(_) | Screen::Tip)
    }

    fn window_key(&self) -> bool {
        matches!(self.screen, Screen::Feature(Feature::Terminal))
            && !self.in_desktop
            && self.session_name.is_some()
    }

    fn install_key(&self) -> bool {
        matches!(self.screen, Screen::Feature(Feature::Terminal)) && self.launcher_installable
    }

    fn leave(&mut self) -> Effect {
        match &self.screen {
            Screen::Home | Screen::Welcome { .. } | Screen::Repair { .. } => Effect::Close,
            Screen::Note { close_on_esc, .. } if *close_on_esc => Effect::Close,
            Screen::Tip if self.opened_as_tip => Effect::Close,
            _ => {
                self.screen = Screen::Home;
                self.selection = 0;
                Effect::None
            }
        }
    }

    fn open_selection(&mut self) -> Effect {
        let Some(choice) = self.choices().get(self.selection).copied() else {
            return Effect::None;
        };
        match choice {
            Choice::Feature(feature) => {
                self.screen = Screen::Feature(feature);
                self.selection = 0;
                Effect::None
            }
            Choice::Settings(page) => Effect::Settings(Some(page)),
            Choice::SettingsHome => Effect::Settings(None),
            Choice::Inbox => Effect::Inbox,
            Choice::Sessions => Effect::Sessions,
            Choice::Window => Effect::Window,
            Choice::InstallLauncher => Effect::InstallLauncher,
            Choice::Setup => Effect::Setup,
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if matches!(self.screen, Screen::Tip) {
            self.step_tip(delta);
            return;
        }
        let count = self.choices().len();
        if count == 0 {
            return;
        }
        let current = self.selection.min(count - 1) as isize;
        let next = (current + delta).rem_euclid(count as isize) as usize;
        self.selection = next;
    }

    fn step_tip(&mut self, delta: isize) {
        let count = content::TIP_COUNT as isize;
        let next = (self.tip as isize + delta).rem_euclid(count) as usize;
        self.tip = next;
    }
}

fn flag(configuration: &BTreeMap<String, String>, key: &str) -> bool {
    configuration.get(key).is_some_and(|value| value == "true")
}

fn lines_of(value: Option<&String>) -> Vec<String> {
    value
        .map(|text| {
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn plain(ch: char) -> KeyWithModifier {
        KeyWithModifier {
            bare_key: BareKey::Char(ch),
            key_modifiers: BTreeSet::new(),
        }
    }

    fn bare(key: BareKey) -> KeyWithModifier {
        KeyWithModifier {
            bare_key: key,
            key_modifiers: BTreeSet::new(),
        }
    }

    fn ctrl(ch: char) -> KeyWithModifier {
        let mut key_modifiers = BTreeSet::new();
        key_modifiers.insert(KeyModifier::Ctrl);
        KeyWithModifier {
            bare_key: BareKey::Char(ch),
            key_modifiers,
        }
    }

    fn config(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn release_notes_keep_the_home_list() {
        let about = About::from_config(&config(&[("is_release_notes", "true")]), 0);
        assert!(about.release_notes);
        assert_eq!(about.screen, Screen::Home);
        assert_eq!(about.title(), "About > Release Notes");
        assert_eq!(about.choices().len(), 5);
    }

    #[test]
    fn a_startup_tip_opens_on_a_tip_and_escape_closes_it() {
        let mut about = About::from_config(&config(&[("is_startup_tip", "true")]), 3);
        assert_eq!(about.screen, Screen::Tip);
        assert_eq!(about.tip, 3);
        assert_eq!(about.on_key(&bare(BareKey::Esc)), Effect::Close);
    }

    #[test]
    fn the_desktop_tip_is_tip_13() {
        let about = About::from_config(
            &config(&[("is_startup_tip", "true"), ("desktop_tip", "true")]),
            99,
        );
        assert_eq!(about.tip, content::DESKTOP_TIP);
    }

    #[test]
    fn question_mark_opens_tips_and_escape_returns_home() {
        let mut about = About::default();
        about.on_key(&plain('?'));
        assert_eq!(about.screen, Screen::Tip);
        assert_eq!(about.on_key(&bare(BareKey::Esc)), Effect::None);
        assert_eq!(about.screen, Screen::Home);
    }

    #[test]
    fn enter_opens_the_selected_page() {
        let mut about = About::default();
        about.on_key(&bare(BareKey::Down));
        assert_eq!(about.on_key(&bare(BareKey::Enter)), Effect::None);
        assert_eq!(about.screen, Screen::Feature(Feature::Inbox));
    }

    #[test]
    fn browsing_tips_wraps() {
        let mut about = About {
            screen: Screen::Tip,
            ..About::default()
        };
        about.on_key(&bare(BareKey::Up));
        assert_eq!(about.tip, content::TIP_COUNT - 1);
    }

    #[test]
    fn ctrl_c_on_a_tip_hides_startup_tips() {
        let mut about = About {
            screen: Screen::Tip,
            ..About::default()
        };
        assert_eq!(about.on_key(&ctrl('c')), Effect::HideTips);
    }

    #[test]
    fn repair_yes_no_and_never() {
        let mut about = About::from_config(
            &config(&[("page", "repair"), ("missing", "old"), ("current", "new")]),
            0,
        );
        assert!(matches!(about.screen, Screen::Repair { .. }));
        assert_eq!(about.on_key(&plain('y')), Effect::Repair(RepairAnswer::Yes));
        assert_eq!(about.on_key(&plain('n')), Effect::Repair(RepairAnswer::No));
        assert_eq!(
            about.on_key(&plain('v')),
            Effect::Repair(RepairAnswer::Never)
        );
        assert_eq!(about.on_key(&bare(BareKey::Esc)), Effect::Close);
    }

    #[test]
    fn welcome_escape_closes() {
        let mut about = About::from_config(&config(&[("page", "window_welcome")]), 0);
        assert!(matches!(about.screen, Screen::Welcome { .. }));
        assert_eq!(about.on_key(&bare(BareKey::Esc)), Effect::Close);
    }

    #[test]
    fn a_window_key_needs_a_session_outside_the_desktop_app() {
        let mut about = About {
            screen: Screen::Feature(Feature::Terminal),
            ..About::default()
        };
        assert_eq!(about.on_key(&plain('w')), Effect::None);
        about.session_name = Some("demo".to_owned());
        assert_eq!(about.on_key(&plain('w')), Effect::Window);
        about.in_desktop = true;
        assert_eq!(about.on_key(&plain('w')), Effect::None);
    }
}
