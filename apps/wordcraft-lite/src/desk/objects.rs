//! Pictures, shapes and text boxes under the pointer: select, move, resize and draw them.
//!
//! While a button is down only an outline follows the pointer. The document changes once, on
//! release, as one undo step.
use serde_json::{Value, json};
use wordcraft_doc::para::{InlineObject, OBJ, Wrap};
use wordcraft_doc::{PartKind, Pos, StoryRef};
use wordcraft_engine::cmd::connectors::page_ends;
use wordcraft_engine::cmd::objects::{min_size, object_selection, selected_or_text_box};
use wordcraft_engine::{Selection, Session};
use wordcraft_geom::Rect;
use wordcraft_layout::hit::ObjectHit;

use super::canvas::{Canvas, INK, LIGHT, R};
use super::colors::hex;
use super::dialogs::{Reply, run};
use super::page::View;
use super::{App, Drag};
use crate::Result;

/// The drawing tools and the AutoShapes list: name and engine kind. An arrow is a line with a head.
pub(super) const KINDS: [(&str, &str); 17] = [
    ("Line", "line"),
    ("Arrow", "lineArrow"),
    ("Rectangle", "rectangle"),
    ("Rounded Rectangle", "roundedRectangle"),
    ("Oval", "ellipse"),
    ("Text Box", "textBox"),
    ("Triangle", "triangle"),
    ("Right Triangle", "rightTriangle"),
    ("Diamond", "diamond"),
    ("Right Arrow", "arrow"),
    ("Left Arrow", "arrowLeft"),
    ("Up Arrow", "arrowUp"),
    ("Down Arrow", "arrowDown"),
    ("Star", "star"),
    ("Heart", "heart"),
    ("Elbow Connector", "elbowConnector"),
    ("Curved Connector", "curvedConnector"),
];

/// Reach of a handle and of a text box's border, in pixels.
const NEAR: i32 = 5;
/// The pointer has to go this far before a press becomes a drag.
const SLACK: i32 = 3;
/// Side of a shape placed without dragging, in points.
const SIDE: f32 = 72.0;
/// Steps of the arrow keys, in points.
const NUDGE: f32 = 6.0;
const NUDGE_FINE: f32 = 1.0;
/// Handles of a frame clockwise from the top left: the side of the centre each is on.
const HANDLES: [(i8, i8); 8] = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];

/// Shapes of the X11 cursor font.
pub(super) const ARROW: u16 = 0;
const CROSS: u16 = 34;
const MOVE: u16 = 52;
/// One for each of [`HANDLES`].
const SIZING: [u16; 8] = [134, 116, 136, 108, 14, 116, 12, 108];

type Point = (f32, f32);

/// How the next shape is painted.
#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub fill: Option<u32>,
    pub line: Option<u32>,
    pub width: f64,
}

impl Default for Ink {
    fn default() -> Self {
        Self { fill: Some(0xffffff), line: Some(0), width: 0.75 }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Body,
    Handle(usize),
    /// The start or end of a line.
    End(usize),
}

/// An object, or a new shape, that follows the pointer.
pub(super) struct Grip {
    /// None while a new shape is drawn.
    hit: Option<ObjectHit>,
    part: Part,
    press: (i32, i32),
    /// The press in page points.
    from: Point,
    page: usize,
    rect: Rect,
    ends: Option<[Point; 2]>,
    /// Where an object in line with the text would land.
    drop: Option<Pos>,
    moved: bool,
}

/// What is drawn over the page for the selected object, in window pixels.
#[derive(Default, PartialEq)]
pub(super) struct Frame {
    outline: Vec<(i32, i32)>,
    handles: Vec<(i32, i32)>,
    bar: R,
    /// The outlines of the other objects selected with it.
    others: Vec<Vec<(i32, i32)>>,
}

impl Frame {
    pub fn extent(&self) -> R {
        let points = self.outline.iter().chain(&self.handles).chain(self.others.iter().flatten());
        points.map(|(x, y)| R::new(x - NEAR, y - NEAR, 2 * NEAR + 1, 2 * NEAR + 1)).fold(self.bar, R::join)
    }

    pub fn draw(&self, c: &mut Canvas) {
        let next = self.outline.iter().cycle().skip(1);
        let sides = if self.outline.len() > 2 { self.outline.len() } else { self.outline.len().saturating_sub(1) };
        for (a, b) in self.outline.iter().zip(next).take(sides) {
            c.invert_line(*a, *b);
        }
        for other in &self.others {
            for (x, y) in other {
                c.fill(R::new(x - 3, y - 3, 7, 7), INK);
                c.fill(R::new(x - 2, y - 2, 5, 5), LIGHT);
            }
        }
        for (x, y) in &self.handles {
            c.fill(R::new(x - 3, y - 3, 7, 7), INK);
            c.fill(R::new(x - 2, y - 2, 5, 5), LIGHT);
        }
        c.invert(self.bar);
    }

    fn handle_at(&self, x: i32, y: i32) -> Option<usize> {
        // The last corner first: on something tiny it is the most useful one.
        self.handles.iter().rposition(|(a, b)| (x - a).abs() <= NEAR && (y - b).abs() <= NEAR)
    }
}

fn turn((x, y): Point, deg: f32) -> Point {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}

fn corners(r: Rect, deg: f32) -> [Point; 4] {
    [HANDLES[0], HANDLES[2], HANDLES[4], HANDLES[6]].map(|h| on_frame(r, deg, h))
}

fn on_frame(r: Rect, deg: f32, (hx, hy): (i8, i8)) -> Point {
    let (dx, dy) = turn((f32::from(hx) * r.w / 2.0, f32::from(hy) * r.h / 2.0), deg);
    (r.x + r.w / 2.0 + dx, r.y + r.h / 2.0 + dy)
}

/// `r`, turned by `deg`, after its `handle` was dragged by `by`. The opposite side stays in place.
fn stretch(r: Rect, deg: f32, (hx, hy): (i8, i8), by: Point, keep: bool, min: f32) -> Rect {
    let (dx, dy) = turn(by, -deg);
    let (hx, hy) = (f32::from(hx), f32::from(hy));
    let side = |old: f32, grown: f32, held: bool| if held { old } else { grown.max(min) };
    let (mut w, mut h) = (side(r.w, r.w + hx * dx, hx == 0.0), side(r.h, r.h + hy * dy, hy == 0.0));
    if keep && hx != 0.0 && hy != 0.0 && r.w > 0.0 && r.h > 0.0 {
        let k = (w / r.w).max(h / r.h).max(min / r.w.min(r.h));
        (w, h) = (r.w * k, r.h * k);
    }
    let (cx, cy) = turn((hx * (w - r.w) / 2.0, hy * (h - r.h) / 2.0), deg);
    Rect::new(r.x + r.w / 2.0 + cx - w / 2.0, r.y + r.h / 2.0 + cy - h / 2.0, w, h)
}

fn between(a: Point, b: Point) -> Rect {
    Rect::new(a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs())
}

fn is_line(kind: &str) -> bool {
    kind.starts_with("line") || kind.ends_with("Connector")
}

/// The body, or the header or footer being edited.
fn page_story(s: &Session) -> StoryRef {
    let part = |id: u32| s.doc.parts.get(&id).map(|p| p.kind);
    match s.sel.focus.story {
        StoryRef::Part(id) if matches!(part(id), Some(PartKind::Header | PartKind::Footer)) => StoryRef::Part(id),
        _ => StoryRef::Body,
    }
}

fn object<'a>(s: &'a Session, pos: &Pos) -> Option<&'a InlineObject> {
    s.doc.para_at(pos)?.object_at(pos.off)
}

/// The ends of a line that can be moved on their own.
fn line_ends(s: &Session, hit: &ObjectHit) -> Option<[Point; 2]> {
    match object(s, &hit.pos())? {
        InlineObject::Shape { kind, float, .. } if kind.is_open() && hit.story == StoryRef::Body && hit.floating() => {
            Some(page_ends(hit.rect, float.flip_h, float.flip_v, hit.spin.deg).into())
        }
        _ => None,
    }
}

/// Charts and diagrams take a new size, but stay where they are. The engine draws others as a
/// fixed picture.
fn graphic(s: &Session, hit: &ObjectHit) -> Option<bool> {
    match object(s, &hit.pos())? {
        InlineObject::Graphic { graphic, .. } => Some(graphic.chart.is_some() || graphic.smart_art.is_some()),
        _ => None,
    }
}

/// The selected object, or the text box around the caret.
fn active(s: &Session, view: &View) -> Option<ObjectHit> {
    if let Some((pos, _)) = object_selection(s) {
        return view.layout.object(&pos, s.page_hint);
    }
    match s.sel.focus.story {
        StoryRef::Part(id) => view.layout.text_box(id, s.page_hint),
        StoryRef::Body => None,
    }
}

/// Paint the selected shape.
pub(super) fn paint_shape(s: &mut Session, ink: &Ink, line_only: bool) -> Reply<()> {
    if !line_only {
        run(s, "shape.fill", &json!({"color": ink.fill.map(hex)}))?;
    }
    run(s, "shape.outline", &json!({"color": ink.line.map(hex), "width": ink.width})).map(drop)
}

/// Draw a new shape between two points of a page, in front of the text, as one undo step.
fn draw_shape(s: &mut Session, kind: &str, page: usize, a: Point, b: Point, ink: &Ink) -> Reply<()> {
    let (mark, sel) = (s.undo_mark(), s.sel.clone());
    let done = draw_steps(s, kind, page, a, b, ink);
    if done.is_ok() {
        s.merge_undo_since(mark);
    } else {
        s.revert_since(mark);
        s.sel = sel;
    }
    done
}

fn draw_steps(s: &mut Session, kind: &str, page: usize, a: Point, b: Point, ink: &Ink) -> Reply<()> {
    // The last paragraph is never in a table. The engine moves the anchor to the text beside the shape.
    s.sel = Selection::caret(s.doc.end_of(page_story(s)));
    let r = between(a, b);
    let front = json!({"wrap": "inFrontOfText"});
    if kind == "textBox" {
        run(s, "insert.textBox", &json!({"width": r.w, "height": r.h}))?;
        let story = s.sel.focus.story;
        run(s, "arrange.wrap", &front)?;
        run(s, "arrange.bounds", &json!({"page": page, "x": r.x, "y": r.y}))?;
        s.sel = Selection::caret(s.doc.end_of(story));
        return Ok(());
    }
    let (name, head) = if kind == "lineArrow" { ("line", "end") } else { (kind, "none") };
    run(s, "insert.shape", &json!({"kind": name, "arrow": head, "width": r.w, "height": r.h}))?;
    paint_shape(s, ink, is_line(kind))?;
    run(s, "arrange.wrap", &front)?;
    run(s, "arrange.bounds", &json!({"page": page, "x": r.x, "y": r.y}))?;
    if is_line(kind) && page_story(s) != StoryRef::Body {
        // The engine moves ends in the body only: mirror the line to give it its direction.
        run(s, "arrange.rotation", &json!({"degrees": 0, "flipH": a.0 > b.0, "flipV": a.1 > b.1}))?;
    } else if is_line(kind) {
        let end = |p: Point| json!({"x": p.0, "y": p.1, "page": page});
        s.page_hint = page;
        run(s, "shape.connect", &json!({"start": end(a), "end": end(b)}))?;
    }
    Ok(())
}

impl App {
    /// Shift+click: select one more object, or let it go again. False when none is selected yet
    /// or the pointer is not on an object.
    pub(super) fn add_object(&mut self, x: i32, y: i32) -> Result<bool> {
        if object_selection(&self.s).is_none() {
            return Ok(false);
        }
        let Some(hit) = self.object_under(x, y) else { return Ok(false) };
        self.s.run("select.addObject", &json!({"pos": hit.pos()}))?;
        self.touched = true;
        Ok(true)
    }

    fn select_object(&mut self, hit: &ObjectHit) {
        let pos = hit.pos();
        self.s.math = None;
        self.s.also_selected.clear();
        self.s.page_hint = hit.page;
        self.s.sel = Selection { anchor: pos.clone(), focus: Pos { off: pos.off + OBJ.len_utf8(), ..pos } };
        self.touched = true;
    }

    fn object_under(&self, x: i32, y: i32) -> Option<ObjectHit> {
        let (page, px, py) = self.view.locate(x, y);
        self.view.layout.object_at_in(page, px, py, NEAR as f32 / self.view.scale(), page_story(&self.s))
    }

    /// Select the object under the pointer, if there is one.
    pub(super) fn pick_object(&mut self, x: i32, y: i32) -> bool {
        let hit = self.object_under(x, y);
        if let Some(hit) = &hit {
            // A right click on one of several selected objects keeps them all, for their menu.
            let pos = hit.pos();
            let among = self.s.also_selected.contains(&pos) || object_selection(&self.s).is_some_and(|(p, _)| p == pos);
            if self.s.also_selected.is_empty() || !among {
                self.select_object(hit);
            }
        }
        hit.is_some()
    }

    /// A press on the page. False when it is about the text.
    pub(super) fn press_object(&mut self, x: i32, y: i32, count: u8) -> Result<bool> {
        let (page, px, py) = self.view.locate(x, y);
        let grip = |hit, part, rect, ends| Grip { hit, part, press: (x, y), from: (px, py), page, rect, ends, drop: None, moved: false };
        if self.brush.is_some() {
            self.grip = Some(grip(None, Part::Body, Rect::new(px, py, 0.0, 0.0), None));
            self.drag = Some(Drag::Object);
            return Ok(true);
        }
        let shown = active(&self.s, &self.view);
        let held = self.frame.handle_at(x, y).zip(shown).map(|(i, hit)| {
            let ends = line_ends(&self.s, &hit);
            (hit, if ends.is_some() { Part::End(i) } else { Part::Handle(i) }, ends)
        });
        let (hit, part, ends) = match held {
            Some(held) => held,
            None => {
                let Some(hit) = self.object_under(x, y) else { return Ok(false) };
                self.select_object(&hit);
                if count == 2 {
                    self.window_action("object")?;
                    return Ok(true);
                }
                // An object in a table cell, and a chart, stays where it is.
                if hit.path.depth() > 0 || graphic(&self.s, &hit).is_some() {
                    return Ok(true);
                }
                let ends = line_ends(&self.s, &hit);
                (hit, Part::Body, ends)
            }
        };
        let rect = hit.rect;
        self.grip = Some(Grip { page: hit.page, ..grip(Some(hit), part, rect, ends) });
        self.drag = Some(Drag::Object);
        Ok(true)
    }

    pub(super) fn drag_object(&mut self, x: i32, y: i32, shift: bool) {
        let Some(mut g) = self.grip.take() else { return };
        g.moved |= (x - g.press.0).abs() > SLACK || (y - g.press.1).abs() > SLACK;
        if g.moved {
            let (page, px, py) = self.view.locate(x, y);
            // A new size or a line stays on the page where it began.
            let on = self.view.on_page(g.page, x, y);
            match (&g.hit, g.part) {
                (None, _) => {
                    let mut to = on;
                    if shift && !self.brush.is_some_and(is_line) {
                        let side = (to.0 - g.from.0).abs().max((to.1 - g.from.1).abs());
                        to = (g.from.0 + side.copysign(to.0 - g.from.0), g.from.1 + side.copysign(to.1 - g.from.1));
                    }
                    g.rect = between(g.from, to);
                    g.ends = Some([g.from, to]);
                }
                (Some(hit), Part::Body) if hit.floating() => {
                    let (dx, dy) = (px - g.from.0, py - g.from.1);
                    g.page = page;
                    g.rect = Rect::new(hit.rect.x + dx, hit.rect.y + dy, hit.rect.w, hit.rect.h);
                    g.ends = line_ends(&self.s, hit).map(|e| e.map(|p| (p.0 + dx, p.1 + dy)));
                }
                (Some(hit), Part::Body) => g.drop = self.view.layout.hit(page, px, py, hit.story),
                (Some(hit), Part::Handle(i)) => {
                    let obj = object(&self.s, &hit.pos());
                    let keep = shift || matches!(obj, Some(InlineObject::Image { .. }));
                    let min = obj.map_or(4.0, min_size);
                    g.rect = stretch(hit.rect, hit.spin.deg, HANDLES[i], (on.0 - g.from.0, on.1 - g.from.1), keep, min);
                }
                (Some(_), Part::End(i)) => {
                    if let Some(end) = g.ends.as_mut().and_then(|e| e.get_mut(i)) {
                        *end = on;
                    }
                }
            }
        }
        self.grip = Some(g);
        self.sync_frame();
    }

    /// Carry out what the pointer did.
    pub(super) fn drop_object(&mut self) {
        let Some(g) = self.grip.take() else { return };
        self.touched = true;
        let Some(hit) = &g.hit else {
            let Some(kind) = self.brush.take() else { return };
            let to = g.ends.map_or((g.from.0 + SIDE, g.from.1 + SIDE), |e| e[1]);
            return self.draw_brush(kind, g.page, g.from, to);
        };
        if !g.moved {
            return;
        }
        let (r, old) = (g.rect, hit.rect);
        let end = |p: Point| json!({"x": p.0, "y": p.1, "page": hit.page});
        let (id, params) = match (g.part, g.ends) {
            (Part::End(i), Some(ends)) => ("shape.connect", json!({ if i == 0 { "start" } else { "end" }: end(ends[i]) })),
            (Part::Body, _) if hit.floating() => ("arrange.bounds", json!({"page": g.page, "x": r.x, "y": r.y})),
            (Part::Body, _) => match &g.drop {
                Some(to) => ("arrange.bounds", json!({ "to": to })),
                None => return,
            },
            _ if graphic(&self.s, hit).is_some() => ("picture.size", json!({"width": r.w, "height": r.h, "lockAspect": false})),
            _ => {
                let mut params = json!({"width": r.w, "height": r.h});
                let shifted = (r.x - old.x).abs() > 0.01 || (r.y - old.y).abs() > 0.01;
                if shifted && hit.floating() && hit.path.depth() == 0 {
                    (params["page"], params["x"], params["y"]) = (json!(hit.page), json!(r.x), json!(r.y));
                }
                ("arrange.bounds", params)
            }
        };
        self.change(id, &params);
    }

    /// Run a command on the object without scrolling to its place in the text.
    fn change(&mut self, id: &str, params: &Value) {
        if let Err(e) = run(&mut self.s, id, params) {
            self.say(&e);
        }
        self.touched = true;
    }

    fn draw_brush(&mut self, kind: &'static str, page: usize, a: Point, b: Point) {
        self.s.math = None;
        if let Err(e) = draw_shape(&mut self.s, kind, page, a, b, &self.ink) {
            self.say(&e);
        }
        self.notice.clear();
        self.touched = true;
    }

    /// Take up a drawing tool, or put it down.
    pub(super) fn arm(&mut self, kind: &str) {
        let kind = KINDS.iter().find(|k| k.1 == kind).map(|k| k.1);
        self.brush = if self.brush == kind { None } else { kind };
        if self.brush.is_some() {
            self.say("Drag on the page to draw. Enter places a standard size, Esc cancels.");
        }
    }

    /// Paint the selected shape, and the shapes drawn from now on.
    pub(super) fn recolor(&mut self, line: bool, color: Option<u32>) {
        *if line { &mut self.ink.line } else { &mut self.ink.fill } = color;
        self.restyle(line, &json!({"color": color.map(hex)}));
    }

    pub(super) fn reweigh(&mut self, value: &str) {
        self.ink.width = value.trim_end_matches(" pt").parse().unwrap_or(0.75);
        self.restyle(true, &json!({"width": self.ink.width}));
    }

    fn restyle(&mut self, line: bool, params: &Value) {
        match selected_or_text_box(&self.s) {
            Some((_, InlineObject::Shape { kind, .. })) if !line && kind.is_open() => {}
            Some((_, InlineObject::Shape { .. })) => self.change(if line { "shape.outline" } else { "shape.fill" }, params),
            Some(_) => self.say("Select a shape first"),
            None => {}
        }
    }

    /// Keys that go to a drawing tool or the selected object. False when they are about the text.
    pub(super) fn object_key(&mut self, name: &str, fine: bool) -> bool {
        if let Some(kind) = self.brush {
            match name {
                "Escape" => {
                    self.brush = None;
                    self.grip = None;
                    self.drag = None;
                    self.touched = true;
                    return true;
                }
                "Enter" => {
                    self.brush = None;
                    let area = self.view.area;
                    let (page, x, y) = self.view.locate(area.x + area.w / 2, area.y + area.h / 3);
                    self.draw_brush(kind, page, (x - SIDE / 2.0, y), (x + SIDE / 2.0, y + SIDE));
                    return true;
                }
                _ => {}
            }
        }
        let Some((_, obj)) = object_selection(&self.s) else { return false };
        let floats = obj.is_floating();
        let step = if fine { NUDGE_FINE } else { NUDGE };
        let (dx, dy) = match name {
            "Escape" => {
                self.s.sel = Selection::caret(self.s.sel_ends().focus.clone());
                self.touched = true;
                return true;
            }
            "Left" => (-step, 0.0),
            "Right" => (step, 0.0),
            "Up" => (0.0, -step),
            "Down" => (0.0, step),
            _ => return false,
        };
        if floats {
            self.change("arrange.nudge", &json!({"dx": dx, "dy": dy}));
        }
        floats
    }

    fn new_frame(&self) -> Frame {
        let at = |page: usize, points: &[Point]| points.iter().map(|p| self.view.window_point(page, *p)).collect::<Vec<_>>();
        if let Some(g) = self.grip.as_ref().filter(|g| g.moved) {
            if let Some(c) = g.drop.as_ref().and_then(|pos| self.view.layout.caret_on(pos, g.page)) {
                let r = self.view.place(c.page, Rect::new(c.x, c.top, 0.0, c.height));
                return Frame { bar: R::new(r.x - 1, r.y, 3, r.h), ..Frame::default() };
            }
            let line = g.hit.is_some() || self.brush.is_some_and(is_line);
            let outline = match g.ends.filter(|_| line) {
                Some(ends) => at(g.page, &ends),
                None => at(g.page, &corners(g.rect, g.hit.as_ref().map_or(0.0, |h| h.spin.deg))),
            };
            return Frame { outline, ..Frame::default() };
        }
        if let Some(outline) = self.equation_frame() {
            return Frame { outline, ..Frame::default() };
        }
        let Some(hit) = active(&self.s, &self.view) else { return Frame::default() };
        let handles = match line_ends(&self.s, &hit) {
            Some(ends) => at(hit.page, &ends),
            None => at(hit.page, &HANDLES.map(|h| on_frame(hit.rect, hit.spin.deg, h))),
        };
        // A picture of something the engine cannot lay out again gets an outline and no handles.
        if graphic(&self.s, &hit) == Some(false) {
            return Frame { outline: at(hit.page, &corners(hit.rect, hit.spin.deg)), ..Frame::default() };
        }
        let others = self.s.also_selected.iter().filter_map(|pos| self.view.layout.object(pos, self.s.page_hint));
        let others = others.map(|h| at(h.page, &corners(h.rect, h.spin.deg))).collect();
        Frame { handles, others, ..Frame::default() }
    }

    pub(super) fn sync_frame(&mut self) {
        let next = self.new_frame();
        if next != self.frame {
            for r in [self.frame.extent(), next.extent()] {
                self.mark(r.cut(self.view.area));
            }
            self.frame = next;
        }
    }

    /// Where the selected object shows, if there is one.
    pub(super) fn object_rect(&self) -> Option<R> {
        let (pos, _) = object_selection(&self.s)?;
        let hit = self.view.layout.object(&pos, self.s.page_hint)?;
        Some(self.view.place(hit.page, hit.bounds()))
    }

    /// Show with the pointer what a press would do.
    pub(super) fn hover(&mut self, x: i32, y: i32) -> Result<()> {
        let shape = if !self.view.area.has(x, y) {
            ARROW
        } else if self.brush.is_some() {
            CROSS
        } else if let Some(i) = self.frame.handle_at(x, y) {
            let hit = active(&self.s, &self.view);
            let turned = hit.map_or(0.0, |h| h.spin.deg);
            // Handles go round in steps of 45 degrees, and so does a turned frame.
            let step = (i as f32 + turned / 45.0).round().rem_euclid(8.0) as usize;
            if self.frame.handles.len() == 2 { CROSS } else { SIZING[step % 8] }
        } else if self.object_under(x, y).is_some() {
            MOVE
        } else {
            self.border_cursor(x, y)
        };
        self.win.cursor(shape)
    }
}

/// Text wrapping of an object: name and engine value.
pub(super) const WRAPS: [(&str, &str); 6] = [
    ("In line with text", "inline"),
    ("Square", "square"),
    ("Tight", "tight"),
    ("Top and bottom", "topAndBottom"),
    ("Behind text", "behindText"),
    ("In front of text", "inFrontOfText"),
];

pub(super) fn wrap_value(wrap: Wrap) -> &'static str {
    match wrap {
        Wrap::Inline => "inline",
        Wrap::Square => "square",
        Wrap::Tight | Wrap::Through => "tight",
        Wrap::TopAndBottom => "topAndBottom",
        Wrap::BehindText => "behindText",
        Wrap::InFrontOfText => "inFrontOfText",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": "Surat undangan rapat"})).unwrap();
        s
    }

    fn shown(s: &mut Session) -> ObjectHit {
        let (pos, _) = selected_or_text_box(s).expect("the new shape is active");
        s.layout().object(&pos, 0).expect("the shape is laid out")
    }

    #[test]
    fn a_side_or_corner_stretches_and_the_opposite_one_stays() {
        let r = Rect::new(100.0, 50.0, 80.0, 40.0);
        for deg in [0.0, 30.0, 90.0, 200.0] {
            for (i, h) in HANDLES.into_iter().enumerate() {
                for keep in [false, true] {
                    let new = stretch(r, deg, h, (7.0, -12.0), keep, 4.0);
                    let (a, b) = (on_frame(r, deg, HANDLES[(i + 4) % 8]), on_frame(new, deg, HANDLES[(i + 4) % 8]));
                    assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01, "{h:?} at {deg}: {a:?} {b:?}");
                    assert!(!keep || h.0 == 0 || h.1 == 0 || (new.w * r.h - new.h * r.w).abs() < 0.1, "{h:?} at {deg}: {new:?}");
                }
            }
        }
        let small = stretch(r, 0.0, (1, 1), (-500.0, -500.0), false, 18.0);
        assert!(small.w >= 18.0 && small.h >= 18.0 && small.x == r.x && small.y == r.y);
    }

    #[test]
    fn every_kind_lands_where_it_was_drawn_in_one_undo_step() {
        for (name, kind) in KINDS {
            let mut s = session();
            let before = s.doc.clone();
            // Drawn from the bottom right up, so a line has to keep its direction.
            let (a, b) = ((300.0, 400.0), (180.0, 330.0));
            draw_shape(&mut s, kind, 0, a, b, &Ink::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
            let hit = shown(&mut s);
            let near = |x: f32, y: f32| (x - y).abs() < 1.0;
            assert!(near(hit.rect.x, 180.0) && near(hit.rect.y, 330.0) && near(hit.rect.w, 120.0) && near(hit.rect.h, 70.0), "{name}: {hit:?}");
            if let Some([start, end]) = line_ends(&s, &hit) {
                assert!(near(start.0, a.0) && near(start.1, a.1) && near(end.0, b.0) && near(end.1, b.1), "{name}: {start:?} {end:?}");
            }
            assert_eq!(line_ends(&s, &hit).is_some(), is_line(kind), "{name}");
            s.undo();
            assert!(s.doc.same_content(&before), "{name}: one undo takes it away");
        }
    }

    #[test]
    fn shape_and_paint_names_are_translated_and_fit_their_lists() {
        let words = crate::lang::tests::indonesian();
        let mut canvas = Canvas::new(1, 1);
        for name in KINDS.iter().map(|k| k.0).chain(["No Fill", "No Line", "No Highlight", "Automatic"]) {
            let shown = words.get(name).unwrap_or_else(|| panic!("not translated: {name}"));
            assert!(canvas.width(shown, false) <= 130 - 26, "{shown}");
        }
    }

    #[test]
    fn a_shape_can_be_drawn_after_a_table_and_text_typed_in_a_new_box() {
        let mut s = session();
        s.run("insert.table", &json!({"rows": 2, "cols": 2})).unwrap();
        draw_shape(&mut s, "star", 0, (100.0, 300.0), (200.0, 400.0), &Ink::default()).unwrap();
        draw_shape(&mut s, "textBox", 0, (250.0, 300.0), (400.0, 380.0), &Ink::default()).unwrap();
        s.run("text.insert", &json!({"text": "Isi"})).unwrap();
        let StoryRef::Part(id) = s.sel.focus.story else { panic!("the caret is not in the box") };
        assert!(s.layout().text_box(id, 0).is_some());
        assert_eq!(s.doc.para_at(&s.sel.focus).unwrap().text, "Isi");
    }
}
