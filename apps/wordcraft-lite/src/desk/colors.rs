//! The shared colour palette under a toolbar button, and the shared dialog for any other colour.
use ruztpi_dialog::{COLOR_HEIGHT, COLOR_WIDTH, ColorDialog, ColorOutcome, ColorPalette, Pick, highlight_colors, standard_colors};
use serde_json::{Value, json};
use wordcraft_doc::fill::Fill;
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{Highlight, Rgb};
use wordcraft_engine::cmd::objects::selected_or_text_box;

use super::canvas::{Canvas, R};
use super::chrome::Popup;
use super::{App, files};
use crate::Result;
use crate::lang::tr;

/// What a colour is chosen for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Paint {
    Text,
    Highlight,
    Fill,
    Line,
}

enum Board {
    Grid(ColorPalette),
    Any(ColorDialog),
}

pub(super) struct Colors {
    paint: Paint,
    board: Board,
    /// Marked in the palette, and where the dialog starts.
    current: Option<u32>,
    pub r: R,
    held: bool,
}

/// What a click or key came to.
enum Choice {
    Stay,
    Cancel,
    Take(Option<u32>),
    More,
}

impl From<Pick> for Choice {
    fn from(pick: Pick) -> Self {
        match pick {
            Pick::Stay => Self::Stay,
            Pick::Cancel => Self::Cancel,
            Pick::Color(c) => Self::Take(Some(c)),
            Pick::NoColor => Self::Take(None),
            Pick::More => Self::More,
        }
    }
}

impl From<ColorOutcome> for Choice {
    fn from(outcome: ColorOutcome) -> Self {
        match outcome {
            ColorOutcome::Stay => Self::Stay,
            ColorOutcome::Cancel => Self::Cancel,
            ColorOutcome::Accept(c) => Self::Take(Some(c)),
        }
    }
}

pub(super) fn hex(color: u32) -> String {
    format!("{color:06X}")
}

pub(super) fn parse(text: &str) -> Option<u32> {
    Rgb::parse(text).map(number)
}

fn number(c: Rgb) -> u32 {
    u32::from_be_bytes([0, c.0, c.1, c.2])
}

impl Colors {
    fn grid(paint: Paint, current: Option<u32>, below: R, window: R) -> Self {
        let grid = match paint {
            Paint::Highlight => ColorPalette::new(&highlight_colors(), 5, current).with_none(tr("No Highlight")),
            _ => ColorPalette::new(&standard_colors(), 8, current).with_more().with_none(tr(match paint {
                Paint::Fill => "No Fill",
                Paint::Line => "No Line",
                _ => "Automatic",
            })),
        };
        let (w, h) = grid.size();
        let y = if below.bottom() + h <= window.bottom() { below.bottom() } else { (below.y - h).max(0) };
        let r = R::new(below.x.min(window.right() - w).max(0), y, w, h);
        Self { paint, board: Board::Grid(grid), current, r, held: false }
    }

    fn any(paint: Paint, current: Option<u32>, window: R) -> Self {
        let r = files::framed(COLOR_WIDTH, COLOR_HEIGHT, window);
        Self { paint, board: Board::Any(ColorDialog::new(current.unwrap_or(0))), current, r, held: false }
    }

    fn inside(&self, x: i32, y: i32) -> (i32, i32) {
        match self.board {
            Board::Grid(_) => (x - self.r.x, y - self.r.y),
            Board::Any(_) => files::inside(self.r, x, y),
        }
    }

    fn key(&mut self, symbol: u32) -> Choice {
        match &mut self.board {
            Board::Grid(grid) => grid.key(symbol).into(),
            Board::Any(dialog) => dialog.key(symbol).into(),
        }
    }

    /// False when the press closes the palette. The dialog stays until it is answered.
    fn press(&mut self, x: i32, y: i32) -> bool {
        let (px, py) = self.inside(x, y);
        match &mut self.board {
            Board::Grid(_) => self.r.has(x, y),
            Board::Any(dialog) => {
                dialog.press(px, py);
                self.held = true;
                true
            }
        }
    }

    /// True when there is something new to show.
    fn motion(&mut self, x: i32, y: i32) -> bool {
        let (x, y) = self.inside(x, y);
        match &mut self.board {
            Board::Grid(grid) => grid.motion(x, y),
            Board::Any(dialog) => {
                if self.held {
                    dialog.motion(x, y);
                }
                self.held
            }
        }
    }

    fn release(&mut self, x: i32, y: i32) -> Choice {
        let (x, y) = self.inside(x, y);
        self.held = false;
        match &mut self.board {
            Board::Grid(grid) => grid.release(x, y).into(),
            Board::Any(dialog) => dialog.release(x, y).into(),
        }
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        match &mut self.board {
            Board::Grid(grid) => c.image(self.r, grid.render()),
            Board::Any(dialog) => {
                let r = files::frame(c, self.r, dialog.title());
                c.image(r, dialog.render());
            }
        }
    }
}

impl App {
    /// Drop the palette down from its toolbar button.
    pub(super) fn drop_colors(&mut self, paint: Paint, below: R) {
        let state = self.s.run("format.state", &json!({})).unwrap_or_default();
        let shown = |key: &str| state[key].as_str().and_then(parse);
        let shape = match selected_or_text_box(&self.s) {
            Some((_, InlineObject::Shape { fill, stroke, .. })) => Some((fill, stroke)),
            _ => None,
        };
        let current = match (paint, shape) {
            (Paint::Text, _) => shown("color"),
            (Paint::Highlight, _) => shown("highlight"),
            (Paint::Fill, Some((Some(Fill::Solid { color, .. }), _))) | (Paint::Line, Some((_, Some(color)))) => Some(number(color)),
            (Paint::Fill | Paint::Line, Some(_)) => None,
            (Paint::Fill, None) => self.ink.fill,
            (Paint::Line, None) => self.ink.line,
        };
        self.show_colors(Colors::grid(paint, current, below, self.c.bounds()));
    }

    fn show_colors(&mut self, colors: Colors) {
        self.mark(colors.r);
        self.popup = Some(Popup::Colors(Box::new(colors)));
    }

    fn colors(&mut self) -> Option<&mut Colors> {
        match &mut self.popup {
            Some(Popup::Colors(colors)) => Some(colors),
            _ => None,
        }
    }

    /// Each of these is false when no colours are open.
    pub(super) fn colors_key(&mut self, symbol: u32) -> Result<bool> {
        let Some(colors) = self.colors() else { return Ok(false) };
        let choice = colors.key(symbol);
        self.take_color(choice)
    }

    pub(super) fn colors_press(&mut self, x: i32, y: i32) -> bool {
        let Some(colors) = self.colors() else { return false };
        let (r, stays) = (colors.r, colors.press(x, y));
        self.mark(r);
        if !stays {
            self.close_popup();
        }
        true
    }

    pub(super) fn colors_motion(&mut self, x: i32, y: i32) -> bool {
        let Some(colors) = self.colors() else { return false };
        if colors.motion(x, y) {
            let r = colors.r;
            self.mark(r);
        }
        true
    }

    pub(super) fn colors_release(&mut self, x: i32, y: i32) -> Result<bool> {
        let Some(colors) = self.colors() else { return Ok(false) };
        let choice = colors.release(x, y);
        self.take_color(choice)
    }

    fn take_color(&mut self, choice: Choice) -> Result<bool> {
        let Some(colors) = self.colors() else { return Ok(false) };
        let (paint, current, r) = (colors.paint, colors.current, colors.r);
        if matches!(choice, Choice::Stay) {
            self.mark(r);
            return Ok(true);
        }
        self.close_popup();
        self.on_bar = false;
        match choice {
            Choice::Take(color) => self.apply_color(paint, color)?,
            Choice::More => self.show_colors(Colors::any(paint, current, self.c.bounds())),
            Choice::Stay | Choice::Cancel => {}
        }
        Ok(true)
    }

    fn apply_color(&mut self, paint: Paint, color: Option<u32>) -> Result<()> {
        match paint {
            Paint::Text => self.command("format.color", &json!({"color": color.map_or_else(|| "auto".to_owned(), hex)})),
            Paint::Highlight => self.command("format.highlight", &highlight(color)),
            Paint::Fill | Paint::Line => {
                self.recolor(paint == Paint::Line, color);
                Ok(())
            }
        }
    }
}

fn highlight(color: Option<u32>) -> Value {
    let named = Highlight::ALL.into_iter().find(|h| h.rgb().map(number) == color).unwrap_or(Highlight::None);
    json!({"color": named.ooxml()})
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_doc::Document;
    use wordcraft_engine::Session;

    #[test]
    fn every_highlight_of_the_palette_reaches_the_text() {
        let mut s = Session::new(Document::new());
        s.run("text.insert", &json!({"text": "Sorotan"})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        for (color, name) in highlight_colors() {
            s.run("format.highlight", &highlight(Some(color))).unwrap();
            assert_eq!(s.run("format.state", &json!({})).unwrap()["highlight"].as_str().and_then(parse), Some(color), "{name}");
        }
        s.run("format.highlight", &highlight(None)).unwrap();
        assert!(s.run("format.state", &json!({})).unwrap()["highlight"].is_null());
    }

    #[test]
    fn a_palette_opens_inside_the_window_and_leads_to_the_dialog() {
        let window = R::new(0, 0, 640, 480);
        for (paint, below) in [(Paint::Text, R::new(600, 50, 24, 24)), (Paint::Line, R::new(300, 440, 24, 24))] {
            let mut colors = Colors::grid(paint, Some(0xff0000), below, window);
            assert_eq!(colors.r.cut(window), colors.r, "{paint:?}");
            assert!(colors.r.cut(below).empty(), "{paint:?} covers its button");
            colors.key(0xff57);
            assert!(matches!(colors.key(0xff0d), Choice::More));
            assert!(!colors.press(5, 5), "a press elsewhere closes it");
        }
        let mut any = Colors::any(Paint::Text, Some(0x123456), window);
        assert!(any.press(5, 5), "the dialog waits for an answer");
        assert!(matches!(any.key(0xff0d), Choice::Take(Some(0x123456))));
    }
}
