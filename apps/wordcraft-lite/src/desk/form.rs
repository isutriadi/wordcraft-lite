//! One dialog box: labelled fields in rows, a drop-down list and buttons, all usable from the keyboard.
use crate::lang::{fill, tr};

use super::canvas::{Canvas, FACE, INK, LIGHT, R, SELECT, SHADE};
use super::{colors, dialogs};

pub(super) const LINE_H: i32 = 18;
const ROW: i32 = 26;
const TITLE: i32 = 22;
const LABEL: i32 = 112;
const PAD: i32 = 12;
const BUTTON: (i32, i32) = (92, 24);
const PALETTE: (i32, i32) = (16, 24);

pub(super) const BACKSPACE: u32 = 0xff08;
pub(super) const TAB: u32 = 0xff09;
pub(super) const BACKTAB: u32 = 0xfe20;
pub(super) const ENTER: u32 = 0xff0d;
pub(super) const PAD_ENTER: u32 = 0xff8d;
pub(super) const F6: u32 = 0xffc3;
pub(super) const F10: u32 = 0xffc7;
pub(super) const ESCAPE: u32 = 0xff1b;
pub(super) const HOME: u32 = 0xff50;
pub(super) const LEFT: u32 = 0xff51;
pub(super) const UP: u32 = 0xff52;
pub(super) const RIGHT: u32 = 0xff53;
pub(super) const DOWN: u32 = 0xff54;
pub(super) const PAGE_UP: u32 = 0xff55;
pub(super) const PAGE_DOWN: u32 = 0xff56;
pub(super) const END: u32 = 0xff57;
pub(super) const DELETE: u32 = 0xffff;

/// A scrolling list: under a toolbar box, under a dialog's choice, or inside a dialog.
#[derive(Default)]
pub(super) struct List {
    pub items: Vec<String>,
    pub sel: Option<usize>,
    pub top: usize,
    pub r: R,
    /// The items are words of the program, shown translated, and not names or suggestions.
    pub words: bool,
}

impl List {
    pub fn drop(items: Vec<String>, words: bool, sel: Option<usize>, below: R, window: R) -> Self {
        let want = items.len().min(14) as i32 * LINE_H + 4;
        let (under, over) = (window.bottom() - below.bottom(), below.y - window.y);
        let h = want.min(under.max(over));
        let y = if h <= under { below.bottom() } else { below.y - h };
        let mut list = Self { items, sel, top: 0, r: R::new(below.x, y, below.w, h), words };
        list.reveal();
        list
    }

    fn shown<'a>(&self, text: &'a str) -> &'a str {
        if self.words { tr(text) } else { text }
    }

    /// The program's word for `text`, after a sample if it names a colour.
    fn draw_item(&self, c: &mut Canvas, r: R, text: &str, ink: u32) {
        let color = if self.words { colors::parse(dialogs::value_of(&dialogs::COLORS, text)) } else { None };
        let mut left = r.x;
        if let Some(color) = color {
            let b = R::new(r.x, r.y + (r.h - 12) / 2, 20, 12);
            c.fill(b, INK);
            c.fill(b.inset(1), color);
            left = b.right() + 5;
        }
        c.text_in(R::new(left, r.y, r.right() - left, r.h), self.shown(text), ink);
    }

    pub fn lines(&self) -> usize {
        ((self.r.h - 4) / LINE_H).max(1) as usize
    }

    pub fn scroll(&mut self, by: isize) {
        self.top = self.top.saturating_add_signed(by).min(self.items.len().saturating_sub(self.lines()));
    }

    pub fn reveal(&mut self) {
        if let Some(sel) = self.sel {
            self.top = self.top.min(sel).max((sel + 1).saturating_sub(self.lines()));
        }
        self.scroll(0);
    }

    pub fn step(&mut self, key: u32) -> bool {
        let Some(last) = self.items.len().checked_sub(1) else { return false };
        let (at, page) = (self.sel, self.lines());
        self.sel = Some(match key {
            UP => at.map_or(0, |s| s.saturating_sub(1)),
            DOWN => at.map_or(0, |s| (s + 1).min(last)),
            PAGE_UP => at.map_or(0, |s| s.saturating_sub(page)),
            PAGE_DOWN => at.map_or(0, |s| (s + page).min(last)),
            HOME => 0,
            END => last,
            _ => return false,
        });
        self.reveal();
        true
    }

    /// Select the next item that starts with `c`.
    pub fn jump(&mut self, c: char) {
        let n = self.items.len();
        let from = self.sel.map_or(0, |s| s + 1);
        let starts = |i: &usize| self.shown(&self.items[*i]).chars().next().is_some_and(|x| x.to_lowercase().eq(c.to_lowercase()));
        if let Some(i) = (0..n).map(|k| (from + k) % n).find(starts) {
            self.sel = Some(i);
            self.reveal();
        }
    }

    fn track(&self) -> R {
        R::new(self.r.right() - 16, self.r.y + 2, 14, self.r.h - 4)
    }

    /// Item under the pointer. The scroll strip pages instead.
    pub fn at(&mut self, x: i32, y: i32) -> Option<usize> {
        if self.items.len() > self.lines() && self.track().has(x, y) {
            let page = self.lines() as isize;
            self.scroll(if y < self.track().y + self.track().h / 2 { -page } else { page });
            return None;
        }
        let row = usize::try_from((y - self.r.y - 2).div_euclid(LINE_H)).ok()?;
        Some(self.top + row).filter(|i| self.r.has(x, y) && *i < self.items.len())
    }

    pub fn draw(&self, c: &mut Canvas) {
        c.sunken(self.r, LIGHT);
        let many = self.items.len() > self.lines();
        let w = self.r.w - 4 - if many { 14 } else { 0 };
        for (i, text) in self.items.iter().enumerate().skip(self.top).take(self.lines()) {
            let row = R::new(self.r.x + 2, self.r.y + 2 + (i - self.top) as i32 * LINE_H, w, LINE_H);
            let chosen = self.sel == Some(i);
            if chosen {
                c.fill(row, SELECT);
            }
            self.draw_item(c, R::new(row.x + 4, row.y, row.w - 4, row.h), text, if chosen { LIGHT } else { INK });
        }
        if many {
            let t = self.track();
            c.fill(t, 0xe8e6e0);
            let h = (t.h * self.lines() as i32 / self.items.len() as i32).max(14);
            let y = (t.h - h) * self.top as i32 / (self.items.len() - self.lines()).max(1) as i32;
            c.raised(R::new(t.x, t.y + y, t.w, h));
        }
    }
}

pub(super) enum Kind {
    Text,
    Check(bool),
    Choice,
    List,
    /// A grid of characters.
    Palette,
    Note,
    /// A small table in each style of the list above, with the checked options.
    Samples(Vec<Sample>),
}

/// How a table style looks, as far as a small drawing shows it. Colours are 0xRRGGBB.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sample {
    pub outer: Option<u32>,
    pub rows: Option<u32>,
    pub columns: Option<u32>,
    pub fill: Option<u32>,
    pub header: Option<u32>,
    pub header_ink: Option<u32>,
    pub band: Option<u32>,
    pub bold_header: bool,
    pub bold_first: bool,
    pub bold_total: bool,
    pub total: Option<u32>,
}

impl Sample {
    fn draw(&self, c: &mut Canvas, r: R, on: [bool; 4]) {
        let [heading, banded, first, total] = on;
        let (cols, lines) = (4, 5);
        let (w, h) = ((r.w - 1) / cols, (r.h - 1) / lines);
        for row in 0..lines {
            let (head, foot) = (heading && row == 0, total && row == lines - 1);
            let band = banded && !head && !foot && (row - i32::from(heading)) % 2 == 0;
            let fill = self.header.filter(|_| head).or(self.band.filter(|_| band)).or(self.fill).unwrap_or(LIGHT);
            c.fill(R::new(r.x, r.y + row * h, cols * w, h), fill);
            for col in 0..cols {
                let ink = self.header_ink.filter(|_| head).unwrap_or(INK);
                let text = match (row, col) {
                    (0, 0) => continue,
                    (0, _) => "Jan",
                    (_, 0) => "Data",
                    _ => "12",
                };
                let strong = head && self.bold_header || foot && self.bold_total || first && col == 0 && self.bold_first;
                c.styled(r.x + col * w + 4, r.y + row * h + (h - LINE_H) / 2, text, ink, strong);
            }
        }
        for row in 0..=lines {
            let edge = row == 0 || row == lines;
            let line = if edge { self.outer } else { self.rows };
            let line = self.total.filter(|_| total && row == lines - 1).or(line);
            if let Some(ink) = line {
                c.fill(R::new(r.x, r.y + row * h, cols * w + 1, 1), ink);
            }
        }
        for col in 0..=cols {
            if let Some(ink) = if col == 0 || col == cols { self.outer } else { self.columns } {
                c.fill(R::new(r.x + col * w, r.y, 1, lines * h + 1), ink);
            }
        }
    }
}

pub(super) struct Field {
    pub id: &'static str,
    label: &'static str,
    kind: Kind,
    pub text: String,
    pub list: List,
    /// Two half-width fields share a row.
    half: bool,
    height: i32,
    caret: usize,
    /// Typing replaces text the keyboard has just entered.
    fresh: bool,
    /// A password: shown as dots.
    secret: bool,
    first: String,
}

impl Field {
    fn new(id: &'static str, label: &'static str, kind: Kind) -> Self {
        Self {
            id,
            label,
            kind,
            text: String::new(),
            list: List::default(),
            half: false,
            height: ROW,
            caret: 0,
            fresh: true,
            secret: false,
            first: String::new(),
        }
    }

    pub fn text(id: &'static str, label: &'static str, value: impl Into<String>) -> Self {
        let mut f = Self::new(id, label, Kind::Text);
        f.set(value.into());
        f
    }

    pub fn secret(id: &'static str, label: &'static str) -> Self {
        Self { secret: true, ..Self::new(id, label, Kind::Text) }
    }

    pub fn number(id: &'static str, label: &'static str, value: f64) -> Self {
        Self::text(id, label, number(value))
    }

    pub fn check(id: &'static str, label: &'static str, on: bool) -> Self {
        Self::new(id, label, Kind::Check(on)).half()
    }

    pub fn choice(id: &'static str, label: &'static str, items: Vec<String>, value: &str) -> Self {
        let mut f = Self::new(id, label, Kind::Choice);
        f.list.sel = items.iter().position(|i| i == value);
        f.list.items = items;
        f.list.words = id != "font";
        value.clone_into(&mut f.text);
        f
    }

    pub fn list(id: &'static str, items: Vec<String>, sel: Option<usize>, lines: i32) -> Self {
        let mut f = Self::new(id, "", Kind::List);
        f.list = List { items, sel, ..List::default() };
        f.height = lines * LINE_H + 10;
        f
    }

    pub fn palette(id: &'static str, chars: &str) -> Self {
        let mut f = Self::new(id, "", Kind::Palette);
        f.list.items = chars.chars().map(String::from).collect();
        f.list.sel = Some(0);
        f.height = (f.list.items.len() as i32 + PALETTE.0 - 1) / PALETTE.0 * PALETTE.1 + 6;
        f
    }

    /// Drawn from the list `paper` and the four table options of the same dialog.
    pub fn samples(styles: Vec<Sample>) -> Self {
        let mut f = Self::new("", "", Kind::Samples(styles));
        f.height = 5 * (LINE_H + 2) + 6;
        f
    }

    pub fn note(text: impl Into<String>) -> Self {
        let mut f = Self::new("", "", Kind::Note);
        f.text = text.into();
        f.height = 20;
        f
    }

    pub fn half(mut self) -> Self {
        self.half = true;
        self
    }

    pub fn set(&mut self, text: String) {
        self.caret = text.chars().count();
        self.fresh = true;
        self.text = text;
    }

    /// Take the choice called `name`.
    pub fn choose(&mut self, name: &str) {
        self.list.sel = self.list.items.iter().position(|i| i == name);
        name.clone_into(&mut self.text);
    }

    fn value(&self) -> String {
        match self.kind {
            Kind::Check(on) => on.to_string(),
            Kind::List | Kind::Palette => self.list.sel.and_then(|i| self.list.items.get(i)).cloned().unwrap_or_default(),
            _ => self.text.trim().to_owned(),
        }
    }

    fn edit(&mut self, key: u32, typed: Option<char>) -> bool {
        let at = |text: &str, i: usize| text.char_indices().nth(i).map_or(text.len(), |(b, _)| b);
        let len = self.text.chars().count();
        if self.fresh && (typed.is_some() || matches!(key, BACKSPACE | DELETE)) {
            self.text.clear();
            self.caret = 0;
        }
        let was = std::mem::take(&mut self.fresh);
        match key {
            LEFT => self.caret = self.caret.saturating_sub(1),
            RIGHT => self.caret = (self.caret + 1).min(len),
            HOME => self.caret = 0,
            END => self.caret = len,
            BACKSPACE if self.caret > 0 => {
                self.caret -= 1;
                self.text.remove(at(&self.text, self.caret));
            }
            DELETE if self.caret < self.text.chars().count() => {
                self.text.remove(at(&self.text, self.caret));
            }
            BACKSPACE | DELETE => {}
            _ => {
                let Some(c) = typed.filter(|_| len < 1024) else {
                    self.fresh = was;
                    return false;
                };
                self.text.insert(at(&self.text, self.caret), c);
                self.caret += 1;
            }
        }
        true
    }
}

/// At most two decimals, without trailing zeros.
pub(super) fn number(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[derive(Debug, PartialEq)]
pub(super) enum Reply {
    Stay,
    Press(usize),
    Cancel,
    /// A list or choice took a new value.
    Pick(&'static str),
    /// A list item was opened with Enter or a double click.
    Open(&'static str),
}

pub(super) struct Form {
    pub name: &'static str,
    /// What the dialog is about, such as a comment's number.
    pub tag: u32,
    /// The name of the thing the dialog changes, such as a style.
    pub subject: String,
    title: String,
    pub fields: Vec<Field>,
    buttons: Vec<&'static str>,
    /// Field, then button positions.
    focus: usize,
    pub message: String,
    pub r: R,
    open: Option<List>,
    down: Option<usize>,
}

impl Form {
    pub fn new(name: &'static str, title: impl Into<String>, fields: Vec<Field>, buttons: &[&'static str]) -> Self {
        let mut form = Self {
            name,
            tag: 0,
            subject: String::new(),
            title: title.into(),
            fields,
            buttons: buttons.to_vec(),
            focus: 0,
            message: String::new(),
            r: R::default(),
            open: None,
            down: None,
        };
        for f in &mut form.fields {
            f.first = f.value();
        }
        form.focus = (0..form.stops()).find(|i| form.stoppable(*i)).unwrap_or(0);
        form
    }

    pub fn get(&self, id: &str) -> String {
        self.fields.iter().find(|f| f.id == id).map(Field::value).unwrap_or_default()
    }

    pub fn has_button(&self, index: usize, label: &str) -> bool {
        self.buttons.get(index) == Some(&label)
    }

    pub fn on(&self, id: &str) -> bool {
        self.get(id) == "true"
    }

    /// The field holds something other than what the dialog opened with.
    pub fn changed(&self, id: &str) -> bool {
        self.fields.iter().any(|f| f.id == id && f.value() != f.first)
    }

    /// A length or count. Commas work as decimal points.
    pub fn num(&self, id: &str) -> Result<f64, String> {
        let text = self.get(id).replace(',', ".");
        let label = self.fields.iter().find(|f| f.id == id).map_or(id, |f| f.label);
        text.parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(|| fill(tr("{0}: enter a number"), &[tr(label)]))
    }

    /// Each word of the program in this dialog and the width it has. Notes are translated before.
    #[cfg(test)]
    pub fn words(&self) -> Vec<(&str, i32)> {
        let mut all = vec![(self.title.as_str(), 400)];
        all.extend(self.buttons.iter().map(|b| (*b, BUTTON.0 - 8)));
        for f in &self.fields {
            let room = match (&f.kind, f.half) {
                (Kind::Check(_), _) => 430 / 2 - PAD - 4 - 19,
                (_, true) => 96 - 4,
                _ => LABEL - 4,
            };
            all.push((f.label, room));
            // Papers and dates are names that stay as they are, and so are samples of a list,
            // told by their double spaces.
            if f.list.words && !matches!(f.id, "paper" | "format") {
                let words = f.list.items.iter().filter(|i| !i.contains("  ") && i.chars().any(char::is_alphabetic));
                all.extend(words.map(|i| (i.as_str(), if f.half { 80 } else { 260 })));
            }
        }
        all.retain(|(text, _)| !text.is_empty());
        all
    }

    pub fn field(&mut self, id: &str) -> Option<&mut Field> {
        self.fields.iter_mut().find(|f| f.id == id)
    }

    fn stops(&self) -> usize {
        self.fields.len() + self.buttons.len()
    }

    fn stoppable(&self, i: usize) -> bool {
        self.fields.get(i).is_none_or(|f| !matches!(f.kind, Kind::Note | Kind::Samples(_)))
    }

    /// Everything the dialog paints over, its open list included.
    pub fn extent(&self) -> R {
        self.open.as_ref().map_or(self.r, |l| self.r.join(l.r))
    }

    pub fn place(&mut self, window: R) {
        let w = 430.min(window.w);
        let mut y = TITLE + 8;
        let mut left = false;
        let mut rows = Vec::new();
        for f in &self.fields {
            if f.half && left {
                rows.push((w / 2, y - f.height, w / 2 - PAD));
                left = false;
            } else {
                rows.push((PAD, y, if f.half { w / 2 - PAD - 4 } else { w - 2 * PAD }));
                y += f.height;
                left = f.half;
            }
        }
        let h = y + 20 + BUTTON.1 + 12;
        self.r = R::new((window.w - w) / 2, ((window.h - h) / 2).max(0), w, h);
        for (f, (x, y, w)) in self.fields.iter_mut().zip(rows) {
            f.list.r = match f.kind {
                Kind::List | Kind::Palette | Kind::Samples(_) => R::new(self.r.x + x, self.r.y + y, w, f.height - 6),
                Kind::Note | Kind::Check(_) => R::new(self.r.x + x, self.r.y + y, w, f.height - 4),
                _ => {
                    let label = if f.half { 96 } else { LABEL };
                    R::new(self.r.x + x + label, self.r.y + y, w - label, f.height - 4)
                }
            };
            if matches!(f.kind, Kind::List) {
                f.list.reveal();
            }
        }
    }

    fn button(&self, i: usize) -> R {
        let from_right = (self.buttons.len() - i) as i32;
        R::new(self.r.right() - PAD + 6 - from_right * (BUTTON.0 + 6), self.r.bottom() - BUTTON.1 - 10, BUTTON.0, BUTTON.1)
    }

    fn drop_list(&mut self, window: R) {
        if let Some(f) = self.fields.get(self.focus)
            && matches!(f.kind, Kind::Choice)
        {
            self.open = Some(List::drop(f.list.items.clone(), f.list.words, f.list.sel, f.list.r, window));
        }
    }

    fn choose(&mut self, i: Option<usize>) -> Reply {
        self.open = None;
        let Some(f) = self.fields.get_mut(self.focus) else { return Reply::Stay };
        f.list.sel = i;
        if let Some(text) = i.and_then(|i| f.list.items.get(i)) {
            f.text.clone_from(text);
        }
        Reply::Pick(f.id)
    }

    fn advance(&mut self, back: bool) {
        let n = self.stops();
        for _ in 0..n {
            self.focus = (self.focus + if back { n - 1 } else { 1 }) % n;
            if self.stoppable(self.focus) {
                break;
            }
        }
        if let Some(f) = self.fields.get_mut(self.focus) {
            f.fresh = true;
        }
    }

    pub fn key(&mut self, key: u32, typed: Option<char>, window: R) -> Reply {
        if let Some(open) = &mut self.open {
            match key {
                ESCAPE => self.open = None,
                ENTER | PAD_ENTER | TAB => {
                    let sel = open.sel;
                    return self.choose(sel);
                }
                _ if open.step(key) => {}
                _ => typed.into_iter().for_each(|c| open.jump(c)),
            }
            return Reply::Stay;
        }
        self.message.clear();
        match key {
            ESCAPE => return Reply::Cancel,
            TAB => self.advance(false),
            BACKTAB => self.advance(true),
            _ => {}
        }
        if matches!(key, TAB | BACKTAB) {
            return Reply::Stay;
        }
        if let Some(b) = self.focus.checked_sub(self.fields.len()) {
            match key {
                ENTER | PAD_ENTER | 0x20 => return Reply::Press(b),
                LEFT | UP => self.advance(true),
                RIGHT | DOWN => self.advance(false),
                _ => {}
            }
            return Reply::Stay;
        }
        let f = &mut self.fields[self.focus];
        let enter = matches!(key, ENTER | PAD_ENTER);
        match &mut f.kind {
            Kind::Check(on) if key == 0x20 => *on = !*on,
            Kind::Choice if key == 0x20 || key == DOWN => self.drop_list(window),
            Kind::Choice => {
                if let Some(c) = typed {
                    f.list.jump(c);
                    let sel = f.list.sel;
                    return self.choose(sel);
                }
            }
            Kind::List if enter => return Reply::Open(f.id),
            Kind::List => {
                if f.list.step(key) {
                    return Reply::Pick(f.id);
                }
                if let Some(c) = typed {
                    f.list.jump(c);
                    return Reply::Pick(f.id);
                }
            }
            Kind::Palette => {
                let (n, at) = (f.list.items.len(), f.list.sel.unwrap_or(0));
                let row = PALETTE.0 as usize;
                f.list.sel = Some(match key {
                    LEFT => at.saturating_sub(1),
                    RIGHT => (at + 1).min(n - 1),
                    UP => at.checked_sub(row).unwrap_or(at),
                    DOWN => Some(at + row).filter(|i| *i < n).unwrap_or(at),
                    _ => at,
                });
            }
            Kind::Text => {
                f.edit(key, typed);
            }
            _ => {}
        }
        if enter { Reply::Press(0) } else { Reply::Stay }
    }

    pub fn wheel(&mut self, x: i32, y: i32, by: isize) {
        if let Some(open) = &mut self.open {
            open.scroll(by);
        } else if let Some(f) = self.fields.iter_mut().find(|f| matches!(f.kind, Kind::List) && f.list.r.has(x, y)) {
            f.list.scroll(by);
        }
    }

    pub fn press(&mut self, x: i32, y: i32, double: bool, window: R) -> Reply {
        if let Some(open) = &mut self.open {
            if !open.r.has(x, y) {
                self.open = None;
            } else if let Some(i) = open.at(x, y) {
                return self.choose(Some(i));
            }
            return Reply::Stay;
        }
        if let Some(i) = (0..self.buttons.len()).find(|i| self.button(*i).has(x, y)) {
            self.focus = self.fields.len() + i;
            self.down = Some(i);
            return Reply::Stay;
        }
        let Some(i) = self.fields.iter().position(|f| f.list.r.has(x, y) && !matches!(f.kind, Kind::Note | Kind::Samples(_))) else {
            return Reply::Stay;
        };
        self.focus = i;
        self.message.clear();
        let f = &mut self.fields[i];
        match &mut f.kind {
            Kind::Check(on) => *on = !*on,
            Kind::Choice => self.drop_list(window),
            Kind::Text => {
                f.fresh = false;
                f.caret = f.text.chars().count();
            }
            Kind::List => {
                if let Some(hit) = f.list.at(x, y) {
                    f.list.sel = Some(hit);
                    return if double { Reply::Open(f.id) } else { Reply::Pick(f.id) };
                }
            }
            Kind::Palette => {
                let hit = ((y - f.list.r.y) / PALETTE.1 * PALETTE.0 + (x - f.list.r.x) / PALETTE.1) as usize;
                if (x - f.list.r.x) / PALETTE.1 < PALETTE.0 && hit < f.list.items.len() {
                    f.list.sel = Some(hit);
                    if double {
                        return Reply::Press(0);
                    }
                }
            }
            Kind::Note | Kind::Samples(_) => {}
        }
        Reply::Stay
    }

    pub fn release(&mut self, x: i32, y: i32) -> Reply {
        match self.down.take() {
            Some(i) if self.button(i).has(x, y) => Reply::Press(i),
            _ => Reply::Stay,
        }
    }

    pub fn draw(&self, c: &mut Canvas) {
        c.raised(self.r);
        c.fill(R::new(self.r.x + 3, self.r.y + 3, self.r.w - 6, TITLE - 4), SELECT);
        c.styled(self.r.x + 9, self.r.y + 3, tr(&self.title), LIGHT, true);
        for (i, f) in self.fields.iter().enumerate() {
            f.draw(c, i == self.focus);
            if let Kind::Samples(styles) = &f.kind {
                let chosen = self.fields.iter().find(|f| f.id == "paper").and_then(|f| f.list.sel);
                if let Some(sample) = chosen.and_then(|i| styles.get(i)) {
                    sample.draw(c, f.list.r.inset(2), ["headerRow", "bandedRows", "firstColumn", "totalRow"].map(|id| self.on(id)));
                }
            }
        }
        let status = R::new(self.r.x + PAD, self.r.bottom() - BUTTON.1 - 30, self.r.w - 2 * PAD, LINE_H);
        c.text_in(status, &self.message, SELECT);
        for (i, label) in self.buttons.iter().enumerate() {
            c.button(self.button(i), tr(label), self.focus == self.fields.len() + i, self.down == Some(i));
        }
        if let Some(open) = &self.open {
            open.draw(c);
        }
    }
}

impl Field {
    fn draw(&self, c: &mut Canvas, focus: bool) {
        let r = self.list.r;
        let mid = r.y + (r.h - LINE_H) / 2;
        let label = if self.half { 96 } else { LABEL };
        if matches!(self.kind, Kind::Text | Kind::Choice) {
            c.text_in(R::new(r.x - label, r.y, label - 4, r.h), tr(self.label), INK);
        }
        match &self.kind {
            Kind::Note => c.text_in(r, &self.text, INK),
            Kind::Samples(_) => c.sunken(r, LIGHT),
            Kind::Check(on) => {
                let b = R::new(r.x, r.y + (r.h - 13) / 2, 13, 13);
                c.sunken(b, LIGHT);
                if *on {
                    c.tick(b.x + 3, b.y + 3, INK);
                }
                c.text(r.x + 19, mid, tr(self.label), INK);
                if focus {
                    let w = c.width(tr(self.label), false);
                    c.dotted(R::new(r.x + 17, mid, w + 4, LINE_H));
                }
            }
            Kind::Text | Kind::Choice => {
                c.sunken(r, LIGHT);
                let choice = matches!(self.kind, Kind::Choice);
                let inner = R::new(r.x + 3, r.y + 2, r.w - 6 - if choice { 17 } else { 0 }, r.h - 4);
                let lit = focus && (choice || self.fresh && !self.text.is_empty());
                let shown = if self.secret { "•".repeat(self.text.chars().count()) } else { self.text.clone() };
                // Long text slides left to keep the caret in the box.
                let before: String = shown.chars().take(self.caret).collect();
                let pen = if choice { 0 } else { c.width(&before, false) };
                let slide = (pen - inner.w + 4).max(0);
                let w = c.width(&shown, false).min(inner.w - 2) + 2;
                if lit {
                    c.fill(R::new(inner.x, inner.y, if choice { inner.w } else { w }, inner.h), SELECT);
                }
                let old = c.clip(c.clipped(inner));
                let ink = if lit { LIGHT } else { INK };
                if choice {
                    self.list.draw_item(c, R::new(inner.x + 1, inner.y, inner.w - 1, inner.h), &self.text, ink);
                } else {
                    c.text(inner.x + 1 - slide, mid, &shown, ink);
                }
                if focus && !choice {
                    c.fill(R::new(inner.x + 1 + pen - slide, inner.y + 1, 1, inner.h - 2), if lit { SHADE } else { INK });
                }
                c.clip(old);
                if choice {
                    let b = R::new(r.right() - 18, r.y + 2, 16, r.h - 4);
                    c.raised(b);
                    c.arrow(b.x + 8, b.y + b.h / 2, 1, INK);
                }
            }
            Kind::List => {
                self.list.draw(c);
                if focus {
                    c.dotted(r.inset(1));
                }
            }
            Kind::Palette => {
                c.fill(r, FACE);
                for (i, item) in self.list.items.iter().enumerate() {
                    let (col, row) = (i as i32 % PALETTE.0, i as i32 / PALETTE.0);
                    let cell = R::new(r.x + col * PALETTE.1, r.y + row * PALETTE.1, PALETTE.1, PALETTE.1);
                    let chosen = self.list.sel == Some(i);
                    c.sunken(cell, if chosen { SELECT } else { LIGHT });
                    let w = c.width(item, false);
                    c.text(cell.x + (cell.w - w) / 2, cell.y + 3, item, if chosen { LIGHT } else { INK });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BACKSPACE, DOWN, ENTER, ESCAPE, Field, Form, LEFT, R, Reply, TAB};

    const WINDOW: R = R { x: 0, y: 0, w: 640, h: 480 };

    fn form() -> Form {
        let choices = vec!["Left".to_owned(), "Right".to_owned()];
        let fields = vec![
            Field::note("Note"),
            Field::text("name", "Name", "old"),
            Field::choice("side", "Side", choices, "Left"),
            Field::check("on", "On", false),
        ];
        let mut form = Form::new("test", "Test", fields, &["OK", "Cancel"]);
        form.place(WINDOW);
        form
    }

    #[test]
    fn keyboard_reaches_every_control() {
        let mut f = form();
        f.key(u32::from('n'), Some('n'), WINDOW);
        f.key(u32::from('é'), Some('é'), WINDOW);
        f.key(LEFT, None, WINDOW);
        f.key(BACKSPACE, None, WINDOW);
        assert_eq!(f.get("name"), "é");
        f.key(TAB, None, WINDOW);
        f.key(DOWN, None, WINDOW);
        f.key(DOWN, None, WINDOW);
        assert_eq!(f.key(ENTER, None, WINDOW), Reply::Pick("side"));
        assert_eq!(f.get("side"), "Right");
        f.key(TAB, None, WINDOW);
        f.key(0x20, Some(' '), WINDOW);
        assert!(f.on("on") && f.changed("on"));
        f.key(TAB, None, WINDOW);
        f.key(TAB, None, WINDOW);
        assert_eq!(f.key(ENTER, None, WINDOW), Reply::Press(1));
        assert_eq!(f.key(ESCAPE, None, WINDOW), Reply::Cancel);
    }

    #[test]
    fn a_button_acts_only_when_released_over_it() {
        let mut f = form();
        let ok = f.button(0);
        f.press(ok.x + 2, ok.y + 2, false, WINDOW);
        assert_eq!(f.release(0, 0), Reply::Stay);
        f.press(ok.x + 2, ok.y + 2, false, WINDOW);
        assert_eq!(f.release(ok.x + 2, ok.y + 2), Reply::Press(0));
    }
}
