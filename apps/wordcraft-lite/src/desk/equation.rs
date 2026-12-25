//! Equations typed on the page, and the galleries of structures, symbols and formulas on the
//! Equation toolbar. Every sample is drawn by the engine's own equation layout.
use std::rc::Rc;

use serde_json::json;
use vello_cpu::kurbo::Affine;
use wordcraft_doc::math::{Arg, MNode, MRun, Math, parse_linear};
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::CharProps;
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::math_gallery::{BUILT_INS, STRUCTURES, SYMBOL_SETS};
use wordcraft_engine::{Selection, Session};
use wordcraft_layout::display::DisplayOptions;
use wordcraft_layout::{LayoutCache, LayoutOptions};
use wordcraft_render::RenderOptions;

use super::App;
use super::canvas::{Canvas, FACE, LIGHT, R, SELECT};
use super::chrome::{Entry, Popup};
use super::form;
use super::menu::{self, BARS, EQUATION, Tool};
use crate::Result;
use crate::lang::tr;

/// Sizes of the samples, in points: on the toolbar, of whole formulas and in the other galleries.
const SMALL: f32 = 9.0;
const MEDIUM: f32 = 10.0;
const LARGE: f32 = 11.0;
const SCALE: f32 = 96.0 / 72.0;
/// Glyphs can lean out of their box by this many pixels.
const LEAN: i32 = 2;
/// Widest a gallery gets.
const BOARD_W: i32 = 440;
const EDGE: i32 = 3;
/// Smallest side of a cell, and the room around its picture.
const CELL: i32 = 24;
const ROOM: i32 = 6;

/// Black on white.
pub(super) struct Picture {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

impl Picture {
    /// Draw it in the middle of `r` as if printed on what is there.
    pub fn draw(&self, c: &mut Canvas, r: R) {
        let old = c.clip(c.clipped(r));
        c.stamp(R::new(r.x + (r.w - self.w) / 2, r.y + (r.h - self.h) / 2, self.w, self.h), &self.px);
        c.clip(old);
    }
}

/// `display` gives each a line of its own, where limits go over and under.
fn pictures(items: Vec<Arg>, size: f32, display: bool) -> Vec<Picture> {
    let mut doc = Document::new();
    let page = &mut doc.last_section;
    (page.page_w, page.page_h) = (if display { 300.0 } else { 600.0 }, 3000.0);
    let wide = page.page_w;
    (page.margin_left, page.margin_right, page.margin_top, page.margin_bottom) = (12.0, 12.0, 12.0, 12.0);
    let props = CharProps { size: Some(size), ..CharProps::default() };
    let mut end = doc.end_of(StoryRef::Body);
    let mut places = Vec::new();
    for nodes in items {
        let equation = InlineObject::Equation { linear: String::new(), display, math: Math { nodes, ..Math::default() } };
        let Ok(next) = doc.insert_object(&end, equation, &props) else { break };
        // Room between them, so that none shows in its neighbour's picture.
        let next = if display { doc.split_paragraph(&next) } else { doc.insert_text(&next, "    ", &props) };
        let Ok(next) = next else { break };
        places.push(std::mem::replace(&mut end, next));
    }
    let layout = wordcraft_layout::layout(&doc, &mut LayoutCache::default(), &LayoutOptions::default());
    let boxes: Vec<_> = places.iter().filter_map(|p| layout.equation_box(p, 0)).filter(|b| b.page == 0).collect();
    let bottom = boxes.iter().map(|b| b.bottom).fold(0.0, f32::max) + 12.0;
    let options = RenderOptions {
        display: DisplayOptions { placeholders: true, ..DisplayOptions::default() },
        hinting: true,
        baseline_snap: true,
        ..RenderOptions::default()
    };
    let (w, h) = ((wide * SCALE) as u32, (bottom * SCALE) as u32);
    let Some(page) = layout.pages.first() else { return Vec::new() };
    let image = wordcraft_render::render_region(&doc, page, w, h, Affine::scale(f64::from(SCALE)), &options);
    let pixels = image.pixels.as_chunks::<4>().0;
    let sheet = R::new(0, 0, image.width as i32, image.height as i32);
    let crop = |b: &wordcraft_layout::hit::EquationBox| {
        let (x, y) = ((b.x * SCALE) as i32, ((b.base - b.math.ascent) * SCALE) as i32);
        let (w, h) = ((b.math.width * SCALE).ceil() as i32, ((b.math.ascent + b.math.descent) * SCALE).ceil() as i32);
        let r = R::new(x - LEAN, y - 1, w + 2 * LEAN, h + 2).cut(sheet);
        let rows = (r.y..r.bottom()).flat_map(|y| &pixels[(y * sheet.w + r.x) as usize..][..r.w as usize]);
        Picture { w: r.w, h: r.h, px: rows.map(|p| u32::from_be_bytes([0, p[0], p[1], p[2]])).collect() }
    };
    boxes.iter().map(crop).collect()
}

fn literal(text: &str) -> Arg {
    vec![MNode::Run(MRun { text: text.to_owned(), lit: true, ..MRun::default() })]
}

/// The faces of the Equation toolbar, in its order.
pub(super) fn faces() -> Vec<Picture> {
    let text = |t: &Tool| match t {
        // A sign alone, such as a sum, must not wait for what it is over.
        Tool::Sample { text, .. } if text.chars().count() == 1 => Some(literal(text)),
        Tool::Sample { text, .. } => Some(parse_linear(text)),
        _ => None,
    };
    pictures(BARS[EQUATION].iter().filter_map(text).collect(), SMALL, false)
}

/// One gallery: what each of its cells inserts, and how that looks.
pub(super) struct Gallery {
    picks: Vec<Pick>,
    pictures: Vec<Picture>,
    /// Width of a cell.
    cell: i32,
}

struct Pick {
    /// The section it is in, shown in the status bar.
    tip: &'static str,
    act: String,
}

fn build(name: &str) -> Option<Gallery> {
    let mut picks = Vec::new();
    let mut items = Vec::new();
    if let Some(g) = STRUCTURES.iter().find(|g| g.id == name) {
        for (tip, templates) in g.sections {
            for t in *templates {
                picks.push(Pick { tip, act: format!("equation.insertStructure {}", json!({"id": t.id})) });
                items.push(t.nodes());
            }
        }
    } else if let Some((tip, symbols)) = SYMBOL_SETS.iter().find(|s| s.0 == name) {
        for c in symbols.chars() {
            picks.push(Pick { tip, act: format!("equation.insertSymbol {}", json!({"char": c.to_string()})) });
            items.push(literal(&c.to_string()));
        }
    } else if name == "formulas" {
        for (id, _, linear) in BUILT_INS {
            picks.push(Pick { tip: "Ready-made formulas", act: format!("equation.insertStructure {}", json!({"builtin": id})) });
            items.push(parse_linear(linear));
        }
    } else {
        return None;
    }
    let structures = STRUCTURES.iter().any(|g| g.id == name);
    let pictures = pictures(items, if name == "formulas" { MEDIUM } else { LARGE }, structures);
    let mut widths: Vec<i32> = pictures.iter().map(|p| p.w + ROOM).collect();
    widths.sort_unstable();
    // A few long structures take several cells rather than widen them all.
    let typical = if structures { widths.get(widths.len() * 3 / 4) } else { widths.last() };
    let cell = typical.copied().unwrap_or(0).max(CELL);
    Some(Gallery { picks, pictures, cell })
}

impl Gallery {
    /// Places for its cells in rows of `cols`, from the top left. A row is as high as it has to be.
    fn flow(&self, cols: i32) -> Vec<R> {
        let (mut col, mut y) = (0, 0);
        let mut cells: Vec<R> = Vec::new();
        let mut row = 0;
        for p in &self.pictures {
            let span = (p.w + ROOM).div_euclid(self.cell) + i32::from((p.w + ROOM) % self.cell != 0);
            let span = span.clamp(1, cols);
            if col + span > cols {
                y += cells[row..].iter().map(|c| c.h).max().unwrap_or(0);
                (col, row) = (0, cells.len());
            }
            let h = cells[row..].iter().map(|c| c.h).max().unwrap_or(CELL).max(p.h + ROOM);
            cells.push(R::new(col * self.cell, y, span * self.cell, h));
            cells[row..].iter_mut().for_each(|c| c.h = h);
            col += span;
        }
        cells
    }
}

/// An open gallery.
pub(super) struct Board {
    gallery: Rc<Gallery>,
    cells: Vec<R>,
    sel: usize,
    pub r: R,
}

impl Board {
    fn new(gallery: Rc<Gallery>, button: R, window: R) -> Self {
        let cw = gallery.cell;
        let most = ((window.w - 2 * EDGE) / cw).max(1);
        // As narrow as looks good, but not taller than the space over the button.
        let mut cols = (BOARD_W / cw).clamp(1, most);
        let mut cells = gallery.flow(cols);
        let height = |cells: &[R]| cells.last().map_or(0, |c| c.bottom()) + 2 * EDGE;
        while cols < most && height(&cells) > button.y - window.y {
            cols += 1;
            cells = gallery.flow(cols);
        }
        let (w, h) = (cells.iter().map(|c| c.right()).max().unwrap_or(0) + 2 * EDGE, height(&cells));
        let r = R::new(button.x.min(window.right() - w).max(0), (button.y - h).max(0), w, h);
        for c in &mut cells {
            (c.x, c.y) = (c.x + r.x + EDGE, c.y + r.y + EDGE);
        }
        Self { gallery, cells, sel: 0, r }
    }

    fn cell(&self, i: usize) -> R {
        self.cells.get(i).copied().unwrap_or_default()
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.cells.iter().position(|c| c.has(x, y))
    }

    fn step(&mut self, key: u32) {
        let last = self.cells.len().saturating_sub(1);
        let now = self.cell(self.sel);
        // A shorter row ends before this column: go to its last cell.
        let last_of = |row: fn(&R) -> i32, y: i32| self.cells.iter().rposition(|c| row(c) == y);
        self.sel = match key {
            form::LEFT => self.sel.saturating_sub(1),
            form::RIGHT => (self.sel + 1).min(last),
            form::UP => self.at(now.x, now.y - 1).or_else(|| last_of(|c| c.bottom(), now.y)).unwrap_or(self.sel),
            form::DOWN => self.at(now.x, now.bottom()).or_else(|| last_of(|c| c.y, now.bottom())).unwrap_or(self.sel),
            form::HOME => 0,
            form::END => last,
            _ => self.sel,
        };
    }

    pub fn tip(&self) -> &'static str {
        self.gallery.picks.get(self.sel).map_or("", |p| p.tip)
    }

    pub fn draw(&self, c: &mut Canvas) {
        c.raised(self.r);
        for (i, picture) in self.gallery.pictures.iter().enumerate() {
            let r = self.cell(i);
            if c.clipped(r).empty() {
                continue;
            }
            c.fill(r, LIGHT);
            picture.draw(c, r.inset(1));
            if i == self.sel {
                c.edge(r, SELECT, SELECT);
                c.edge(r.inset(1), SELECT, SELECT);
            } else {
                c.edge(r, LIGHT, FACE);
            }
        }
    }
}

/// The engine command a key means inside an equation.
fn command(name: &str, shift: bool) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "Left" => ("equation.move", "left"),
        "Right" => ("equation.move", "right"),
        "Up" => ("equation.move", "up"),
        "Down" => ("equation.move", "down"),
        "Home" => ("equation.move", "home"),
        "End" => ("equation.move", "end"),
        "Tab" => ("equation.move", if shift { "prev" } else { "next" }),
        "Backspace" => ("equation.backspace", ""),
        "Delete" => ("equation.delete", ""),
        "Enter" => ("equation.enter", ""),
        "Escape" => ("equation.exit", ""),
        _ => return None,
    })
}

/// Text for the equation from the clipboard, which may hold several lines.
pub(super) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What can be done to the structure around the caret: label and action.
fn structure_actions(s: &mut Session) -> Vec<(String, String)> {
    let found = s.run("equation.structureActions", &json!({})).unwrap_or_default();
    let all = found["actions"].as_array().cloned().unwrap_or_default();
    let inner = all.first().map(|a| a["level"].clone());
    let entry = |a: serde_json::Value| {
        let act = format!("equation.structure {}", json!({"action": a["action"], "level": a["level"]}));
        (a["label"].as_str().unwrap_or_default().to_owned(), act)
    };
    all.into_iter().filter(|a| Some(&a["level"]) == inner.as_ref()).map(entry).collect()
}

impl App {
    /// The keys that work inside an equation. False when the key is for the document.
    pub(super) fn equation_key(&mut self, name: &str, shift: bool) -> Result<bool> {
        let Some((id, dir)) = command(name, shift).filter(|_| self.s.math.is_some()) else { return Ok(false) };
        self.command(id, &json!({"dir": dir}))?;
        Ok(true)
    }

    /// Put the caret into the equation under the pointer, if there is one.
    pub(super) fn press_equation(&mut self, x: i32, y: i32) -> Result<bool> {
        let (page, px, py) = self.view.locate(x, y);
        let Some((at, inner)) = self.view.layout.equation_hit(page, px, py, self.story_under(page, px, py)) else { return Ok(false) };
        self.s.math = None;
        self.s.sel = Selection::caret(at);
        self.s.page_hint = page;
        self.command("equation.edit", &json!({"pos": inner}))?;
        Ok(true)
    }

    /// The caret inside the equation, in window pixels.
    pub(super) fn equation_caret(&self) -> Option<R> {
        let m = self.s.math.as_ref()?;
        let b = self.view.layout.equation_box(&m.at, self.s.page_hint)?;
        let slot = b.math.slot(&m.pos.path, m.pos.off)?;
        let r = self.view.place(b.page, wordcraft_geom::Rect::new(b.x + slot.x, b.base - slot.y - slot.a, 0.0, slot.a + slot.d));
        Some(R::new(r.x, r.y, 2, r.h))
    }

    /// The corners of the frame around the equation being edited.
    pub(super) fn equation_frame(&self) -> Option<Vec<(i32, i32)>> {
        let b = self.view.layout.equation_box(&self.s.math.as_ref()?.at, self.s.page_hint)?;
        let r = self.view.place(b.page, wordcraft_geom::Rect::new(b.x, b.top, b.math.width, b.bottom - b.top));
        // Sideways there is room; above and below, the next line is near.
        let r = R::new(r.x - 3, r.y - 1, r.w + 6, r.h + 2);
        Some(vec![(r.x, r.y), (r.right(), r.y), (r.right(), r.bottom()), (r.x, r.bottom())])
    }

    /// Open a gallery over its button on the Equation toolbar.
    pub(super) fn drop_gallery(&mut self, act: &str, name: &str) {
        let Some((at, button)) = self.find_tool(act) else { return };
        let gallery = match self.galleries.get(name) {
            Some(g) => g.clone(),
            None => {
                let Some(g) = build(name).map(Rc::new) else { return };
                self.galleries.insert(name.to_owned(), g.clone());
                g
            }
        };
        let board = Board::new(gallery, button, self.c.bounds());
        self.mark(board.r);
        self.tool = Some(at);
        self.popup = Some(Popup::Board(board));
        self.sync_status();
    }

    /// Each of these is false when no gallery is open.
    pub(super) fn board_key(&mut self, key: u32) -> Result<bool> {
        let Some(Popup::Board(board)) = &mut self.popup else { return Ok(false) };
        if matches!(key, form::ENTER | form::PAD_ENTER | 0x20) {
            let sel = board.sel;
            return self.take(sel);
        }
        if key == form::ESCAPE {
            return Ok(false);
        }
        board.step(key);
        let r = board.r;
        self.mark(r);
        self.sync_status();
        Ok(true)
    }

    pub(super) fn board_press(&mut self, x: i32, y: i32) -> Result<bool> {
        let Some(Popup::Board(board)) = &self.popup else { return Ok(false) };
        match board.at(x, y) {
            Some(i) => self.take(i),
            None => {
                if !board.r.has(x, y) {
                    self.close_popup();
                }
                Ok(true)
            }
        }
    }

    pub(super) fn board_motion(&mut self, x: i32, y: i32) -> bool {
        let Some(Popup::Board(board)) = &mut self.popup else { return false };
        if let Some(i) = board.at(x, y).filter(|i| *i != board.sel) {
            let (old, new) = (board.cell(board.sel), board.cell(i));
            board.sel = i;
            self.mark(old);
            self.mark(new);
            self.sync_status();
        }
        true
    }

    fn take(&mut self, i: usize) -> Result<bool> {
        let Some(Popup::Board(board)) = &self.popup else { return Ok(false) };
        let act = board.gallery.picks.get(i).map(|p| p.act.clone()).unwrap_or_default();
        self.on_bar = false;
        self.act(&act)?;
        Ok(true)
    }

    /// The menu of the equation being edited.
    pub(super) fn equation_menu(&mut self) -> Vec<Entry> {
        let mut entries: Vec<Entry> = structure_actions(&mut self.s).into_iter().map(|(label, act)| Entry::new(tr(&label), act)).collect();
        if !entries.is_empty() {
            entries.push(Entry::new("", String::new()));
        }
        entries.extend(self.entries(menu::EQUATION_CONTEXT));
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_doc::math_edit::MathPos;

    fn session() -> Session {
        let mut s = Session::new(Document::new());
        s.run("insert.equation", &json!({})).unwrap();
        s
    }

    fn linear(s: &Session) -> String {
        wordcraft_engine::cmd::equation::at_caret(s).unwrap().1.to_owned()
    }

    fn names() -> impl Iterator<Item = &'static str> {
        BARS[EQUATION].iter().filter_map(|t| t.act()?.strip_prefix("ui:math:"))
    }

    #[test]
    fn every_gallery_of_the_engine_is_on_the_toolbar_and_shows_all_it_inserts() {
        let on_bar: Vec<_> = names().collect();
        for name in STRUCTURES.iter().map(|g| g.id).chain(SYMBOL_SETS.iter().map(|s| s.0)) {
            assert!(on_bar.contains(&name), "{name} has no button");
        }
        let words = crate::lang::tests::indonesian();
        for name in on_bar {
            let g = build(name).unwrap_or_else(|| panic!("no gallery {name}"));
            assert_eq!(g.pictures.len(), g.picks.len(), "{name}");
            for (pick, picture) in g.picks.iter().zip(&g.pictures) {
                assert!(picture.px.iter().any(|p| *p != LIGHT), "{} looks empty", pick.act);
                assert!(words.contains_key(pick.tip), "not translated: {}", pick.tip);
                let mut s = session();
                let (id, params) = menu::parse(&pick.act);
                s.run(id, &params).unwrap();
                assert!(!linear(&s).is_empty(), "{} inserts nothing", pick.act);
            }
        }
        assert_eq!(faces().len(), BARS[EQUATION].iter().filter(|t| matches!(t, Tool::Sample { .. })).count());
    }

    #[test]
    fn galleries_open_inside_a_small_window_and_the_keys_reach_every_cell() {
        let window = R::new(0, 0, 640, 480);
        for name in names() {
            let gallery = Rc::new(build(name).unwrap());
            let n = gallery.picks.len();
            let button = R::new(560, 433, 24, 24);
            let mut board = Board::new(gallery, button, window);
            assert_eq!(board.r.cut(window), board.r, "{name}");
            assert!(board.r.cut(button).empty(), "{name} covers its button");
            for i in 0..n {
                let r = board.cell(i);
                assert!(board.gallery.pictures[i].w <= r.w && r.cut(board.r) == r, "{name}: {i} is cut off");
                assert_eq!((board.sel, board.at(r.x + 5, r.y + 5)), (i, Some(i)), "{name}");
                board.step(form::RIGHT);
            }
            (0..n).for_each(|_| board.step(form::UP));
            assert_eq!(board.cell(board.sel).y, board.r.y + EDGE, "{name}");
        }
    }

    #[test]
    fn what_can_be_done_to_a_structure_is_translated() {
        let words = crate::lang::tests::indonesian();
        let mut checked = 0;
        for t in wordcraft_engine::math_gallery::templates() {
            let nodes = t.nodes();
            let mut s = session();
            s.run("equation.insertStructure", &json!({"id": t.id})).unwrap();
            let mut at = wordcraft_doc::math_edit::next_placeholder(&nodes, &MathPos::default(), false);
            for _ in 0..8 {
                let Some(pos) = at.filter(|p| !p.path.is_empty()) else { break };
                s.run("equation.edit", &json!({"pos": pos})).unwrap();
                for (label, act) in structure_actions(&mut s) {
                    assert!(words.contains_key(label.as_str()), "not translated: {label} ({act})");
                    checked += 1;
                }
                at = wordcraft_doc::math_edit::next_placeholder(&nodes, &pos, false);
            }
        }
        assert!(checked > 100);
    }

    #[test]
    fn typing_builds_a_fraction_and_the_keys_leave_it() {
        let mut s = session();
        for c in "x=1/2 ".chars() {
            s.run("equation.type", &json!({"text": c.to_string()})).unwrap();
        }
        assert_eq!(linear(&s), "x=1/2");
        let press = |s: &mut Session, name: &str| {
            let (id, dir) = command(name, false).unwrap();
            s.run(id, &json!({"dir": dir})).unwrap();
        };
        // Into the denominator, take its 2 away and write 34 there.
        for name in ["Left", "Backspace"] {
            press(&mut s, name);
        }
        s.run("equation.type", &json!({"text": "34"})).unwrap();
        assert_eq!(linear(&s), "x=1/34");
        press(&mut s, "Escape");
        s.run("text.insert", &json!({"text": "."})).unwrap();
        assert!(s.math.is_none() && s.doc.para_at(&s.sel.focus).unwrap().text.ends_with('.'));
    }
}
