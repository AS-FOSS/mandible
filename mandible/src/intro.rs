//! The intro `mandible mandible` plays before opening mandible's own page:
//! one wave through the wordmark, drawn inside the TUI's screen.
//!
//! Each frame is laid out for the window it is drawn in. A line wider than
//! the window would wrap and push the next frame down, so a window too small
//! for every layout plays nothing.

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use mandible_tui::{app::App, glyphs, style, terminal::Term};
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::Paragraph;
use std::time::{Duration, Instant};

/// The wordmark, one entry per letter, each a block of equal-height rows.
/// Block elements are in effectively every monospace font.
const LETTERS: &[&[&str]] = &[
    &[
        "                ",
        "                ",
        " █████████████  ",
        "▒▒███▒▒███▒▒███ ",
        " ▒███ ▒███ ▒███ ",
        " ▒███ ▒███ ▒███ ",
        " █████▒███ █████",
        "▒▒▒▒▒ ▒▒▒ ▒▒▒▒▒ ",
    ],
    &[
        "          ",
        "          ",
        "  ██████  ",
        " ▒▒▒▒▒███ ",
        "  ███████ ",
        " ███▒▒███ ",
        "▒▒████████",
        " ▒▒▒▒▒▒▒▒ ",
    ],
    &[
        "           ",
        "           ",
        " ████████  ",
        "▒▒███▒▒███ ",
        " ▒███ ▒███ ",
        " ▒███ ▒███ ",
        " ████ █████",
        "▒▒▒▒ ▒▒▒▒▒ ",
    ],
    &[
        "     █████",
        "    ▒▒███ ",
        "  ███████ ",
        " ███▒▒███ ",
        "▒███ ▒███ ",
        "▒███ ▒███ ",
        "▒▒████████",
        " ▒▒▒▒▒▒▒▒ ",
    ],
    &[
        "  ███ ",
        " ▒▒▒  ",
        " ████ ",
        "▒▒███ ",
        " ▒███ ",
        " ▒███ ",
        " █████",
        "▒▒▒▒▒ ",
    ],
    &[
        " █████    ",
        "▒▒███     ",
        " ▒███████ ",
        " ▒███▒▒███",
        " ▒███ ▒███",
        " ▒███ ▒███",
        " ████████ ",
        "▒▒▒▒▒▒▒▒  ",
    ],
    &[
        " ████ ",
        "▒▒███ ",
        " ▒███ ",
        " ▒███ ",
        " ▒███ ",
        " ▒███ ",
        " █████",
        "▒▒▒▒▒ ",
    ],
    &[
        "         ",
        "         ",
        "  ██████ ",
        " ███▒▒███",
        "▒███████ ",
        "▒███▒▒▒  ",
        "▒▒██████ ",
        " ▒▒▒▒▒▒  ",
    ],
];

/// Vertical offset per animation step. 4 is resting, 0 is the peak; the
/// values between are what make the letter glide rather than jump.
const TRAJECTORY: &[usize] = &[4, 3, 2, 1, 0, 0, 1, 2, 3, 4];
/// Ticks each letter lags behind the one before it, which is what turns
/// eight independent hops into one wave travelling along the word.
const LETTER_DELAY: usize = 2;
const LETTER_HEIGHT: usize = 8;
/// The resting offset, and so the room a letter needs above it.
const REST: usize = 4;
const TICK: Duration = Duration::from_millis(50);
/// Ticks the wordmark stays at rest before the page opens.
const HOLD: usize = 6;

/// How the wordmark is set: letters per row, and columns between letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Setting {
    /// First and one-past-last letter of each row.
    rows: &'static [(usize, usize)],
    gap: usize,
}

const ONE_ROW: &[(usize, usize)] = &[(0, 8)];
const TWO_ROWS: &[(usize, usize)] = &[(0, 3), (3, 8)];

impl Setting {
    fn row_width(self, (first, end): (usize, usize)) -> usize {
        let ink: usize = LETTERS[first..end].iter().map(|l| letter_width(l)).sum();
        ink + self.gap * (end - first - 1)
    }

    fn width(self) -> usize {
        let widths = self.rows.iter().map(|row| self.row_width(*row));
        widths.max().unwrap_or(0)
    }

    fn height(self) -> usize {
        self.rows.len() * (LETTER_HEIGHT + REST)
    }
}

/// The roomiest setting that fits the window: one row, then two.
fn fit(width: usize, height: usize) -> Option<Setting> {
    [ONE_ROW, TWO_ROWS]
        .into_iter()
        .flat_map(|rows| [2, 1, 0].map(|gap| Setting { rows, gap }))
        .find(|setting| setting.width() <= width && setting.height() <= height)
}

fn letter_width(letter: &[&str]) -> usize {
    letter[0].chars().count()
}

/// Each letter's offset at `tick`.
fn offsets(tick: usize) -> Vec<usize> {
    (0..LETTERS.len())
        .map(|i| {
            let local = tick.checked_sub(i * LETTER_DELAY);
            let step = local.and_then(|local| TRAJECTORY.get(local));
            step.copied().unwrap_or(REST)
        })
        .collect()
}

/// One frame, every line exactly `setting.width()` columns.
fn frame(setting: Setting, offsets: &[usize]) -> Vec<String> {
    let mut lines = Vec::with_capacity(setting.height());
    for &(first, end) in setting.rows {
        let indent = " ".repeat((setting.width() - setting.row_width((first, end))) / 2);
        for y in 0..LETTER_HEIGHT + REST {
            let cells: Vec<String> = (first..end)
                .map(|i| match y.checked_sub(offsets[i]) {
                    Some(line) if line < LETTER_HEIGHT => LETTERS[i][line].to_string(),
                    _ => " ".repeat(letter_width(LETTERS[i])),
                })
                .collect();
            let line = format!("{indent}{}", cells.join(&" ".repeat(setting.gap)));
            lines.push(format!("{line:<width$}", width = setting.width()));
        }
    }
    lines
}

/// Play the wave once. Any key ends it early; `false` means the key asked
/// to quit. Plays nothing where the block elements cannot be drawn.
pub fn play(term: &mut Term, app: &App) -> std::io::Result<bool> {
    if app.glyphs != glyphs::UNICODE {
        return Ok(true);
    }
    let ticks = (LETTERS.len() - 1) * LETTER_DELAY + TRAJECTORY.len() + HOLD;
    for tick in 0..ticks {
        let size = term.size()?;
        let Some(setting) = fit(size.width.into(), size.height.into()) else {
            return Ok(true);
        };
        let lines = frame(setting, &offsets(tick));
        term.draw(|f| {
            // The window may have shrunk since `size` was read.
            let area = centred(setting, f.area());
            let text = Text::from_iter(lines.iter().map(|line| Line::from(line.as_str())));
            f.render_widget(Paragraph::new(text).style(style::accent(app.palette)), area);
        })?;
        if let Some(keep_going) = key_within(TICK)? {
            return Ok(keep_going);
        }
    }
    Ok(true)
}

fn centred(setting: Setting, window: Rect) -> Rect {
    let width = (setting.width() as u16).min(window.width);
    let height = (setting.height() as u16).min(window.height);
    Rect {
        x: window.x + (window.width - width) / 2,
        y: window.y + (window.height - height) / 2,
        width,
        height,
    }
}

/// Wait out one tick. `Some(false)` for a key that quits, `Some(true)` for
/// any other key; mouse and resize events do not cut the tick short.
fn key_within(tick: Duration) -> std::io::Result<Option<bool>> {
    let end = Instant::now() + tick;
    while event::poll(end.saturating_duration_since(Instant::now()))? {
        if let Event::Key(key) = event::read()? {
            let ctrl_c = key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('c' | 'C'));
            let quit = ctrl_c || matches!(key.code, KeyCode::Char('q' | 'Q'));
            return Ok(Some(!quit));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter block is the same height, so a row index means the
    /// same thing across all of them — the animation shears the wordmark
    /// apart otherwise.
    #[test]
    fn letter_blocks_are_uniform_height() {
        for (i, letter) in LETTERS.iter().enumerate() {
            assert_eq!(
                letter.len(),
                LETTER_HEIGHT,
                "letter {i} is the wrong height"
            );
        }
    }

    /// Each letter's rows are equal width, so a letter lifted out of the
    /// canvas leaves a hole exactly its own size and the ones beside it
    /// don't slide sideways mid-wave.
    #[test]
    fn each_letter_has_uniform_row_width() {
        for (i, letter) in LETTERS.iter().enumerate() {
            let w = letter[0].chars().count();
            for (r, row) in letter.iter().enumerate() {
                assert_eq!(row.chars().count(), w, "letter {i} row {r} is ragged");
            }
        }
    }

    /// No line of any frame is wider or taller than the window it is for,
    /// at every window size: a wider one wraps and the wordmark drifts.
    #[test]
    fn every_frame_fits_its_window() {
        for width in 1..100 {
            for height in [11, 12, 23, 24, 40] {
                let Some(setting) = fit(width, height) else {
                    continue;
                };
                for tick in 0..30 {
                    let lines = frame(setting, &offsets(tick));
                    assert!(lines.len() <= height, "{width}x{height}");
                    for line in lines {
                        assert_eq!(line.chars().count(), setting.width());
                        assert!(line.chars().count() <= width, "{width}x{height}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_narrow_window_gets_a_tighter_then_a_two_row_wordmark() {
        let setting = |width| fit(width, 30).map(|s| (s.rows.len(), s.gap));
        assert_eq!(setting(92), Some((1, 2)));
        assert_eq!(setting(80), Some((1, 0)));
        assert_eq!(setting(77), Some((2, 2)));
        assert_eq!(setting(41), Some((2, 0)));
        assert_eq!(setting(40), None);
    }

    /// The word is flat before the wave and after it, and lifted between.
    #[test]
    fn the_wave_starts_and_ends_at_rest() {
        let rest = vec![REST; LETTERS.len()];
        let last = (LETTERS.len() - 1) * LETTER_DELAY + TRAJECTORY.len();
        assert_eq!(offsets(0), rest);
        assert_eq!(offsets(last), rest);
        assert!((0..last).any(|tick| offsets(tick).contains(&0)));
    }
}
