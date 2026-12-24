//! Core X11 text and rectangles. Cache only visible rows, never an RGBA framebuffer.
use std::ops::Range;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ChangeGCAux, ConnectionExt, CreateGCAux, CreateWindowAux, EventMask, PropMode, Rectangle, WindowClass};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::{ACTIONS, Mode, Result, State};

pub(super) const BAR: i16 = 35;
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
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, b"WordCraft Lite - X11")?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"wordcraft-lite\0WordCraftLite\0")?;
        let protocol = conn.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
        let delete = conn.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
        conn.change_property32(PropMode::REPLACE, win, protocol, AtomEnum::ATOM, &[delete])?;
        let font = conn.generate_id()?;
        if conn.open_font(font, b"9x15")?.check().is_err() {
            conn.open_font(font, b"fixed")?.check()?;
        }
        let cell = conn.query_font(font)?.reply()?.max_bounds.character_width.clamp(1, 32);
        conn.create_gc(gc, win, &CreateGCAux::new().font(font))?.check()?;
        conn.map_window(win)?;
        conn.flush()?;
        Ok(Self { conn, win, gc, protocol, delete, masks, width: 760, height: 520, cell, painted: Vec::new(), footer: String::new() })
    }

    pub fn invalidate(&mut self) {
        self.painted.clear();
        self.footer.clear();
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width.clamp(180, 8192) as i16;
        self.height = height.clamp(120, 8192) as i16;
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

    fn button_width(&self) -> i16 {
        self.cell * 7 + 12
    }

    pub fn button_at(&self, x: i16) -> usize {
        (x.saturating_sub(5).max(0) / self.button_width()) as usize
    }

    fn pixel(&self, rgb: u32) -> u32 {
        self.masks.iter().enumerate().fold(0, |value, (i, mask)| {
            let component = (rgb >> (16 - 8 * i)) & 255;
            let shift = mask.trailing_zeros();
            value | ((component * (mask >> shift) / 255) << shift)
        })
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
        let w = self.button_width();
        for (i, (name, _)) in ACTIONS.iter().enumerate() {
            let x = 5 + i as i16 * w;
            self.fill(x, 4, w - 4, 26, BLACK)?;
            self.fill(x, 4, w - 5, 25, WHITE)?;
            self.fill(x + 1, 5, w - 6, 24, FACE)?;
            self.text(x + (w - name.len() as i16 * self.cell) / 2 - 2, 7, name.as_bytes(), BLACK, FACE)?;
        }
        self.fill(14, BAR + 9, self.width - 24, self.height - BAR - FOOT - 10, BLACK)?;
        self.fill(11, BAR + 6, self.width - 24, self.height - BAR - FOOT - 10, WHITE)
    }

    fn draw_row(&self, i: usize, row: &Row) -> Result<()> {
        let y = TOP + i as i16 * STEP;
        self.fill(LEFT, y, self.width - LEFT * 2 + 2, STEP, WHITE)?;
        let r = &row.selected;
        self.text(LEFT, y, &row.text[..r.start], BLACK, WHITE)?;
        self.text(LEFT + r.start as i16 * self.cell, y, &row.text[r.clone()], WHITE, BLUE)?;
        self.text(LEFT + r.end as i16 * self.cell, y, &row.text[r.end..], BLACK, WHITE)?;
        if let Some(col) = row.caret {
            self.fill(LEFT + col as i16 * self.cell, y + 1, 2, STEP - 2, BLUE)?;
        }
        Ok(())
    }

    fn status(&mut self, state: &State) -> Result<()> {
        let d = &state.draft;
        let status = match state.mode {
            Mode::Edit => format!(
                "{}   Row {}   {} chars   Text only   Ctrl+S Save As",
                if d.dirty { "Modified" } else { "Ready" },
                state.row() + 1,
                d.text.len()
            ),
            Mode::Close => "Discard unsaved changes? Y = discard / Esc = keep editing".into(),
            mode => {
                let label = match mode {
                    Mode::Save => "New copy (.txt/.docx)",
                    Mode::Open => "Open text (.txt/.docx)",
                    _ => "Find",
                };
                let space = self.cols().saturating_sub(label.len() + 2);
                let skip = state.field.chars().count().saturating_sub(space);
                format!("{label} > {}_", state.field.chars().skip(skip).collect::<String>())
            }
        };
        let notice = match state.mode {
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
        if self.painted.is_empty() {
            self.frame()?;
        }
        let d = &state.draft;
        let selected = d.selection();
        let active = state.row();
        for i in 0..self.lines() {
            let index = state.top + i;
            let range = state.rows.get(index).cloned().unwrap_or(0..0);
            let text = d.text[range.clone()].iter().copied().map(glyph).collect();
            let col = |pos: usize| pos.saturating_sub(range.start).min(range.len());
            let caret = (index == active && state.mode == Mode::Edit).then_some(col(d.pos));
            let row = Row { text, selected: col(selected.start)..col(selected.end), caret };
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
        self.conn.flush()?;
        Ok(())
    }
}
