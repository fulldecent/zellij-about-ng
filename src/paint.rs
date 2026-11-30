//! The about window: prose, a selectable list, links, and one key row.

use unicode_width::UnicodeWidthStr;
use zellij_tile::prelude::Text;

use crate::chrome::{Chrome, Ink};
use crate::content::{self, Rich};
use crate::model::{About, Bar, Screen};

pub struct Hit {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub act: Act,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Choice(usize),
    Bar(Bar),
}

pub struct Frame {
    pub lines: Vec<String>,
    pub hits: Vec<Hit>,
    pub overlay: Vec<(Text, usize, usize)>,
}

pub fn paint(
    about: &About,
    chrome: &Chrome,
    rows: usize,
    cols: usize,
    notice: Option<&str>,
) -> Frame {
    let mut lines = vec![String::new(); rows];
    let mut hits = Vec::new();
    let mut overlay = Vec::new();
    if rows == 0 || cols == 0 {
        return Frame {
            lines,
            hits,
            overlay,
        };
    }
    let footer = 1.min(rows);
    let body_rows = rows - footer;
    let choices = about.choices();
    let selected = if choices.is_empty() {
        None
    } else {
        Some(about.selection.min(choices.len() - 1))
    };
    let prose = prose_rows(about, chrome, cols, notice);
    let (prose_take, choice_room) = fit_prose_and_choices(prose.len(), choices.len(), body_rows);
    let mut y = 0usize;
    for row in prose.into_iter().take(prose_take) {
        put(&mut lines, y, row.line);
        if let Some(text) = row.link {
            overlay.push((text, 0, y));
        }
        y += 1;
    }
    let start = selected
        .map(|index| window_start(choices.len(), index, choice_room))
        .unwrap_or(0);
    for (index, choice) in choices.iter().enumerate().skip(start).take(choice_room) {
        let on = selected == Some(index);
        let (fg, bg) = if on {
            (chrome.selected_fg, chrome.selected_bg)
        } else {
            (chrome.ctrl, chrome.bar)
        };
        put(&mut lines, y, paint_plain(choice.label(), fg, bg, cols));
        hits.push(Hit {
            y,
            x0: 0,
            x1: cols,
            act: Act::Choice(index),
        });
        y += 1;
    }
    let bar_y = rows - 1;
    let (bar, bar_hits) = key_bar(&about.bars(), cols, chrome);
    put(&mut lines, bar_y, bar);
    for (x0, x1, bar) in bar_hits {
        hits.push(Hit {
            y: bar_y,
            x0,
            x1,
            act: Act::Bar(bar),
        });
    }
    Frame {
        lines,
        hits,
        overlay,
    }
}

struct Row {
    line: String,
    link: Option<Text>,
}

fn prose_rows(about: &About, chrome: &Chrome, cols: usize, notice: Option<&str>) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(notice) = notice {
        for wrapped in wrap(notice, cols) {
            rows.push(Row {
                line: paint_plain(&wrapped, chrome.alt, chrome.bar, cols),
                link: None,
            });
        }
    }
    for rich in body(about) {
        if let Some(url) = &rich.url {
            let shown = fit(&rich.text, cols);
            let text = if shown.contains(url.as_str()) {
                Text::from(shown.clone()).link_substring(url.clone(), url.as_str())
            } else {
                Text::from(shown.clone()).link_all(url.clone())
            };
            rows.push(Row {
                line: paint_plain(&shown, chrome.alt, chrome.bar, cols),
                link: Some(text),
            });
            continue;
        }
        if rich.text.is_empty() {
            rows.push(Row {
                line: paint_plain("", chrome.ctrl, chrome.bar, cols),
                link: None,
            });
            continue;
        }
        for wrapped in wrap(&rich.text, cols) {
            rows.push(Row {
                line: paint_plain(&wrapped, chrome.ctrl, chrome.bar, cols),
                link: None,
            });
        }
    }
    if !rows.is_empty() && !about.choices().is_empty() {
        rows.push(Row {
            line: paint_plain("", chrome.ctrl, chrome.bar, cols),
            link: None,
        });
    }
    rows
}

fn fit_prose_and_choices(
    prose_len: usize,
    choice_count: usize,
    body_rows: usize,
) -> (usize, usize) {
    if prose_len + choice_count <= body_rows {
        return (prose_len, choice_count);
    }
    let choice_room = choice_count.min(body_rows);
    (body_rows.saturating_sub(choice_room), choice_room)
}

fn window_start(len: usize, selected: usize, room: usize) -> usize {
    if room == 0 || len <= room {
        return 0;
    }
    let max_start = len - room;
    selected.saturating_sub(room - 1).min(max_start)
}

fn body(about: &About) -> Vec<Rich> {
    match &about.screen {
        Screen::Home => {
            let mut lines = vec![
                Rich {
                    text: content::home_intro(&about.version, about.release_notes),
                    url: None,
                },
                Rich {
                    text: String::new(),
                    url: None,
                },
                Rich {
                    text: "What's new".to_owned(),
                    url: None,
                },
            ];
            lines.push(Rich {
                text: String::new(),
                url: None,
            });
            lines.push(changelog_line(&about.version));
            lines.push(Rich {
                text: format!("Support the developer: {}", content::SPONSOR),
                url: Some(content::SPONSOR.to_owned()),
            });
            lines
        }
        Screen::Feature(feature) => content::feature_body(*feature, about.locked),
        Screen::Tip => {
            let mut lines = vec![Rich {
                text: content::tip_heading(about.tip),
                url: None,
            }];
            lines.extend(content::tip_lines(about.tip, about.locked));
            lines
        }
        Screen::Welcome {
            only_missing,
            missing,
        } => {
            let mut lines = vec![Rich {
                text: content::welcome_title(*only_missing).to_owned(),
                url: None,
            }];
            lines.extend(content::welcome_lines(*only_missing, missing));
            lines
        }
        Screen::Repair { missing, current } => content::repair_lines(missing, current),
        Screen::Note { lines, .. } => lines
            .iter()
            .map(|line| Rich {
                text: line.clone(),
                url: None,
            })
            .collect(),
    }
}

fn changelog_line(version: &str) -> Rich {
    let url = content::changelog_url(version);
    Rich {
        text: format!("Changelog: {url}"),
        url: Some(url),
    }
}

fn key_bar(
    bars: &[(Bar, &str, &str)],
    cols: usize,
    chrome: &Chrome,
) -> (String, Vec<(usize, usize, Bar)>) {
    let drawn = fit_bar(bars, cols);
    let mut hits = Vec::new();
    let mut out = String::new();
    let mut x = 0usize;
    for (bar, key, label) in &drawn {
        let piece = if label.is_empty() {
            format!(" {key} ")
        } else {
            format!(" {key} {label} ")
        };
        let width = UnicodeWidthStr::width(piece.as_str());
        if x + width > cols && x > 0 {
            break;
        }
        hits.push((x, x + width, *bar));
        out.push_str(&paint_plain(&piece, chrome.dark, chrome.light, width));
        x += width;
    }
    if x < cols {
        out.push_str(&paint_plain("", chrome.ctrl, chrome.bar, cols - x));
    }
    (out, hits)
}

fn fit_bar(bars: &[(Bar, &str, &str)], cols: usize) -> Vec<(Bar, String, String)> {
    let full: Vec<(Bar, String, String)> = bars
        .iter()
        .map(|(bar, key, label)| (*bar, (*key).to_owned(), (*label).to_owned()))
        .collect();
    if bar_width(&full) <= cols {
        return full;
    }
    let short: Vec<(Bar, String, String)> = full
        .iter()
        .map(|(bar, key, label)| {
            let label = if label.len() > 4 {
                String::new()
            } else {
                label.clone()
            };
            (*bar, key.clone(), label)
        })
        .collect();
    if bar_width(&short) <= cols {
        return short;
    }
    full.into_iter()
        .map(|(bar, key, _)| (bar, key, String::new()))
        .collect()
}

fn bar_width(bars: &[(Bar, String, String)]) -> usize {
    bars.iter()
        .map(|(_, key, label)| {
            if label.is_empty() {
                UnicodeWidthStr::width(key.as_str()) + 2
            } else {
                UnicodeWidthStr::width(key.as_str()) + UnicodeWidthStr::width(label.as_str()) + 3
            }
        })
        .sum()
}

fn wrap(text: &str, cols: usize) -> Vec<String> {
    if cols == 0 {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut width = 0usize;
    for word in text.split(' ') {
        let word_width = UnicodeWidthStr::width(word);
        if width == 0 {
            current = word.to_owned();
            width = word_width;
            continue;
        }
        if width + 1 + word_width <= cols {
            current.push(' ');
            current.push_str(word);
            width += 1 + word_width;
        } else {
            lines.push(current);
            current = word.to_owned();
            width = word_width;
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

fn fit(text: &str, cols: usize) -> String {
    if UnicodeWidthStr::width(text) <= cols {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut width = 0usize;
    for ch in text.chars() {
        let next = UnicodeWidthStr::width(ch.encode_utf8(&mut [0; 4]));
        if width + next > cols {
            break;
        }
        out.push(ch);
        width += next;
    }
    out
}

fn paint_plain(text: &str, fg: Ink, bg: Ink, cols: usize) -> String {
    let pad = cols.saturating_sub(UnicodeWidthStr::width(text));
    format!(
        "\u{1b}[0m\u{1b}[{};{}m{text}{}\u{1b}[0m",
        fg.fg(),
        bg.bg(),
        " ".repeat(pad)
    )
}

fn put(lines: &mut [String], y: usize, text: String) {
    if let Some(line) = lines.get_mut(y) {
        *line = text;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_wrap_on_a_narrow_pane() {
        let lines = wrap("one two three", 7);
        assert_eq!(lines, vec!["one two".to_owned(), "three".to_owned()]);
    }

    #[test]
    fn the_home_list_is_a_click() {
        let about = About::default();
        let frame = paint(&about, &Chrome::default(), 16, 40, None);
        assert!(frame.hits.iter().any(|hit| hit.act == Act::Choice(0)));
        let joined = frame.lines.join("\n");
        assert!(joined.contains("Terminal"));
        assert!(joined.contains("ENTER"));
    }

    #[test]
    fn a_clipped_url_stays_a_link() {
        let frame = paint(&About::default(), &Chrome::default(), 20, 40, None);
        let url = content::changelog_url("");
        let hex: String = url.bytes().map(|byte| format!("{byte:02x}")).collect();
        let serialized = frame
            .overlay
            .iter()
            .map(|(text, _, _)| text.serialize())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(serialized.contains(&format!("l{hex}")));
        assert!(!frame.lines.join("\n").contains(&url));
    }

    #[test]
    fn the_selected_choice_stays_on_screen() {
        let about = About {
            selection: 4,
            ..About::default()
        };
        let frame = paint(&about, &Chrome::default(), 5, 40, None);
        assert!(frame.hits.iter().any(|hit| hit.act == Act::Choice(4)));
        assert!(!frame.hits.iter().any(|hit| hit.act == Act::Choice(0)));
    }
}
