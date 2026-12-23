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
    pointer: Option<(usize, usize)>,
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
    let hover_x = pointer.and_then(|(y, x)| (y == bar_y).then_some(x));
    let (bar, bar_hits) = key_bar(&about.bars(), cols, chrome, hover_x);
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

struct Piece {
    text: String,
    key: bool,
    bar: Option<Bar>,
}

fn key_bar(
    bars: &[(Bar, &str, &str)],
    cols: usize,
    chrome: &Chrome,
    hover_x: Option<usize>,
) -> (String, Vec<(usize, usize, Bar)>) {
    let drawn = fit_bar(bars, cols);
    let pieces = pieces_of(&drawn);
    let hover = hover_x.and_then(|column| click_at(&pieces, column));
    let grouped = hover.is_some_and(|bar| labeled(&pieces, bar));
    let mut hits = Vec::new();
    let mut out = String::new();
    let mut x = 0usize;
    for piece in &pieces {
        let width = UnicodeWidthStr::width(piece.text.as_str());
        if x + width > cols && x > 0 {
            break;
        }
        if let Some(bar) = piece.bar {
            if let Some((_, end, last)) = hits.last_mut() {
                if *last == bar && *end == x {
                    *end = x + width;
                } else {
                    hits.push((x, x + width, bar));
                }
            } else {
                hits.push((x, x + width, bar));
            }
        }
        let hot = piece.bar.is_some() && piece.bar == hover;
        let (fg, bg) = button_colors(piece.key, hot, grouped, chrome);
        out.push_str(&paint_plain(&piece.text, fg, bg, width));
        x += width;
    }
    if x < cols {
        out.push_str(&paint_plain("", chrome.ctrl, chrome.bar, cols - x));
    }
    (out, hits)
}

fn pieces_of(drawn: &[(Bar, String, String)]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut previous_key_only = false;
    for (index, (bar, key, label)) in drawn.iter().enumerate() {
        if label.is_empty() {
            if previous_key_only {
                pieces.push(Piece {
                    text: "  ".to_owned(),
                    key: false,
                    bar: None,
                });
            } else if index > 0 {
                pieces.push(Piece {
                    text: " ".to_owned(),
                    key: false,
                    bar: None,
                });
            }
            pieces.push(Piece {
                text: key.clone(),
                key: true,
                bar: Some(*bar),
            });
            previous_key_only = true;
            continue;
        }
        if previous_key_only {
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: None,
            });
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: Some(*bar),
            });
        } else {
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: Some(*bar),
            });
        }
        pieces.push(Piece {
            text: key.clone(),
            key: true,
            bar: Some(*bar),
        });
        pieces.push(Piece {
            text: format!(" {label} "),
            key: false,
            bar: Some(*bar),
        });
        previous_key_only = false;
    }
    pieces
}

fn click_at(pieces: &[Piece], column: usize) -> Option<Bar> {
    let mut x = 0usize;
    for piece in pieces {
        let width = UnicodeWidthStr::width(piece.text.as_str());
        if column >= x && column < x + width {
            return piece.bar;
        }
        x += width;
    }
    None
}

fn labeled(pieces: &[Piece], bar: Bar) -> bool {
    pieces
        .iter()
        .any(|piece| piece.bar == Some(bar) && !piece.key && piece.text.chars().any(|ch| ch != ' '))
}

/// A labeled button on hover is one reversed click. A key with no label
/// inverts onto the bar so the pointer shows which shortcut it is on.
fn button_colors(key: bool, hot: bool, grouped: bool, chrome: &Chrome) -> (Ink, Ink) {
    if hot && grouped {
        return (chrome.dark, chrome.light);
    }
    if key && hot {
        return (chrome.light, chrome.dark);
    }
    if key {
        (chrome.dark, chrome.light)
    } else {
        (chrome.light, chrome.bar)
    }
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
    pieces_of(bars)
        .iter()
        .map(|piece| UnicodeWidthStr::width(piece.text.as_str()))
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
        let frame = paint(&about, &Chrome::default(), 16, 40, None, None);
        assert!(frame.hits.iter().any(|hit| hit.act == Act::Choice(0)));
        let joined = frame.lines.join("\n");
        assert!(joined.contains("Terminal"));
        assert!(joined.contains("ENTER"));
    }

    #[test]
    fn a_clipped_url_stays_a_link() {
        let frame = paint(&About::default(), &Chrome::default(), 20, 40, None, None);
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
        let frame = paint(&about, &Chrome::default(), 5, 40, None, None);
        assert!(frame.hits.iter().any(|hit| hit.act == Act::Choice(4)));
        assert!(!frame.hits.iter().any(|hit| hit.act == Act::Choice(0)));
    }

    fn visible(rendered: &str) -> String {
        let mut out = String::new();
        let mut chars = rendered.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' {
                if chars.peek() == Some(&'[') {
                    chars.next();
                    for next in chars.by_ref() {
                        if next.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
                continue;
            }
            out.push(ch);
        }
        out
    }

    fn bar_hit(frame: &Frame, bar: Bar) -> &Hit {
        frame
            .hits
            .iter()
            .find(|hit| hit.act == Act::Bar(bar))
            .expect("bar hit")
    }

    #[test]
    fn a_labeled_button_keeps_the_label_on_the_bar() {
        let frame = paint(&About::default(), &Chrome::default(), 16, 72, None, None);
        let bar = frame.lines.last().unwrap();
        let up = bar_hit(&frame, Bar::Up);
        let open = bar_hit(&frame, Bar::Open);
        assert_eq!(up.x0, 0);
        assert_eq!(open.x0, UnicodeWidthStr::width(" ↑ Move  ↓ Move "));
        assert!(visible(bar).starts_with(" ↑ Move  ↓ Move  ENTER Open "));
        assert!(bar.contains("\u{1b}[38;5;16;48;5;245mENTER"));
        assert!(bar.contains("\u{1b}[38;5;245;48;5;16m Open "));
        assert!(!bar.contains("\u{1b}[38;5;16;48;5;245m ENTER Open "));
    }

    #[test]
    fn hover_reverses_the_whole_labeled_button() {
        let idle = paint(&About::default(), &Chrome::default(), 16, 72, None, None);
        let open = bar_hit(&idle, Bar::Open);
        let hot = paint(
            &About::default(),
            &Chrome::default(),
            16,
            72,
            None,
            Some((15, open.x0)),
        );
        let idle_bar = idle.lines.last().unwrap();
        let hot_bar = hot.lines.last().unwrap();
        assert!(idle_bar.contains("\u{1b}[38;5;245;48;5;16m Open "));
        assert!(hot_bar.contains("\u{1b}[38;5;16;48;5;245m Open "));
        assert!(hot_bar.contains("\u{1b}[38;5;16;48;5;245mENTER"));
        assert!(hot_bar.contains("\u{1b}[38;5;245;48;5;16m Move "));
        assert_eq!(open.x1 - open.x0, " ENTER Open ".len());
    }

    #[test]
    fn a_key_without_a_label_reverses_only_the_glyph() {
        let idle = paint(&About::default(), &Chrome::default(), 16, 24, None, None);
        let bar = idle.lines.last().unwrap();
        let enter = bar_hit(&idle, Bar::Open);
        assert_eq!(enter.x1 - enter.x0, "ENTER".len());
        assert!(bar.contains("\u{1b}[38;5;16;48;5;245mENTER"));
        assert!(!bar.contains("\u{1b}[38;5;16;48;5;245m ENTER "));
        let hot = paint(
            &About::default(),
            &Chrome::default(),
            16,
            24,
            None,
            Some((15, enter.x0)),
        );
        let hot_bar = hot.lines.last().unwrap();
        assert!(hot_bar.contains("\u{1b}[38;5;245;48;5;16mENTER"));
        assert!(visible(bar).contains("ENTER"));
    }

    #[test]
    fn a_labeled_button_after_an_unnamed_key_keeps_one_hit() {
        let about = About {
            screen: Screen::Tip,
            ..About::default()
        };
        let frame = paint(&about, &Chrome::default(), 16, 24, None, None);
        let back = bar_hit(&frame, Bar::Back);
        let text = visible(frame.lines.last().unwrap());
        assert!(text.contains("ESC Back"), "{text}");
        assert_eq!(back.x1 - back.x0, " ESC Back ".len());
        assert_eq!(
            frame
                .hits
                .iter()
                .filter(|hit| hit.act == Act::Bar(Bar::Back))
                .count(),
            1
        );
    }
}
