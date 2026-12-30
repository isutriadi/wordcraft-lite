//! Everything around the page: menus, toolbars, ruler, scroll bars and the status bar.
use std::path::PathBuf;

use serde_json::json;
use wordcraft_doc::StoryRef;
use wordcraft_doc::props::{TabAlign, TabStop};
use wordcraft_layout::ViewMode;

use super::canvas::{CHECKED, Canvas, DARK, FACE, HOT, INK, LIGHT, MENU, PRESSED, R, RULE, SELECT, SHADE};
use crate::lang::{fill, tr};

use super::colors::Colors;
use super::equation::{self, Board, Picture};
use super::form::{self, List};
use super::keep;
use super::menu::{self, BARS, DRAWING, EQUATION, Item, MENUS, Tool};
use super::tabs::draw_mark;
use super::{App, Drag};
use crate::{Result, TITLE};

const MENU_H: i32 = 22;
const BAR_H: i32 = 26;
const RULER_H: i32 = 20;
const STATUS_H: i32 = 22;
const SCROLL: i32 = 16;
const ITEM_H: i32 = 20;
const LINE_ITEM_H: i32 = 5;
/// The strip of icons and ticks at the left of a menu.
const STRIP: i32 = 24;
/// Widths of the status bar's boxes: page, count, height, line, tracking, overtype, message.
const CELLS: [i32; 7] = [112, 54, 78, 112, 38, 38, 0];
/// Toolbars over the page.
const UPPER: usize = 2;
/// Points in a centimetre at 100%.
pub(super) const CM: f32 = 72.0 / 2.54;
/// Indents snap to quarter centimetres.
pub(super) const SNAP: f32 = CM / 4.0;

pub(super) struct Entry {
    label: String,
    keys: &'static str,
    act: String,
    gray: bool,
    ticked: bool,
    items: &'static [Item],
}

impl Entry {
    pub fn new(label: &str, act: String) -> Self {
        Self { label: label.to_owned(), keys: "", act, gray: false, ticked: false, items: &[] }
    }
}

/// One menu of those open: the first, and the menus opened from it.
pub(super) struct Level {
    entries: Vec<Entry>,
    sel: Option<usize>,
    r: R,
}

impl Level {
    fn row(&self, i: usize) -> R {
        let y = self.r.y + 2 + self.entries[..i].iter().map(entry_h).sum::<i32>();
        R::new(self.r.x + 2, y, self.r.w - 4, entry_h(&self.entries[i]))
    }

    /// Whether one of the entries does `act`.
    pub fn has(&self, act: &str) -> bool {
        self.entries.iter().any(|e| e.act == act)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.entries.len()).find(|i| !self.entries[*i].label.is_empty() && self.row(*i).has(x, y))
    }
}

pub(super) enum Popup {
    Menu { index: Option<usize>, levels: Vec<Level> },
    List { act: &'static str, list: List },
    Colors(Box<Colors>),
    Board(Board),
}

impl Popup {
    pub fn area(&self) -> R {
        match self {
            Self::Menu { levels, .. } => levels.iter().fold(R::default(), |all, l| if all.empty() { l.r } else { all.join(l.r) }),
            Self::List { list, .. } => list.r,
            Self::Colors(colors) => colors.r,
            Self::Board(board) => board.r,
        }
    }
}

/// How a toolbar control looks now.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Face {
    text: String,
    down: bool,
    gray: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Marker {
    First,
    Left,
    Right,
}

/// Window positions of the text area and the paragraph's indents.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Ruler {
    paper: (i32, i32),
    pub text: (i32, i32),
    marks: Option<[i32; 3]>,
    pub tabs: Vec<(i32, TabStop)>,
    cm: f32,
}

#[derive(Clone, Default, PartialEq)]
pub(super) struct Status {
    message: String,
    cells: [String; 4],
    lit: [bool; 2],
    thumbs: [R; 2],
}

fn entry_h(e: &Entry) -> i32 {
    if e.label.is_empty() { LINE_ITEM_H } else { ITEM_H }
}

fn tool_width(tool: &Tool) -> i32 {
    match tool {
        Tool::Button { .. } | Tool::Sample { .. } => 24,
        Tool::Combo { w, .. } => w + 4,
        Tool::Gap => 8,
    }
}

fn step(entries: &[Entry], from: Option<usize>, back: bool) -> Option<usize> {
    let n = entries.len();
    let start = from.unwrap_or(if back { 0 } else { n.checked_sub(1)? });
    (1..=n).map(|k| if back { (start + n - k) % n } else { (start + k) % n }).find(|i| !entries[*i].label.is_empty())
}

impl App {
    pub(super) fn top(&self) -> i32 {
        MENU_H + BAR_H * self.bars.iter().filter(|b| **b).count() as i32
    }

    /// Show the Equation toolbar while an equation is edited, or else the Drawing toolbar.
    pub(super) fn sync_foot(&mut self) {
        let next = if self.s.math.is_some() { Some(EQUATION) } else { self.drawing.then_some(DRAWING) };
        if next == self.foot {
            return;
        }
        let same_height = next.is_some() == self.foot.is_some();
        self.foot = next;
        if self.tool.is_some_and(|(b, _)| b >= UPPER) {
            self.tool = None;
        }
        if next == Some(EQUATION) && self.samples.is_empty() {
            self.samples = equation::faces();
        }
        if same_height { self.mark(self.foot()) } else { self.arrange() }
    }

    /// The toolbar under the page, as in the classic window.
    pub(super) fn foot(&self) -> R {
        let h = if self.foot.is_some() { BAR_H } else { 0 };
        R::new(0, self.c.h - STATUS_H - h, self.c.w, h)
    }

    pub(super) fn ruler_rect(&self) -> R {
        R::new(0, self.top(), self.pane_rect().x, if self.s.view.ruler { RULER_H } else { 0 })
    }

    /// One box of the status bar. The last takes the rest of the width.
    fn cell_rect(&self, index: usize) -> R {
        let bar = self.status_rect();
        let x = 2 + CELLS[..index].iter().map(|w| w + 2).sum::<i32>();
        let w = if CELLS[index] == 0 { bar.w - x - 2 } else { CELLS[index] };
        R::new(x, bar.y + 2, w, STATUS_H - 4)
    }

    fn status_rect(&self) -> R {
        R::new(0, self.c.h - STATUS_H, self.c.w, STATUS_H)
    }

    pub(super) fn page_area(&mut self) -> R {
        let y = self.ruler_rect().bottom();
        let x = self.side_rect().w;
        let w = self.pane_rect().x - SCROLL - x;
        let page = self.s.layout().pages.iter().map(|p| p.w).fold(0.0, f32::max);
        let wide = !self.fit && page * self.view.scale() + 24.0 > w as f32;
        R::new(x, y, w, self.foot().y - y - if wide { SCROLL } else { 0 })
    }

    fn tool_rect(&self, bar: usize, index: usize) -> R {
        let x = 4 + BARS[bar][..index].iter().map(tool_width).sum::<i32>();
        let y = if bar >= UPPER { self.foot().y } else { MENU_H + self.bars[..bar].iter().filter(|b| **b).count() as i32 * BAR_H };
        R::new(x, y + 1, tool_width(&BARS[bar][index]), BAR_H - 2)
    }

    fn tools(&self) -> impl Iterator<Item = (usize, usize, &'static Tool)> + use<> {
        let bars = self.bars;
        (0..UPPER)
            .filter(move |b| bars[*b])
            .chain(self.foot)
            .map(|b| (b, BARS[b]))
            .flat_map(|(b, bar)| bar.iter().enumerate().map(move |(i, t)| (b, i, t)))
    }

    pub(super) fn tool_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        self.tools().find(|(b, i, t)| !matches!(t, Tool::Gap) && self.tool_rect(*b, *i).has(x, y)).map(|(b, i, _)| (b, i))
    }

    pub(super) fn find_tool(&self, name: &str) -> Option<((usize, usize), R)> {
        let wanted = |t: &Tool| t.act().and_then(|a| a.strip_prefix("ui:")) == Some(name);
        self.tools().find(|(_, _, t)| wanted(t)).map(|(b, i, _)| ((b, i), self.tool_rect(b, i)))
    }

    /// Light up the menu title under the pointer.
    pub(super) fn point_at_title(&mut self, x: i32, y: i32) {
        let title = if y < MENU_H { self.title_at(x, y) } else { None };
        if title == self.title {
            return;
        }
        for i in [self.title, title].into_iter().flatten() {
            let r = self.title_rect(i);
            self.mark(r);
        }
        self.title = title;
    }

    fn title_at(&mut self, x: i32, y: i32) -> Option<usize> {
        (0..MENUS.len()).find(|i| self.title_rect(*i).has(x, y))
    }

    /// Show or hide a toolbar over the page.
    pub(super) fn toggle_bar(&mut self, bar: usize) {
        self.bars[bar] = !self.bars[bar];
        self.tool = None;
        self.arrange();
    }

    /// Light up the first toolbar control for the keyboard.
    pub(super) fn enter_bars(&mut self) {
        let first = self.tools().next().map(|t| (t.0, t.1));
        self.on_bar = first.is_some();
        self.point_at(first);
        if !self.on_bar {
            self.enter_pane();
        }
    }

    /// Light up the toolbar control under the pointer or keyboard.
    pub(super) fn point_at(&mut self, tool: Option<(usize, usize)>) {
        if tool == self.tool {
            return;
        }
        for (b, i) in [self.tool, tool].into_iter().flatten() {
            self.mark(self.tool_rect(b, i));
        }
        self.tool = tool;
        self.sync_status();
    }

    pub(super) fn bar_key(&mut self, key: u32) -> Result<()> {
        let (b, i) = self.tool.unwrap_or((0, 0));
        let stops: Vec<_> = self.tools().filter(|t| !matches!(t.2, Tool::Gap)).map(|t| (t.0, t.1)).collect();
        let at = stops.iter().position(|s| *s == (b, i)).unwrap_or(0);
        match key {
            form::LEFT => self.point_at(stops.get((at + stops.len() - 1) % stops.len()).copied()),
            form::RIGHT | form::TAB => self.point_at(stops.get((at + 1) % stops.len()).copied()),
            form::UP => self.point_at(stops.iter().rfind(|s| s.0 < b && s.1 == 0).or(stops.first()).copied()),
            form::DOWN => self.point_at(stops.iter().find(|s| s.0 > b).copied().or(self.tool)),
            form::ENTER | form::PAD_ENTER | 0x20 => return self.press_tool(b, i),
            form::F6 => {
                self.on_bar = false;
                self.point_at(None);
                self.enter_pane();
            }
            _ => {
                self.on_bar = false;
                self.point_at(None);
            }
        }
        Ok(())
    }

    fn press_tool(&mut self, bar: usize, index: usize) -> Result<()> {
        self.on_bar = false;
        BARS[bar][index].act().map_or(Ok(()), |act| self.act(act))
    }

    // ---- Menus ----

    pub(super) fn entries(&self, items: &[Item]) -> Vec<Entry> {
        let ticked = |act: &str| match act {
            "view.marks" => self.s.view.marks,
            "view.draft" => self.s.view.mode == ViewMode::Draft,
            "view.printLayout" => self.s.view.mode == ViewMode::Print,
            "view.outline" => self.s.view.mode == ViewMode::Outline,
            "view.fieldCodes" => self.s.view.field_codes,
            "review.markup" => self.s.view.show_markup,
            "ui:standardBar" => self.bars[0],
            "ui:formattingBar" => self.bars[1],
            "ui:ruler" => self.s.view.ruler,
            "ui:drawing" => self.drawing,
            "equation.display" => wordcraft_engine::cmd::equation::at_caret(&self.s).is_some_and(|e| e.0),
            "ui:fitWidth" => self.fit,
            _ if act.starts_with("ui:pane") => self.pane_shows(act),
            "review.trackChanges" => self.s.doc.settings.track_changes,
            _ => act.strip_prefix("ui:stop:").is_some_and(|to| self.stop_is(to)),
        };
        let gray = |act: &str| match act {
            "ui:pane:deleteStyle" => self.style_is_builtin(),
            "ui:pane:edit" => self.comment_has_lines(),
            "ui:crop" => self.s.why_disabled("picture.crop").is_some(),
            "ui:recover" => self.s.recovery_documents().is_empty(),
            "ui:object" => self.object_rect().is_none() && !self.in_text_box(),
            "ui:splitCells" | "ui:tableProperties" | "ui:tableStyle" | "ui:formula" => self.s.why_disabled("table.selectTable").is_some(),
            act => !act.is_empty() && !act.starts_with("ui:") && self.s.why_disabled(menu::parse(act).0).is_some(),
        };
        items
            .iter()
            .map(|i| Entry {
                label: tr(i.label).to_owned(),
                keys: i.keys,
                act: i.act.to_owned(),
                gray: if i.items.is_empty() { gray(i.act) } else { i.items.iter().all(|i| i.label.is_empty() || gray(i.act)) },
                ticked: ticked(i.act),
                items: i.items,
            })
            .collect()
    }

    fn title_rect(&mut self, index: usize) -> R {
        let mut x = 4;
        for (i, m) in MENUS.iter().enumerate() {
            let w = self.c.width(&tr(m.title).replace('&', ""), false) + 14;
            if i == index {
                return R::new(x, 1, w, MENU_H - 2);
            }
            x += w;
        }
        R::default()
    }

    pub(super) fn open_menu(&mut self, index: usize) {
        self.close_popup();
        let mut entries = self.entries(MENUS[index].items);
        if entries.is_empty() {
            for (n, d) in self.s.documents().into_iter().enumerate().take(9) {
                let star = if d.dirty { " *" } else { "" };
                entries.push(Entry {
                    label: format!("&{} {}{star}", n + 1, d.title),
                    keys: "",
                    act: format!("ui:window{}", d.id),
                    gray: false,
                    ticked: d.active,
                    items: &[],
                });
            }
        }
        self.title = None;
        if index == 0 && !self.keep.recent.is_empty() {
            let home = std::env::var_os("HOME").map(PathBuf::from);
            let at = entries.len().saturating_sub(2);
            let files = self.keep.recent.iter().enumerate();
            let files = files.map(|(i, p)| Entry::new(&format!("&{} {}", i + 1, keep::short(p, home.as_deref())), format!("ui:recent{i}")));
            entries.splice(at..at, std::iter::once(Entry::new("", String::new())).chain(files));
        }
        let title = self.title_rect(index);
        self.show_menu(Some(index), entries, title.x, title.bottom() - 1);
        self.mark(title);
    }

    pub(super) fn context(&mut self, x: i32, y: i32) {
        let entries = if self.s.math.is_some() {
            self.equation_menu()
        } else {
            self.entries(if self.object_rect().is_some() {
                menu::OBJECT_CONTEXT
            } else if self.in_table() {
                menu::TABLE_CONTEXT
            } else {
                menu::CONTEXT
            })
        };
        self.show_menu(None, entries, x, y);
    }

    pub(super) fn show_menu(&mut self, index: Option<usize>, entries: Vec<Entry>, x: i32, y: i32) {
        let (w, h) = self.menu_size(&entries);
        let r = R::new(x.min(self.c.w - w).max(0), y.min(self.c.h - h).max(0), w, h);
        self.mark(r);
        let sel = step(&entries, None, false);
        self.popup = Some(Popup::Menu { index, levels: vec![Level { entries, sel, r }] });
    }

    fn menu_size(&mut self, entries: &[Entry]) -> (i32, i32) {
        let mut w = 120;
        for e in entries {
            w = w.max(self.c.width(&e.label.replace('&', ""), false) + self.c.width(e.keys, false) + STRIP + 48);
        }
        (w, entries.iter().map(entry_h).sum::<i32>() + 4)
    }

    /// Open the menu under entry `i` of the last open menu, to its right if there is room.
    fn open_under(&mut self, i: usize, keyboard: bool) {
        let Some(Popup::Menu { levels, .. }) = &mut self.popup else { return };
        let Some(level) = levels.last_mut() else { return };
        let items = level.entries[i].items;
        if items.is_empty() || level.entries[i].gray {
            return;
        }
        level.sel = Some(i);
        let (from, row) = (level.r, level.row(i));
        let entries = self.entries(items);
        let (w, h) = self.menu_size(&entries);
        let right = from.right() - 2;
        let x = if right + w <= self.c.w { right } else { (from.x + 2 - w).max(0) };
        let r = R::new(x, (row.y - 2).min(self.c.h - h).max(0), w, h);
        let sel = if keyboard { step(&entries, None, false) } else { None };
        if let Some(Popup::Menu { levels, .. }) = &mut self.popup {
            levels.push(Level { entries, sel, r });
        }
        self.mark(from.join(r));
    }

    /// Close the menus opened after the first `keep`.
    fn close_under(&mut self, keep: usize) {
        let Some(popup) = &mut self.popup else { return };
        let area = popup.area();
        if let Popup::Menu { levels, .. } = popup {
            levels.truncate(keep.max(1));
        }
        self.mark(area);
    }

    pub(super) fn close_popup(&mut self) {
        let Some(popup) = self.popup.take() else { return };
        self.mark(popup.area());
        if let Popup::Menu { index: Some(i), .. } = popup {
            let title = self.title_rect(i);
            self.mark(title);
        }
        self.point_at(None);
    }

    fn pick(&mut self, i: usize) -> Result<()> {
        let Some(Popup::Menu { levels, .. }) = &self.popup else { return Ok(()) };
        let Some(e) = levels.last().and_then(|l| l.entries.get(i)).filter(|e| !e.label.is_empty() && !e.gray) else { return Ok(()) };
        if !e.items.is_empty() {
            self.open_under(i, true);
            return Ok(());
        }
        let act = e.act.clone();
        if let Some(id) = act.strip_prefix("ui:window").and_then(|id| id.parse().ok()) {
            self.close_popup();
            if let Err(e) = self.s.switch_document(id) {
                self.say(&e.to_string());
            }
            self.follow = true;
            self.arrange();
            return Ok(());
        }
        self.act(&act)
    }

    pub(super) fn popup_key(&mut self, key: u32, typed: Option<char>) -> Result<()> {
        if self.colors_key(key)? || self.board_key(key)? {
            return Ok(());
        }
        let depth = if let Some(Popup::Menu { levels, .. }) = &self.popup { levels.len() } else { 0 };
        if depth > 1 && matches!(key, form::ESCAPE | form::LEFT) {
            self.close_under(depth - 1);
            return Ok(());
        }
        if matches!(key, form::ESCAPE | 0xffc7) {
            self.close_popup();
            self.on_bar = false;
            return Ok(());
        }
        let enter = matches!(key, form::ENTER | form::PAD_ENTER);
        let Some(popup) = &mut self.popup else { return Ok(()) };
        let area = popup.area();
        match popup {
            Popup::List { act, list } => {
                if enter {
                    let (act, item) = (*act, list.sel.and_then(|i| list.items.get(i)).cloned());
                    return match item {
                        Some(item) => self.choose(act, &item),
                        None => Ok(()),
                    };
                }
                if !list.step(key) {
                    typed.into_iter().for_each(|c| list.jump(c));
                }
            }
            Popup::Menu { index, levels } => {
                let Some(Level { entries, sel, .. }) = levels.last_mut() else { return Ok(()) };
                let under = sel.filter(|i| !entries[*i].items.is_empty() && !entries[*i].gray);
                match (key, *index) {
                    (form::UP, _) => *sel = step(entries, *sel, true),
                    (form::DOWN, _) => *sel = step(entries, *sel, false),
                    (form::RIGHT, index) => match (under, index) {
                        (Some(i), _) => self.open_under(i, true),
                        (None, Some(i)) => self.open_menu((i + 1) % MENUS.len()),
                        _ => {}
                    },
                    (form::LEFT, Some(i)) => self.open_menu((i + MENUS.len() - 1) % MENUS.len()),
                    _ => {
                        let hit = if enter { *sel } else { typed.and_then(|c| menu::access(entries.iter().map(|e| e.label.as_str()), c)) };
                        if let Some(i) = hit {
                            return self.pick(i);
                        }
                    }
                }
            }
            Popup::Colors(_) | Popup::Board(_) => {}
        }
        self.mark(area);
        Ok(())
    }

    /// The open menu under the pointer, and its entry there.
    fn entry_at(&self, x: i32, y: i32) -> Option<(usize, Option<usize>)> {
        let Some(Popup::Menu { levels, .. }) = &self.popup else { return None };
        let depth = levels.iter().rposition(|l| l.r.has(x, y))?;
        Some((depth, levels[depth].at(x, y)))
    }

    pub(super) fn popup_press(&mut self, x: i32, y: i32) -> Result<()> {
        if self.colors_press(x, y) || self.board_press(x, y)? {
            return Ok(());
        }
        if let Some((depth, i)) = self.entry_at(x, y) {
            let Some(i) = i else { return Ok(()) };
            self.close_under(depth + 1);
            return self.pick(i);
        }
        match &mut self.popup {
            Some(Popup::List { act, list }) if list.r.has(x, y) => {
                let (act, r) = (*act, list.r);
                let item = list.at(x, y).and_then(|i| list.items.get(i)).cloned();
                self.mark(r);
                match item {
                    Some(item) => self.choose(act, &item),
                    None => Ok(()),
                }
            }
            Some(Popup::Menu { index, .. }) => {
                let from = *index;
                self.close_popup();
                match self.title_at(x, y) {
                    Some(i) if Some(i) != from => self.open_menu(i),
                    _ => {}
                }
                Ok(())
            }
            _ => {
                self.close_popup();
                Ok(())
            }
        }
    }

    pub(super) fn popup_motion(&mut self, x: i32, y: i32) {
        if self.colors_motion(x, y) || self.board_motion(x, y) {
            return;
        }
        if let Some((depth, Some(i))) = self.entry_at(x, y) {
            let Some(Popup::Menu { levels, .. }) = &mut self.popup else { return };
            if levels[depth].sel != Some(i) {
                levels[depth].sel = Some(i);
                self.close_under(depth + 1);
                self.open_under(i, false);
            } else if levels.len() == depth + 1 {
                self.open_under(i, false);
            }
            return;
        }
        let over = if y < MENU_H { self.title_at(x, y) } else { None };
        if let (Some(i), Some(Popup::Menu { index: Some(now), .. })) = (over, &self.popup)
            && i != *now
        {
            self.open_menu(i);
        }
    }

    // ---- Pointer on the bars ----

    pub(super) fn click_chrome(&mut self, x: i32, y: i32) -> Result<()> {
        if let Some(i) = self.title_at(x, y) {
            self.open_menu(i);
            return Ok(());
        }
        if let Some((b, i)) = self.tool_at(x, y) {
            return self.press_tool(b, i);
        }
        if self.click_pane(x, y)? {
            return Ok(());
        }
        if self.ruler_rect().has(x, y) {
            if self.kind_rect().has(x, y) {
                self.turn_kind(false);
                return Ok(());
            }
            return self.click_ruler(x);
        }
        if self.side_rect().has(x, y) {
            return self.press_side(y);
        }
        for down in [true, false] {
            let (track, thumb) = self.thumb(down);
            let whole = if down {
                R { y: track.y - SCROLL, h: track.h + 2 * SCROLL, ..track }
            } else {
                R { x: track.x - SCROLL, w: track.w + 2 * SCROLL, ..track }
            };
            if !whole.has(x, y) {
                continue;
            }
            let (at, from, to, room) = if down { (y, thumb.y, thumb.bottom(), track.h) } else { (x, thumb.x, thumb.right(), track.w) };
            if thumb.has(x, y) {
                self.drag = Some(if down { Drag::Down(at - from) } else { Drag::Across(at - from) });
                return Ok(());
            }
            let by = if track.has(x, y) { room - 40 } else { 40 };
            let by = if at < from {
                -by
            } else if at >= to {
                by
            } else {
                0
            };
            let (sx, sy) = self.view.scroll;
            if down { self.scroll(sx, sy + by) } else { self.scroll(sx + by, sy) }
        }
        Ok(())
    }

    fn click_ruler(&mut self, x: i32) -> Result<()> {
        let Some([first, left, right]) = self.ruler.marks else { return Ok(()) };
        // First line above, hanging indent below: they often share a place, and a click takes the upper half.
        let upper = self.click.2 < self.ruler_rect().y + RULER_H / 2;
        // A tab stop beside an indent is the nearer of the two.
        let stop = self.stop_at(x);
        let gap = self.ruler.tabs.iter().map(|t| (x - t.0).abs()).min().unwrap_or(i32::MAX);
        let near = |at: i32| (x - at).abs() <= 6 && (x - at).abs() <= gap;
        let marker = if near(first) && (upper || !near(left)) {
            Marker::First
        } else if near(left) {
            Marker::Left
        } else if near(right) {
            Marker::Right
        } else {
            if stop.is_some() || (x > self.ruler.text.0 && x < self.ruler.text.1) {
                return self.press_stop(x, stop);
            }
            return Ok(());
        };
        self.drag = Some(Drag::Indent(marker, x));
        Ok(())
    }

    /// A ruler position in points from the left margin.
    pub(super) fn snap(&self, x: i32) -> f32 {
        let pt = (x - self.ruler.text.0) as f32 / self.view.scale();
        (pt / SNAP).round() * SNAP
    }

    pub(super) fn set_indent(&mut self, marker: Marker, x: i32) -> Result<()> {
        let Some([_, left, _]) = self.ruler.marks else { return Ok(()) };
        let params = match marker {
            Marker::First => json!({"firstLine": self.snap(x) - (left - self.ruler.text.0) as f32 / self.view.scale()}),
            Marker::Left => json!({"left": self.snap(x)}),
            Marker::Right => json!({"right": (self.snap(self.ruler.text.1) - self.snap(x))}),
        };
        self.command("para.indents", &params)
    }

    /// A scroll bar's track, without its arrows, and its thumb.
    pub(super) fn thumb(&self, down: bool) -> (R, R) {
        let area = self.view.area;
        let (w, h) = self.view.content();
        let size = |room: i32, content: i32| (room * room / content.max(1)).clamp(20.min(room), room);
        let place =
            |room: i32, size: i32, at: i32, content: i32, shown: i32| ((room - size) as i64 * at as i64 / (content - shown).max(1) as i64) as i32;
        if down {
            let track = R::new(area.right(), area.y + SCROLL, SCROLL, area.h - 2 * SCROLL);
            let size = if h <= area.h { track.h } else { size(track.h, h) };
            (track, R::new(track.x, track.y + place(track.h, size, self.view.scroll.1, h, area.h), SCROLL, size))
        } else if self.foot().y > area.bottom() {
            let track = R::new(area.x + SCROLL, area.bottom(), area.w - 2 * SCROLL, SCROLL);
            let size = if w <= area.w { track.w } else { size(track.w, w) };
            (track, R::new(track.x + place(track.w, size, self.view.scroll.0, w, area.w), track.y, size, SCROLL))
        } else {
            (R::default(), R::default())
        }
    }

    // ---- Keeping up with the session ----

    pub(super) fn sync_bars(&mut self) -> Result<()> {
        let faces = self.new_faces();
        for (b, i, _) in self.tools() {
            if self.faces.get(b).and_then(|f| f.get(i)) != faces.get(b).and_then(|f| f.get(i)) {
                self.mark(self.tool_rect(b, i));
            }
        }
        self.faces = faces;
        self.sync_pane();
        let ruler = self.new_ruler();
        if ruler != self.ruler {
            self.ruler = ruler;
            self.mark(self.ruler_rect());
        }
        let side = self.new_side();
        if side != self.side {
            self.side = side;
            self.mark(self.side_rect());
        }
        self.sync_status();
        let star = if self.s.dirty { "*" } else { "" };
        let title = format!("{}{star} - {TITLE}", self.name());
        self.win.set_title(&title)
    }

    /// Name of the style at the cursor, as the toolbar shows it.
    pub(super) fn style_name(&self) -> &str {
        self.faces.get(1).and_then(|bar| bar.first()).map_or("", |f| &f.text)
    }

    fn new_faces(&mut self) -> Vec<Vec<Face>> {
        let state = self.s.run("format.state", &json!({})).unwrap_or_default();
        let align = self.view.layout.para_props_at(&self.s.sel.focus, self.s.page_hint).map(|p| p.align);
        let text = |key: &str| state[key].as_str().unwrap_or_default().to_owned();
        let face = |tool: &Tool| match tool {
            Tool::Gap | Tool::Sample { .. } => Face::default(),
            Tool::Combo { act, .. } => {
                let text = match *act {
                    "ui:zoomList" => format!("{:.0}%", self.view.zoom * 100.0),
                    "ui:styleList" => text("styleName"),
                    "ui:fontList" => text("font"),
                    "ui:shapeList" => tr("AutoShapes").to_owned(),
                    "ui:math:formulas" => tr("Formulas").to_owned(),
                    _ => state["size"].as_f64().map(form::number).unwrap_or_default(),
                };
                Face { text, ..Face::default() }
            }
            Tool::Button { act, .. } => {
                let aligned = |to: wordcraft_doc::props::Align| align == Some(to);
                let down = match *act {
                    "format.bold" => state["bold"] == true,
                    "format.italic" => state["italic"] == true,
                    "format.underline" => state["underline"] == true,
                    "para.alignLeft" => aligned(wordcraft_doc::props::Align::Left),
                    "para.alignCenter" => aligned(wordcraft_doc::props::Align::Center),
                    "para.alignRight" => aligned(wordcraft_doc::props::Align::Right),
                    "para.justify" => aligned(wordcraft_doc::props::Align::Justify),
                    "view.marks" => self.s.view.marks,
                    "ui:drawing" => self.drawing,
                    _ if act.starts_with("ui:draw:") => self.brush == act.strip_prefix("ui:draw:"),
                    "edit.formatPainter" => self.s.painter.is_some(),
                    _ => false,
                };
                let gray =
                    matches!(*act, "edit.undo" | "edit.redo" | "edit.cut" | "edit.copy" | "arrange.rotate") && self.s.why_disabled(act).is_some();
                Face { text: String::new(), down, gray }
            }
        };
        BARS.iter().map(|bar| bar.iter().map(face).collect()).collect()
    }

    fn new_ruler(&self) -> Ruler {
        if !self.s.view.ruler {
            return Ruler::default();
        }
        let hint = self.s.page_hint;
        let pos = &self.s.sel_ends().focus;
        let index = self.view.layout.caret_on(pos, hint).map_or(0, |c| c.page);
        let Some(page) = self.view.layout.pages.get(index) else { return Ruler::default() };
        let (paper, scale) = (self.view.page_rect(index), self.view.scale());
        let at = |pt: f32| paper.x + (pt * scale).round() as i32;
        let text = (page.body.x, page.body.x + page.body.w);
        let props = self.view.layout.para_props_at(pos, hint).filter(|_| pos.story == StoryRef::Body && !self.in_table());
        let mut marks = props.map(|p| [at(text.0 + p.indent_left + p.indent_first), at(text.0 + p.indent_left), at(text.1 - p.indent_right)]);
        if let (Some(m), Some(Drag::Indent(marker, x))) = (&mut marks, self.drag) {
            m[marker as usize] = x;
        }
        let mut tabs: Vec<TabStop> = props.map(|p| p.tabs.iter().copied().filter(|t| t.align != TabAlign::Clear).collect()).unwrap_or_default();
        if let Some(Drag::Stop(held)) = self.drag {
            tabs = held.among(tabs.into_iter());
        }
        let tabs = tabs.into_iter().map(|t| (at(text.0 + t.pos), t)).collect();
        Ruler { paper: (paper.x, paper.right()), text: (at(text.0), at(text.1)), marks, tabs, cm: CM * scale }
    }

    pub(super) fn sync_status(&mut self) {
        let layout = &self.view.layout;
        let caret = layout.caret_on(&self.s.sel_ends().focus, self.s.page_hint);
        let page = caret.as_ref().map_or(0, |c| c.page);
        let (line, column) = self.line_and_column();
        let section = layout.pages.get(page).map_or(1, |p| p.section + 1);
        let tip = match &self.popup {
            Some(Popup::Board(board)) => Some(board.tip()),
            _ => self.tool.and_then(|(b, i)| BARS[b][i].tip()),
        };
        let next = Status {
            message: tip.map_or_else(|| self.notice.clone(), |t| tr(t).to_owned()),
            cells: [
                fill(tr("Page {0}   Sec {1}"), &[&(page + 1).to_string(), &section.to_string()]),
                format!("{}/{}", page + 1, layout.pages.len()),
                fill(tr("At {0} cm"), &[&format!("{:.1}", caret.map_or(0.0, |c| c.top / CM))]),
                fill(tr("Ln {0}   Col {1}"), &[&line.to_string(), &column.to_string()]),
            ],
            lit: [self.s.doc.settings.track_changes, self.s.prefs.overtype],
            thumbs: [self.thumb(true).1, self.thumb(false).1],
        };
        if next.thumbs != self.status.thumbs {
            for down in [true, false] {
                let (track, _) = self.thumb(down);
                self.mark(R::new(track.x - SCROLL, track.y - SCROLL, track.w + 2 * SCROLL, track.h + 2 * SCROLL).cut(self.scroll_bars(down)));
            }
        }
        let old = std::mem::replace(&mut self.status, next);
        let now = &self.status;
        let mut stale = [false; CELLS.len()];
        for (i, cell) in stale.iter_mut().enumerate() {
            *cell = match i {
                0..4 => old.cells[i] != now.cells[i],
                4 | 5 => old.lit[i - 4] != now.lit[i - 4],
                _ => old.message != now.message,
            };
        }
        for (i, _) in stale.iter().enumerate().filter(|(_, s)| **s) {
            self.mark(self.cell_rect(i));
        }
    }

    fn scroll_bars(&self, down: bool) -> R {
        let area = self.view.area;
        if down {
            R::new(area.right(), area.y, SCROLL, area.h)
        } else {
            R::new(area.x, area.bottom(), area.w + SCROLL, self.foot().y - area.bottom())
        }
    }

    // ---- Painting ----

    pub(super) fn paint(&mut self) -> Result<()> {
        // Marks were joined one at a time, so earlier ones may overlap by now.
        let mut damage: Vec<R> = Vec::new();
        for r in std::mem::take(&mut self.damage) {
            match damage.iter_mut().find(|d| !d.cut(r).empty()) {
                Some(d) => *d = d.join(r),
                None => damage.push(r),
            }
        }
        // A scroll moves the picture already on screen and sends only what differs from it.
        let area = self.view.area;
        let dy = std::mem::take(&mut self.scrolled);
        if !std::mem::take(&mut self.exposed) && dy != 0 && dy.abs() < area.h {
            self.win.shift(area, dy)?;
            self.c.shift(area, dy);
            let mut before = std::mem::take(&mut self.shifted);
            self.c.copy(area, &mut before);
            self.c.clip(area);
            self.draw(area);
            for r in self.c.changes(area, &before) {
                self.win.put(&self.c, r)?;
            }
            self.shifted = before;
            damage.retain(|r| r.cut(area) != *r);
        }
        for r in damage {
            self.c.clip(r);
            self.draw(r);
            self.win.put(&self.c, r)?;
        }
        use x11rb::connection::Connection;
        self.win.conn.flush()?;
        Ok(())
    }

    fn draw(&mut self, r: R) {
        let touches = |a: R| !a.cut(r).empty();
        if touches(R::new(0, 0, self.c.w, self.top())) || touches(self.foot()) {
            self.draw_bars();
        }
        if touches(self.ruler_rect()) {
            self.draw_ruler();
        }
        if touches(self.side_rect()) {
            self.draw_side();
        }
        if touches(self.pane_rect()) {
            self.draw_pane();
        }
        if touches(self.view.area) {
            self.view.draw(&mut self.c);
            for s in &self.selected {
                self.c.invert(*s);
            }
            self.c.invert(self.caret);
            self.c.invert(self.guide);
            let old = self.c.clip(self.view.area.cut(r));
            self.frame.draw(&mut self.c);
            self.c.clip(old);
        }
        for down in [true, false] {
            if touches(self.scroll_bars(down)) {
                self.draw_scroll(down);
            }
        }
        if touches(self.status_rect()) {
            self.draw_status();
        }
        if let Some(form) = self.form.as_ref().filter(|f| touches(f.extent())) {
            form.draw(&mut self.c);
        }
        if let Some(files) = self.files.as_mut().filter(|f| touches(f.r)) {
            files.draw(&mut self.c);
        }
        match &mut self.popup {
            Some(Popup::Colors(colors)) if touches(colors.r) => colors.draw(&mut self.c),
            Some(Popup::Board(board)) if touches(board.r) => board.draw(&mut self.c),
            Some(Popup::List { list, .. }) if touches(list.r) => list.draw(&mut self.c),
            Some(Popup::Menu { index, levels }) => {
                levels.iter().filter(|l| touches(l.r)).for_each(|l| draw_menu(&mut self.c, l));
                let (index, first) = (*index, levels.first().map_or(R::default(), |l| l.r));
                if let Some(i) = index {
                    // The title and its menu are one shape.
                    let title = self.title_rect(i);
                    self.c.fill(R::new(title.x + 1, title.bottom() - 1, title.w - 2, 1).cut(first), MENU);
                }
            }
            _ => {}
        }
    }

    fn draw_bars(&mut self) {
        let w = self.c.w;
        self.c.fill(R::new(0, 0, w, self.top()), FACE);
        self.c.fill(self.foot(), FACE);
        let open = match &self.popup {
            Some(Popup::Menu { index, .. }) => *index,
            _ => None,
        };
        for (i, m) in MENUS.iter().enumerate() {
            let r = self.title_rect(i);
            if open == Some(i) {
                self.c.fill(r, MENU);
                self.c.edge(r, SHADE, SHADE);
            } else if open.is_none() && self.title == Some(i) {
                self.c.lit(r, HOT);
            }
            self.c.access(r.x + 7, r.y + 1, tr(m.title), INK);
        }
        let mut bars: Vec<i32> = (0..self.top() / BAR_H).map(|b| MENU_H + b * BAR_H).collect();
        bars.extend(self.foot.map(|_| self.foot().y));
        for y in bars {
            for dot in 0..8 {
                self.c.fill(R::new(1, y + 5 + dot * 2, 2, 1), SHADE);
            }
        }
        self.c.fill(R { h: self.foot().h.min(1), ..self.foot() }, RULE);
        for (b, i, tool) in self.tools() {
            let r = self.tool_rect(b, i);
            let face = self.faces.get(b).and_then(|f| f.get(i)).cloned().unwrap_or_default();
            let hot = self.tool == Some((b, i));
            draw_tool(&mut self.c, tool, r, &face, hot);
            if let Tool::Sample { .. } = tool {
                let before = BARS[b][..i].iter().filter(|t| matches!(t, Tool::Sample { .. })).count();
                if let Some(picture) = self.samples.get(before) {
                    Picture::draw(picture, &mut self.c, r.inset(1));
                }
            }
        }
    }

    fn draw_ruler(&mut self) {
        let (r, ruler) = (self.ruler_rect(), self.ruler.clone());
        let old = self.c.clip(self.c.clipped(r));
        self.c.fill(r, FACE);
        let band = |x0: i32, x1: i32| R::new(x0, r.y + 4, x1 - x0, 12);
        self.c.fill(band(ruler.paper.0, ruler.paper.1), 0xa8a6a0);
        self.c.fill(band(ruler.text.0, ruler.text.1), LIGHT);
        let from = ((ruler.paper.0 - ruler.text.0) as f32 / ruler.cm.max(1.0)).ceil() as i32;
        for half in 2 * from..=2 * ((ruler.paper.1 - ruler.text.0) as f32 / ruler.cm.max(1.0)) as i32 {
            let x = ruler.text.0 + (half as f32 * ruler.cm / 2.0).round() as i32;
            if half % 2 != 0 {
                self.c.fill(R::new(x, r.y + 8, 1, 4), DARK);
            } else if half != 0 {
                let text = (half / 2).abs().to_string();
                let w = self.c.width(&text, false);
                self.c.text(x - w / 2, r.y + 1, &text, DARK);
            }
        }
        for (x, stop) in ruler.tabs {
            draw_mark(&mut self.c, x, r.y + 9, stop.align);
        }
        if let Some([first, left, right]) = ruler.marks {
            self.c.arrow(first, r.y + 3, 1, INK);
            for x in [left, right] {
                self.c.arrow(x, r.y + 15, -1, INK);
            }
        }
        // The next kind of stop, over whatever of the paper is scrolled under it.
        let kind = self.kind_rect();
        self.c.fill(R::new(0, r.y, kind.right() + 2, r.h), FACE);
        self.c.fill(kind, LIGHT);
        self.c.edge(kind, RULE, RULE);
        draw_mark(&mut self.c, kind.x + 8, kind.y + 5, self.kind);
        self.c.fill(R::new(0, r.bottom() - 1, r.w, 1), SHADE);
        self.c.clip(old);
    }

    fn draw_scroll(&mut self, down: bool) {
        let (track, thumb) = self.thumb(down);
        let bar = self.scroll_bars(down);
        self.c.fill(bar, FACE);
        if track.empty() {
            return;
        }
        self.c.fill(track, 0xe8e6e0);
        self.c.raised(thumb);
        let ends = if down {
            [(R::new(track.x, track.y - SCROLL, SCROLL, SCROLL), -1), (R::new(track.x, track.bottom(), SCROLL, SCROLL), 1)]
        } else {
            [(R::new(track.x - SCROLL, track.y, SCROLL, SCROLL), -2), (R::new(track.right(), track.y, SCROLL, SCROLL), 2)]
        };
        for (r, dir) in ends {
            self.c.raised(r);
            self.c.arrow(r.x + 7, r.y + 7, dir, INK);
        }
    }

    fn draw_status(&mut self) {
        let r = self.status_rect();
        self.c.fill(r, FACE);
        let gray = |on: bool| if on { INK } else { 0xa0a0a0 };
        let [page, of, at, line] = &self.status.cells;
        let texts = [
            (page.as_str(), INK),
            (of, INK),
            (at, INK),
            (line, INK),
            (tr("TRK"), gray(self.status.lit[0])),
            (tr("OVR"), gray(self.status.lit[1])),
            (&self.status.message, INK),
        ];
        for (i, (text, ink)) in texts.into_iter().enumerate() {
            let b = self.cell_rect(i);
            if !self.c.clipped(b).empty() {
                self.c.edge(b, RULE, RULE);
                self.c.text_in(R::new(b.x + 5, b.y, b.w - 7, b.h), text, ink);
            }
        }
    }
}

fn draw_tool(c: &mut Canvas, tool: &Tool, r: R, face: &Face, hot: bool) {
    match tool {
        Tool::Gap => c.fill(R::new(r.x + 3, r.y + 3, 1, r.h - 6), RULE),
        Tool::Sample { .. } => {
            if hot {
                c.lit(r, HOT);
            }
        }
        Tool::Button { icon, mirror, .. } => {
            match (face.down, hot) {
                (true, true) => c.lit(r, PRESSED),
                (true, false) => c.lit(r, CHECKED),
                (false, true) => c.lit(r, HOT),
                (false, false) => {}
            }
            c.icon(r.x + 4, r.y + 4, icon, *mirror, face.gray);
        }
        Tool::Combo { .. } => {
            let b = R::new(r.x, r.y + 1, r.w - 4, r.h - 2);
            let line = if hot { SELECT } else { RULE };
            c.fill(b, LIGHT);
            c.text_in(R::new(b.x + 5, b.y, b.w - 21, b.h), &face.text, INK);
            let arrow = R::new(b.right() - 14, b.y, 14, b.h);
            c.fill(arrow, if hot { HOT } else { FACE });
            c.edge(arrow, line, line);
            c.arrow(arrow.x + 7, arrow.y + arrow.h / 2, 1, INK);
            c.edge(b, line, line);
        }
    }
}

fn draw_menu(c: &mut Canvas, level: &Level) {
    let r = level.r;
    c.fill(r, MENU);
    c.fill(R::new(r.x, r.y, STRIP, r.h), FACE);
    c.edge(r, SHADE, SHADE);
    for (i, e) in level.entries.iter().enumerate() {
        let row = level.row(i);
        let text = r.x + STRIP + 7;
        if e.label.is_empty() {
            c.fill(R::new(text, row.y + 2, r.right() - 1 - text, 1), RULE);
            continue;
        }
        if level.sel == Some(i) {
            if e.gray { c.edge(row, SELECT, SELECT) } else { c.lit(row, HOT) }
        }
        let ink = if e.gray { SHADE } else { INK };
        let icon = menu::icon(&e.act);
        if e.ticked {
            c.lit(R::new(row.x + 1, row.y + 1, 18, 18), CHECKED);
        }
        match icon {
            Some((icon, mirror)) => c.icon(row.x + 2, row.y + 2, icon, mirror, e.gray),
            None if e.ticked => c.tick(row.x + 6, row.y + 6, ink),
            None => {}
        }
        c.access(text, row.y + 1, &e.label, ink);
        if e.items.is_empty() {
            let w = c.width(e.keys, false);
            c.text(row.right() - w - 12, row.y + 1, e.keys, ink);
        } else {
            c.arrow(row.right() - 9, row.y + row.h / 2, 2, ink);
        }
    }
}
