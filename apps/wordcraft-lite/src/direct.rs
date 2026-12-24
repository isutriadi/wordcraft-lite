//! Low-resource X11 draft mode. No GL context, textures, animation or polling timer.
mod draft;
mod screen;

use std::ops::Range;
use std::path::Path;

use draft::{Draft, Fragment, Mark};
use screen::Screen;
use screen::bar::Focus;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{ConnectionExt, GetKeyboardMappingReply, KeyButMask, KeyPressEvent};

use crate::{Result, is_docx, read_draft, write_copy};

#[derive(Default, PartialEq, Clone, Copy)]
enum Mode {
    #[default]
    Edit,
    Open,
    Save,
    Find,
    Close,
}

#[derive(Default)]
struct State {
    draft: Draft,
    clip: Fragment,
    rows: Vec<Range<usize>>,
    top: usize,
    mode: Mode,
    field: String,
    notice: String,
    exit: bool,
    drag: bool,
    focus: Option<Focus>,
    hide_ruler: bool,
}

impl State {
    fn row(&self) -> usize {
        self.rows.partition_point(|r| r.start <= self.draft.pos).saturating_sub(1)
    }

    fn layout(&mut self, screen: &Screen) {
        self.rows = self.draft.rows(screen.cols());
        let line = self.row();
        self.top = self.top.min(line).max((line + 1).saturating_sub(screen.lines()));
    }

    fn close(&mut self) {
        self.focus = None;
        if self.draft.dirty {
            self.mode = Mode::Close;
        } else {
            self.exit = true;
        }
    }

    fn start(&mut self, command: char, screen: &mut Screen) {
        self.focus = None;
        self.notice.clear();
        self.field.clear();
        match command {
            'n' | 'o' if self.draft.dirty => self.notice = "Save a copy first (Ctrl+S).".into(),
            'n' => self.draft = Draft::default(),
            'o' => self.mode = Mode::Open,
            's' => self.mode = Mode::Save,
            'f' => self.mode = Mode::Find,
            'q' => self.close(),
            'r' => self.hide_ruler = !self.hide_ruler,
            '+' | '-' | '=' => {
                self.notice = match screen.zoom(command != '-') {
                    Ok(true) => "Display size changed. Document unchanged.".into(),
                    Ok(false) => "No other X11 font in that direction.".into(),
                    Err(e) => e.to_string(),
                };
            }
            'b' => self.draft.toggle(Mark::BOLD),
            'u' => self.draft.toggle(Mark::UNDERLINE),
            'g' => {
                let text = if self.draft.selection().is_empty() { &self.draft.text[..] } else { &self.draft.text[self.draft.selection()] };
                let words = text.split(|c| c.is_whitespace()).filter(|s| !s.is_empty()).count();
                let scope = if self.draft.selection().is_empty() { "Document" } else { "Selection" };
                self.notice = format!("{scope}   {words} words   {} characters", text.len());
            }
            'z' | 'y' => self.draft.history(command == 'y'),
            'a' => {
                self.draft.go(0, false);
                self.draft.go(self.draft.text.len(), true);
            }
            'x' | 'c' if !self.draft.selection().is_empty() => {
                self.clip = self.draft.copy();
                if command == 'x' {
                    self.draft.erase(false);
                }
                self.notice = "Copied inside WordCraft".into();
            }
            'v' if !self.clip.text.is_empty() => {
                if !self.draft.paste(self.clip.clone()) {
                    self.notice = "Draft limit reached".into();
                }
            }
            _ => {}
        }
    }

    fn insert(&mut self, chars: Vec<char>) {
        if !self.draft.replace(chars) {
            self.notice = "Draft limit reached".into();
        }
    }

    fn accept(&mut self) -> Result<()> {
        let path = Path::new(&self.field);
        match self.mode {
            Mode::Open => {
                let (text, styles, message) = read_draft(path)?;
                self.draft = Draft::import(&text, &styles);
                self.notice = if message == crate::BASIC_IMPORT {
                    "Bold and underline only. Other formatting omitted.".into()
                } else {
                    message.into()
                };
            }
            Mode::Save => {
                let text: String = self.draft.text.iter().collect();
                let docx = is_docx(path)?;
                write_copy(path, &text, &self.draft.styles(&text))?;
                self.draft.dirty = false;
                self.notice = if docx { "DOCX copy saved with bold and underline".into() } else { "TXT saved without formatting".into() };
            }
            Mode::Find => {
                let query: Vec<_> = self.field.chars().collect();
                let text = &self.draft.text;
                let start = self.draft.selection().end;
                let found = text[start..]
                    .windows(query.len())
                    .position(|s| s == query)
                    .map(|i| i + start)
                    .or_else(|| text.windows(query.len()).position(|s| s == query));
                if let Some(i) = found {
                    self.draft.go(i, false);
                    self.draft.go(i + query.len(), true);
                } else {
                    self.notice = "No match".into();
                }
            }
            _ => {}
        }
        self.mode = Mode::Edit;
        Ok(())
    }

    fn prompt(&mut self, key: u32) {
        self.notice.clear();
        match key {
            0xff1b => self.mode = Mode::Edit,
            _ if self.mode == Mode::Close => self.exit = key == u32::from('y') || key == u32::from('Y'),
            0xff08 => {
                self.field.pop();
            }
            0xff0d | 0xff8d if !self.field.is_empty() => {
                if let Err(e) = self.accept() {
                    self.notice = e.to_string();
                }
            }
            _ => {
                if let Some(c) = printable(key)
                    && self.field.len() < 4096
                {
                    self.field.push(c);
                }
            }
        }
    }

    fn navigate(&mut self, key: u32, ctrl: bool, shift: bool, page: usize) {
        let line = self.row();
        let row = &self.rows[line];
        let col = self.draft.pos - row.start;
        let target = match key {
            0xff50 if ctrl => 0,
            0xff57 if ctrl => self.draft.text.len(),
            0xff50 => row.start,
            0xff57 => self.end_of_row(line),
            0xff51 => self.draft.pos.saturating_sub(1),
            0xff53 => self.draft.pos + 1,
            _ => {
                let next = match key {
                    0xff52 => line.saturating_sub(1),
                    0xff54 => line + 1,
                    0xff55 => line.saturating_sub(page),
                    _ => line + page,
                }
                .min(self.rows.len() - 1);
                (self.rows[next].start + col).min(self.end_of_row(next))
            }
        };
        self.draft.go(target, shift);
    }

    fn end_of_row(&self, line: usize) -> usize {
        let end = self.rows[line].end;
        if self.rows.get(line + 1).is_some_and(|r| r.start == end) { end - 1 } else { end }
    }

    fn key(&mut self, key: u32, flags: KeyButMask, screen: &mut Screen) {
        let ctrl = flags.contains(KeyButMask::CONTROL);
        if self.mode != Mode::Edit {
            if !ctrl {
                self.prompt(key);
            }
        } else if key == 0xffc7 {
            self.focus = Some(Focus::Menu(0, 0));
        } else if key == 0xffc3 {
            self.focus = Some(Focus::Tool(0));
        } else if key == 0xff1b {
            self.focus = None;
        } else if let Some(focus) = &mut self.focus {
            if let Some(command) = focus.key(key) {
                self.start(command, screen);
            }
        } else if ctrl && let Some(c) = printable(key) {
            self.start(c.to_ascii_lowercase(), screen);
        } else {
            self.notice.clear();
            match key {
                0xff08 | 0xffff => self.draft.erase(key == 0xff08),
                0xff0d | 0xff8d => self.insert(vec!['\n']),
                0xff09 => self.insert(vec![' '; 4]),
                0xff50..=0xff57 => self.navigate(key, ctrl, flags.contains(KeyButMask::SHIFT), screen.lines()),
                _ => {
                    if let Some(c) = printable(key) {
                        self.insert(vec![c]);
                    }
                }
            }
        }
    }

    fn point(&mut self, screen: &Screen, x: i16, y: i16, extend: bool) {
        let line = (self.top + screen.row_at(y)).min(self.rows.len() - 1);
        let next = (self.rows[line].start + screen.column_at(x)).min(self.end_of_row(line));
        self.draft.go(next, extend);
    }

    fn click(&mut self, screen: &mut Screen, button: u8, x: i16, y: i16) {
        if self.mode != Mode::Edit {
            return;
        }
        match button {
            4 => self.top = self.top.saturating_sub(3),
            5 => self.top = (self.top + 3).min(self.rows.len().saturating_sub(screen.lines())),
            1 if y < screen::BAR || self.focus.is_some() => {
                if let Some(command) = screen.hit(&mut self.focus, x, y) {
                    self.start(command, screen);
                    self.layout(screen);
                }
            }
            1 => {
                self.drag = true;
                self.point(screen, x, y, false);
            }
            _ => {}
        }
    }
}

fn printable(key: u32) -> Option<char> {
    match key {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(key),
        0x01000100..=0x0110ffff => char::from_u32(key & 0xffffff),
        0xffb0..=0xffb9 => char::from_u32(key - 0xffb0 + 48),
        _ => None,
    }
}

// The first X11 keyboard group supplies normal and shifted keysyms.
fn keysym(mapping: &GetKeyboardMappingReply, first: u8, key: KeyPressEvent) -> u32 {
    let stride = usize::from(mapping.keysyms_per_keycode);
    let i = usize::from(key.detail.saturating_sub(first)) * stride;
    let base = mapping.keysyms.get(i).copied().unwrap_or(0);
    let caps = key.state.contains(KeyButMask::LOCK) && printable(base).is_some_and(|c| c.is_ascii_alphabetic());
    if key.state.contains(KeyButMask::SHIFT) == caps {
        return base;
    }
    let shifted = mapping.keysyms.get(i + 1).copied().unwrap_or(0);
    if stride >= 2 && shifted != 0 { shifted } else { printable(base).map_or(base, |c| u32::from(c.to_ascii_uppercase())) }
}

pub(super) fn run() -> Result<()> {
    let mut screen = Screen::new()?;
    let mut state = State::default();
    state.layout(&screen);
    let setup = screen.conn.setup();
    let first = setup.min_keycode;
    let count = setup.max_keycode - first + 1;
    let mut mapping = screen.conn.get_keyboard_mapping(first, count)?.reply()?;
    while !state.exit {
        let mut event = screen.conn.wait_for_event()?;
        for batch in 0..64 {
            match event {
                Event::KeyPress(k) => {
                    if !k.state.contains(KeyButMask::MOD1) {
                        state.key(keysym(&mapping, first, k), k.state, &mut screen);
                        state.layout(&screen);
                    }
                }
                Event::MappingNotify(_) => mapping = screen.conn.get_keyboard_mapping(first, count)?.reply()?,
                Event::ButtonPress(b) => state.click(&mut screen, b.detail, b.event_x, b.event_y),
                Event::ButtonRelease(_) => state.drag = false,
                Event::MotionNotify(m) if state.drag => state.point(&screen, m.event_x, m.event_y, true),
                Event::ConfigureNotify(e) => {
                    screen.resize(e.width, e.height);
                    state.layout(&screen);
                }
                Event::Expose(_) => screen.invalidate(),
                Event::ClientMessage(e) if e.type_ == screen.protocol && e.data.as_data32()[0] == screen.delete => state.close(),
                Event::DestroyNotify(_) => return Ok(()),
                Event::Error(err) => return Err(format!("X11: {err:?}").into()),
                _ => {}
            }
            if state.exit || batch == 63 {
                break;
            }
            let Some(next) = screen.conn.poll_for_event()? else { break };
            event = next;
        }
        screen.paint(&state)?;
    }
    Ok(())
}
