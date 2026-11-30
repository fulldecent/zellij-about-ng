//! Words for the about window.
//!
//! The pages and tips follow the built-in about plugin in Zellij 0.46.1.
//! `default-plugins/about` at that tag is the source of the sentences.

use zellij_tile::prelude::desktop_integration::{window_welcome_points, REMOTE_WARNING};

pub const TIP_COUNT: usize = 17;
pub const DESKTOP_TIP: usize = 12;
pub const SPONSOR: &str = "https://github.com/sponsors/imsnif";
pub const INTEGRATIONS: &str = "https://zellij.dev/documentation/inbox-integrations.html";
pub const HOME_MANAGER: &str =
    "If your config file comes from home-manager, set this through programs.zellij.settings.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    Terminal,
    Inbox,
    Previews,
    Mouse,
    Settings,
}

pub const FEATURES: [Feature; 5] = [
    Feature::Terminal,
    Feature::Inbox,
    Feature::Previews,
    Feature::Mouse,
    Feature::Settings,
];

impl Feature {
    pub fn label(self) -> &'static str {
        match self {
            Feature::Terminal => "Terminal",
            Feature::Inbox => "Inbox",
            Feature::Previews => "Session Previews",
            Feature::Mouse => "Mouse",
            Feature::Settings => "Settings",
        }
    }

    pub fn crumb(self) -> &'static str {
        match self {
            Feature::Terminal => "Terminal",
            Feature::Inbox => "Inbox",
            Feature::Previews => "Previews",
            Feature::Mouse => "Mouse",
            Feature::Settings => "Settings",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rich {
    pub text: String,
    pub url: Option<String>,
}

fn text(text: impl Into<String>) -> Rich {
    Rich {
        text: text.into(),
        url: None,
    }
}

fn link(prefix: &str, url: &'static str) -> Rich {
    Rich {
        text: format!("{prefix}{url}"),
        url: Some(url.to_owned()),
    }
}

pub fn changelog_url(version: &str) -> String {
    format!("https://github.com/zellij-org/zellij/releases/tag/v{version}")
}

pub fn session_keys(locked: bool, key: &str) -> String {
    if locked {
        format!("Ctrl g + o + {key}")
    } else {
        format!("Ctrl o + {key}")
    }
}

pub fn pane_keys(locked: bool, key: &str) -> String {
    if locked {
        format!("Ctrl g + p + {key}")
    } else {
        format!("Ctrl p + {key}")
    }
}

fn scroll_keys(locked: bool) -> &'static str {
    if locked {
        "Ctrl g + s + e"
    } else {
        "Ctrl s + e"
    }
}

pub fn home_intro(version: &str, release_notes: bool) -> String {
    if release_notes {
        format!("Welcome to Zellij {version}.")
    } else {
        format!("Zellij {version}")
    }
}

pub fn feature_body(feature: Feature, locked: bool) -> Vec<Rich> {
    match feature {
        Feature::Terminal => vec![
            text("Zellij can also be your terminal. You get a native multiplexer inside a desktop application. Zellij can still run inside another terminal, and sessions can be shared between the two and remotely."),
            text(""),
            text("Try it out:"),
            text("zellij terminal"),
            text(""),
            text("Install it on your desktop and tray:"),
            text("zellij setup --install-desktop-entry"),
            text(""),
            text(REMOTE_WARNING),
        ],
        Feature::Inbox => vec![
            text("Zellij includes an attention system in an inbox. Programs and shells can request your attention, and you can follow a running program to find out when it is done or has errored."),
            text(""),
            text("The inbox works with the desktop terminal and the system tray."),
            link("For programs that need a hook, see ", INTEGRATIONS),
            text(""),
            text(format!(
                "Open the inbox with {}.",
                session_keys(locked, "i")
            )),
        ],
        Feature::Previews => vec![
            text("The session manager shows a live view of each session. You can see the panes and type a command without switching sessions."),
            text(""),
            text("The desktop client and the tray icon show the same list, so you can browse sessions without opening a terminal."),
            text(""),
            text(format!(
                "Open the session manager with {}.",
                session_keys(locked, "w")
            )),
        ],
        Feature::Mouse => vec![
            text("The right-click menu is configurable. The items depend on whether the click lands on a terminal pane, a tab, or a stack title."),
            text(""),
            text("Ctrl+dragging the mouse creates a floating pane."),
        ],
        Feature::Settings => vec![
            text("The settings screen changes behavior and appearance without hunting through the configuration file."),
            text(""),
            text("The configuration file still works. The settings screen is its user interface, and it keeps comments and formatting when it saves."),
        ],
    }
}

pub fn welcome_lines(only_missing: bool, missing: &[String]) -> Vec<Rich> {
    let mut lines: Vec<Rich> = window_welcome_points(only_missing)
        .into_iter()
        .map(text)
        .collect();
    if !lines.is_empty() && !missing.is_empty() {
        lines.push(text(""));
    }
    lines.extend(missing.iter().cloned().map(text));
    lines
}

pub fn welcome_title(only_missing: bool) -> &'static str {
    if only_missing {
        "Something is missing on this desktop"
    } else {
        "Welcome to the Zellij terminal"
    }
}

pub fn repair_lines(missing: &str, current: &str) -> Vec<Rich> {
    vec![
        text(format!(
            "Your Zellij launcher points to {missing}, which no longer exists. Point it at this copy ({current})?"
        )),
        text(""),
        text("The built-in about plugin applies this change. This copy cannot."),
    ]
}

pub fn tip_lines(index: usize, locked: bool) -> Vec<Rich> {
    let index = index % TIP_COUNT;
    let mut lines = match index {
        0 => vec![
            text("The Zellij screencasts show basic usage, layouts, and sessions."),
            link("Follow this link: ", "https://zellij.dev/screencasts"),
        ],
        1 => vec![
            text("You can open the terminal contents in your $EDITOR, search them, copy them, or save them."),
            text(""),
            text(format!(
                "While a terminal pane is focused: {}",
                scroll_keys(locked)
            )),
        ],
        2 => vec![
            text("Want a floating pane to be bigger?"),
            text("Switch to the enlarged layout with Alt ] while that pane is focused."),
            text(""),
            link("Please support the Zellij developer: ", SPONSOR),
        ],
        3 => vec![
            text("A floating pane can be pinned so it stays visible when floating panes are hidden."),
            text(""),
            text("Pin it with a click on its top right corner, or with the pane key."),
            text(format!("That key is {}.", pane_keys(locked, "i"))),
            text(""),
            text("A pinned pane can tail a log or show compiler output while you work in other panes."),
        ],
        4 => vec![
            text("Panes can be resized into stacks."),
            text(""),
            text("Hide this window with Alt f. Open four or five panes with Alt n. Press Alt + until a pane is full screen, then Alt - until you are back. Alt [ and Alt ] snap back to the built-in layouts."),
            text(""),
            text("Add stacked_resize false to the configuration to turn this off."),
            link(
                "For more details, see ",
                "https://zellij.dev/tutorials/stacked-resize",
            ),
        ],
        5 => vec![
            text("If Zellij keys collide with another application, the non-colliding preset moves them behind a leader."),
            text(""),
            text(format!(
                "Open settings with {}, press Tab until Change Mode Behavior, then select the non-colliding preset.",
                session_keys(locked, "c")
            )),
            link(
                "For more details, see ",
                "https://zellij.dev/tutorials/colliding-keybindings",
            ),
        ],
        6 => vec![
            text("Want to change the colors?"),
            link(
                "Built-in themes: ",
                "https://zellij.dev/documentation/theme-list",
            ),
            link("Create a theme: ", "https://zellij.dev/documentation/themes"),
            text(""),
            link("Please support the Zellij developer: ", SPONSOR),
        ],
        7 => vec![text(
            "Alt and an arrow, or Alt and h j k l, moves focus. Past the left or right edge, focus moves to the next or previous tab.",
        )],
        8 => vec![
            link(
                "Plugins, integrations, and tutorials from the community: ",
                "https://github.com/zellij-org/awesome-zellij",
            ),
            text(""),
            link("Discord: ", "https://discord.com/invite/CrUAFH3"),
            link(
                "Matrix: ",
                "https://matrix.to/#/#zellij_general:matrix.org",
            ),
        ],
        9 => vec![
            text("The session manager attaches to a running session, resurrects a saved one, and starts a new one."),
            text(""),
            text(format!("Open it with {}.", session_keys(locked, "w"))),
            text("zellij -l welcome uses the same plugin as a welcome screen."),
        ],
        10 => vec![text(
            "Alt [ and Alt ] change the arrangement of the panes on screen. That applies to tiled panes or floating panes, whichever is visible. Resizing or splitting breaks out of the arrangement. Press the keys again to snap back. The top right corner of the screen shows that status.",
        )],
        11 => vec![
            text("Plugins can be loaded, reloaded, and tracked from the plugin manager."),
            text(""),
            text(format!("Open it with {}.", session_keys(locked, "p"))),
            link(
                "To learn more about plugins: ",
                "https://zellij.dev/documentation/plugins",
            ),
        ],
        12 => vec![
            text("Zellij can run as its own app: zellij terminal"),
            text("It has a tray icon and desktop notifications, and closing a window keeps its session running. The launcher menu has Show Inbox and Show Sessions. Setup Zellij can make Zellij the default terminal."),
            text(REMOTE_WARNING),
        ],
        13 => vec![
            text(format!(
                "Press {} to open the inbox: everything that needs you, in every session. Preview a pane, reply to it, or go there.",
                session_keys(locked, "i")
            )),
            text(format!(
                "{} jumps to the next item.",
                session_keys(locked, "n")
            )),
        ],
        14 => {
            let mute = pane_keys(locked, "u");
            let ignore = pane_keys(locked, "g");
            let watch = pane_keys(locked, "v");
            vec![
                text("Too many notifications from one pane?"),
                text(format!(
                    "{mute} mutes it, {ignore} ignores its output, and {watch} watches it: you hear about every pause in its output."
                )),
            ]
        },
        15 => vec![
            text("zellij run --notify -- cargo build"),
            text("runs a command in a new pane and tells you when it finishes, even from another tab or another session."),
        ],
        16 => vec![
            text(format!(
                "{} returns to the previous session.",
                session_keys(locked, "Tab")
            )),
            text(format!(
                "{} and {} step through recent sessions.",
                session_keys(locked, "Left"),
                session_keys(locked, "Right")
            )),
            text(format!(
                "{} jumps to the next one that needs you.",
                session_keys(locked, "n")
            )),
        ],
        _ => vec![text("")],
    };
    if lines.last().is_some_and(|line| line.text.is_empty()) {
        lines.pop();
    }
    lines
}

pub fn tip_heading(index: usize) -> String {
    format!("Tip {} of {TIP_COUNT}", index % TIP_COUNT + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tip_has_a_sentence() {
        for index in 0..TIP_COUNT {
            let lines = tip_lines(index, false);
            assert!(
                lines.iter().any(|line| !line.text.is_empty()),
                "tip {index}"
            );
        }
    }

    #[test]
    fn a_locked_session_key_uses_the_leader() {
        assert_eq!(session_keys(true, "w"), "Ctrl g + o + w");
        assert_eq!(session_keys(false, "w"), "Ctrl o + w");
    }
}
