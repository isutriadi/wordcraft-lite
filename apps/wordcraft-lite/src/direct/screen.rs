//! Core X11 text and rectangles. Cache only visible rows, never an RGBA framebuffer.
pub(super) mod bar;
use std::ops::Range;

use bar::Focus;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ChangeGCAux, ConnectionExt, CreateGCAux, CreateWindowAux, EventMask, PropMode, Rectangle, WindowClass};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::draft::Mark;
use super::{Mode, Result, State};

pub(super) const BAR: i16 = 80;
const LEFT: i16 = 30;
const TOP: i16 = BAR + 22;
const FOOT: i16 = 48;
const STEP: i16 = 20;
const BLACK: u32 = 0x101010;
const WHITE: u32 = 0xffffff;
const BLUE: u32 = 0x123b76;
const FACE: u32 = 0xd4d0c8;
const SHADOW: u32 = 0x676b73;

#[derive(PartialEq)]
struct Row {
    text: Vec<u8>,
    marks: Vec<Mark>,
    selected: Range<usize>,
    caret: Option<usize>,
}

fn glyph(c: char) -> u8 {
    match c {
        '\t' => b' ',
        ' '..='~' | '\u{a0}'..='ÿ' => c as u8,
        _ => b'?',
    }
}

pub(super) struct Screen {
    pub conn: RustConnection,
    win: u32,
    gc: u32,
    pub protocol: u32,
    pub delete: u32,
    masks: [u32; 3],
    width: i16,
    height: i16,
    cell: i16,
    fonts: Vec<(i16, u32)>,
    strip_state: (Option<Focus>, bool),
    emphasis: Mark,
    painted: Vec<Row>,
    footer: String,
}

impl Screen {
    pub fn new() -> Result<Self> {
        let (conn, index) = x11rb::connect(None)?;
        let root = &conn.setup().roots[index];
        let visual = root.allowed_depths.iter().flat_map(|d| &d.visuals).find(|v| v.visual_id == root.root_visual).ok_or("Unknown X11 visual")?;
        let masks = [visual.red_mask, visual.green_mask, visual.blue_mask];
        if masks.contains(&0) {
            return Err("Use an X11 TrueColor display".into());
        }
        let win = conn.generate_id()?;
        let gc = conn.generate_id()?;
        let events = EventMask::EXPOSURE
            | EventMask::KEY_PRESS
            | EventMask::BUTTON_PRESS
            | EventMask::BUTTON_RELEASE
            | EventMask::BUTTON1_MOTION
            | EventMask::STRUCTURE_NOTIFY;
        let aux = CreateWindowAux::new().background_pixel(root.white_pixel).event_mask(events);
        conn.create_window(root.root_depth, win, root.root, 0, 0, 760, 520, 0, WindowClass::INPUT_OUTPUT, root.root_visual, &aux)?.check()?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, b"Ruztpi WordCraft - X11")?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"wordcraft-lite\0WordCraftLite\0")?;
        crate::window_icon::set(&conn, win)?;
        let protocol = conn.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
        let delete = conn.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
        conn.change_property32(PropMode::REPLACE, win, protocol, AtomEnum::ATOM, &[delete])?;
        // X11 core fonts are optional on minimal Alpine installations.
        let mut fonts = Vec::new();
        for name in ["6x13", "8x13", "9x15", "10x20", "fixed"] {
            let id = conn.generate_id()?;
            if conn.open_font(id, name.as_bytes())?.check().is_ok() {
                let width = conn.query_font(id)?.reply()?.max_bounds.character_width;
                if (1..=10).contains(&width) {
                    fonts.push((width, id));
                }
            }
        }
        fonts.sort_by_key(|f| f.0);
        fonts.dedup_by_key(|f| f.0);
        let &(cell, font) = fonts.iter().min_by_key(|f| f.0.abs_diff(9)).ok_or("No usable X11 fixed font")?;
        conn.create_gc(gc, win, &CreateGCAux::new().font(font))?.check()?;
        conn.map_window(win)?;
        conn.flush()?;
        Ok(Self {
            conn,
            win,
            gc,
            protocol,
            delete,
            masks,
            width: 760,
            height: 520,
            cell,
            fonts,
            strip_state: (None, false),
            emphasis: Mark::default(),
            painted: Vec::new(),
            footer: String::new(),
        })
    }

    pub fn invalidate(&mut self) {
        self.painted.clear();
        self.footer.clear();
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width.clamp(180, 8192) as i16;
        self.height = height.clamp(180, 8192) as i16;
        self.invalidate();
    }

    pub fn cols(&self) -> usize {
        ((self.width - LEFT * 2) / self.cell).clamp(1, 240) as usize
    }

    pub fn lines(&self) -> usize {
        ((self.height - TOP - FOOT) / STEP).max(1) as usize
    }

    pub fn row_at(&self, y: i16) -> usize {
        (y.saturating_sub(TOP).max(0) / STEP) as usize
    }

    pub fn column_at(&self, x: i16) -> usize {
        ((x.saturating_sub(LEFT).max(0) + self.cell / 2) / self.cell) as usize
    }

    pub fn zoom(&mut self, larger: bool) -> Result<bool> {
        let next = self
            .fonts
            .iter()
            .filter(|(width, _)| if larger { *width > self.cell } else { *width < self.cell })
            .min_by_key(|f| f.0.abs_diff(self.cell));
        let Some(&(width, font)) = next else { return Ok(false) };
        self.conn.change_gc(self.gc, &ChangeGCAux::new().font(font))?;
        self.cell = width;
        self.invalidate();
        Ok(true)
    }

    fn pixel(&self, rgb: u32) -> u32 {
        visual_pixel(self.masks, rgb)
    }

    fn fill(&self, x: i16, y: i16, w: i16, h: i16, color: u32) -> Result<()> {
        self.conn.change_gc(self.gc, &ChangeGCAux::new().foreground(self.pixel(color)))?;
        self.conn.poly_fill_rectangle(self.win, self.gc, &[Rectangle { x, y, width: w as u16, height: h as u16 }])?;
        Ok(())
    }

    fn text(&self, x: i16, y: i16, bytes: &[u8], fg: u32, bg: u32) -> Result<()> {
        if !bytes.is_empty() {
            self.conn.change_gc(self.gc, &ChangeGCAux::new().foreground(self.pixel(fg)).background(self.pixel(bg)))?;
            self.conn.image_text8(self.win, self.gc, x, y + 15, &bytes[..bytes.len().min(250)])?;
        }
        Ok(())
    }

    fn frame(&self) -> Result<()> {
        self.fill(0, 0, self.width, self.height, SHADOW)?;
        self.fill(0, 0, self.width, BAR, FACE)?;
        self.strip(self.strip_state.0, self.strip_state.1)?;
        self.fill(14, BAR + 9, self.width - 24, self.height - BAR - FOOT - 10, BLACK)?;
        self.fill(11, BAR + 6, self.width - 24, self.height - BAR - FOOT - 10, WHITE)
    }

    // ImageText paints the run's background. A transparent PolyText pass one
    // pixel to the right thickens the glyph without loading a second font.
    fn draw_span(&self, row: &Row, range: Range<usize>, y: i16, fg: u32, bg: u32) -> Result<()> {
        let mut start = range.start;
        self.text(LEFT + start as i16 * self.cell, y, &row.text[range.clone()], fg, bg)?;
        for run in row.marks[range].chunk_by(|a, b| a == b) {
            let x = LEFT + start as i16 * self.cell;
            if run[0].has(Mark::BOLD) {
                // One X11 TextItem8: count, zero delta and up to 240 bytes.
                let mut item = [0_u8; 242];
                item[0] = run.len() as u8;
                item[2..2 + run.len()].copy_from_slice(&row.text[start..start + run.len()]);
                self.conn.poly_text8(self.win, self.gc, x + 1, y + 15, &item[..2 + run.len()])?;
            }
            if run[0].has(Mark::UNDERLINE) {
                self.fill(x, y + STEP - 2, run.len() as i16 * self.cell, 1, fg)?;
            }
            start += run.len();
        }
        Ok(())
    }

    fn draw_row(&self, i: usize, row: &Row) -> Result<()> {
        let y = TOP + i as i16 * STEP;
        self.fill(LEFT, y, self.width - LEFT * 2 + 2, STEP, WHITE)?;
        let r = &row.selected;
        self.draw_span(row, 0..r.start, y, BLACK, WHITE)?;
        self.draw_span(row, r.clone(), y, WHITE, BLUE)?;
        self.draw_span(row, r.end..row.text.len(), y, BLACK, WHITE)?;
        if let Some(col) = row.caret {
            self.fill(LEFT + col as i16 * self.cell, y + 1, 2, STEP - 2, BLUE)?;
        }
        Ok(())
    }

    fn status(&mut self, state: &State) -> Result<()> {
        let d = &state.draft;
        let status = match state.mode {
            Mode::Edit => format!(
                "{}   Row {}   {} chars   DOCX B/U   Ctrl+S Save As",
                if d.dirty { "Modified" } else { "Ready" },
                state.row() + 1,
                d.text.len()
            ),
            Mode::Close => "Discard unsaved changes? Y = discard / Esc = keep editing".into(),
            mode => {
                let label = match mode {
                    Mode::Save => "New copy (.txt/.docx)",
                    Mode::Open => "Open (.txt/.docx)",
                    _ => "Find",
                };
                let space = self.cols().saturating_sub(label.len() + 2);
                let skip = state.field.chars().count().saturating_sub(space);
                format!("{label} > {}_", state.field.chars().skip(skip).collect::<String>())
            }
        };
        let hint = state.focus.map(Focus::hint);
        let notice = match state.mode {
            Mode::Edit if hint.is_some() => hint.as_deref().unwrap_or_default(),
            Mode::Open | Mode::Save | Mode::Find if state.notice.is_empty() => "Enter = confirm    Esc = cancel    Backspace = erase",
            Mode::Edit if state.notice.is_empty() => "X11   Ctrl+O Open   Ctrl+F Find   Ctrl+Z Undo   Ctrl+Q Close",
            _ => &state.notice,
        };
        let footer = format!("{status}\n{notice}");
        if footer != self.footer {
            let y = self.height - FOOT;
            self.fill(0, y, self.width, FOOT, FACE)?;
            self.fill(0, y + 24, self.width, 24, BLUE)?;
            self.text(8, y + 2, &status.chars().map(glyph).collect::<Vec<_>>(), BLACK, FACE)?;
            self.text(8, y + 26, &notice.chars().map(glyph).collect::<Vec<_>>(), WHITE, BLUE)?;
            self.footer = footer;
        }
        Ok(())
    }

    pub fn paint(&mut self, state: &State) -> Result<()> {
        let strip_state = (state.focus, state.hide_ruler);
        if self.strip_state != strip_state {
            self.strip_state = strip_state;
            self.invalidate();
        }
        let repaint = self.painted.is_empty();
        let emphasis = state.draft.active();
        let changed = self.emphasis != emphasis;
        self.emphasis = emphasis;
        if repaint {
            self.frame()?;
        } else if changed {
            self.strip(state.focus, state.hide_ruler)?;
        }
        let d = &state.draft;
        let selected = d.selection();
        let active = state.row();
        for i in 0..self.lines() {
            let index = state.top + i;
            let range = state.rows.get(index).cloned().unwrap_or(0..0);
            let text = d.text[range.clone()].iter().copied().map(glyph).collect();
            let col = |pos: usize| pos.saturating_sub(range.start).min(range.len());
            let caret = (index == active && state.mode == Mode::Edit && state.focus.is_none()).then_some(col(d.pos));
            let row = Row { text, marks: d.marks[range.clone()].to_vec(), selected: col(selected.start)..col(selected.end), caret };
            if self.painted.get(i) != Some(&row) {
                self.draw_row(i, &row)?;
                if i == self.painted.len() {
                    self.painted.push(row);
                } else {
                    self.painted[i] = row;
                }
            }
        }
        self.status(state)?;
        if (repaint || changed)
            && let Some(Focus::Menu(menu, item)) = state.focus
        {
            self.dropdown(menu, item, state.hide_ruler)?;
        }
        self.conn.flush()?;
        Ok(())
    }
}

// Limit the color space to RGB565 without changing the user's X server.
// A 24-bit or BGR visual may have different channel positions and widths.
fn visual_pixel(masks: [u32; 3], rgb: u32) -> u32 {
    let channels = [(rgb >> 19, 31), ((rgb >> 10) & 63, 63), ((rgb >> 3) & 31, 31)];
    let mut pixel = 0;
    for (mask, (value, max)) in masks.into_iter().zip(channels) {
        let shift = mask.trailing_zeros();
        pixel |= ((value * (mask >> shift) + max / 2) / max) << shift;
    }
    pixel
}

#[cfg(test)]
mod tests {
    use super::visual_pixel;

    #[test]
    fn map_palette_to_native_and_reversed_visuals() {
        let rgb = [0xf800, 0x07e0, 0x001f];
        assert_eq!(visual_pixel(rgb, 0xffffff), 0xffff);
        assert_eq!(visual_pixel(rgb, 0x00ff00), 0x07e0);
        assert_eq!(visual_pixel(rgb, 0x070307), 0);
        assert_eq!(visual_pixel([0xff, 0xff00, 0xff0000], 0xff0000), 0xff);
    }
}
