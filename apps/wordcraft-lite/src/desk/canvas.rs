//! Window-sized software canvas: flat fills, bevels, indexed icons and cached interface text.
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use vello_cpu::kurbo::Affine;
use vello_cpu::{PixmapMut, RenderContext, RenderSettings, Resources, peniko::Color};
use wordcraft_fonts::{FontDb, FontFace};

use crate::icons::{self, Icon};

pub(super) const FACE: u32 = 0xd4d0c8;
pub(super) const LIGHT: u32 = 0xffffff;
pub(super) const SHADE: u32 = 0x808080;
pub(super) const DARK: u32 = 0x404040;
pub(super) const INK: u32 = 0x000000;
pub(super) const SELECT: u32 = 0x0a246a;
/// Flat lines between and around controls.
pub(super) const RULE: u32 = 0xa8a49a;
pub(super) const MENU: u32 = 0xfaf9f7;
/// Tints of `SELECT`: under the pointer, switched on, and both.
pub(super) const HOT: u32 = blend(LIGHT, SELECT, 60);
pub(super) const CHECKED: u32 = blend(LIGHT, SELECT, 32);
pub(super) const PRESSED: u32 = blend(LIGHT, SELECT, 104);
const CACHED_LABELS: usize = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct R {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl R {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w: w.max(0), h: h.max(0) }
    }
    pub fn right(self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(self) -> i32 {
        self.y + self.h
    }
    pub fn empty(self) -> bool {
        self.w <= 0 || self.h <= 0
    }
    pub fn has(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn cut(self, o: Self) -> Self {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let (w, h) = (self.right().min(o.right()) - x, self.bottom().min(o.bottom()) - y);
        // Nothing shared: no rows either, so callers never index past the canvas.
        if w <= 0 || h <= 0 { Self::new(x, y, 0, 0) } else { Self::new(x, y, w, h) }
    }
    pub fn join(self, o: Self) -> Self {
        if self.empty() {
            return o;
        }
        if o.empty() {
            return self;
        }
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Self::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn inset(self, d: i32) -> Self {
        Self::new(self.x + d, self.y + d, self.w - 2 * d, self.h - 2 * d)
    }
}

/// Coverage of one interface label.
struct Label {
    w: i32,
    h: i32,
    advance: i32,
    alpha: Vec<u8>,
}

/// Label pixel height and the space left of the pen for overhanging glyphs.
const LABEL_H: i32 = 18;
const LABEL_BASE: i32 = 13;
const LABEL_PAD: i32 = 2;
const PPEM: f32 = 12.0;

struct Type {
    faces: [Arc<FontFace>; 2],
    labels: HashMap<(bool, String), Rc<Label>>,
}

impl Type {
    fn new() -> Self {
        let db = FontDb::global();
        let family = ["Liberation Sans", "Arimo", "DejaVu Sans"].into_iter().find(|f| db.has_family(f)).unwrap_or("Inter");
        Self { faces: [db.face(family, "Regular"), db.face(family, "Bold")], labels: HashMap::new() }
    }

    fn label(&mut self, text: &str, bold: bool) -> Rc<Label> {
        let key = (bold, text.to_owned());
        if let Some(label) = self.labels.get(&key) {
            return label.clone();
        }
        if self.labels.len() >= CACHED_LABELS {
            self.labels.clear();
        }
        let label = Rc::new(raster(&self.faces[usize::from(bold)], text));
        self.labels.insert(key, label.clone());
        label
    }
}

/// Hinted glyphs at whole-pixel pens, so small labels stay sharp on a 16-bit screen.
fn raster(face: &FontFace, text: &str) -> Label {
    let db = FontDb::global();
    let unit = f64::from(PPEM) / face.upem.max(1.0);
    let mut pens = Vec::new();
    let mut pen = 0;
    for g in wordcraft_fonts::shape(face, text, &[], |c| c) {
        pens.push((g.gid, pen));
        pen += (f64::from(g.x_advance) * unit).round() as i32;
    }
    let w = (pen + 2 * LABEL_PAD).clamp(1, 2000);
    let (w16, h16) = (w as u16, LABEL_H as u16);
    let mut ctx = RenderContext::new_with(w16, h16, RenderSettings { num_threads: 0, ..Default::default() });
    ctx.set_paint(Color::from_rgba8(255, 255, 255, 255));
    for (gid, x) in pens {
        let at = Affine::translate((f64::from(x + LABEL_PAD), f64::from(LABEL_BASE)));
        if let Some(path) = db.hinted_outline(face, gid, PPEM) {
            ctx.set_transform(at);
            ctx.fill_path(&path);
        } else {
            ctx.set_transform(at * Affine::scale(unit));
            ctx.fill_path(&face.glyph_outline(gid));
        }
    }
    ctx.flush();
    let mut rgba = vec![0u8; w as usize * LABEL_H as usize * 4];
    if let Some(map) = PixmapMut::new(w16, h16, &mut rgba) {
        ctx.render(map, &mut Resources::new());
    }
    Label { w, h: LABEL_H, advance: pen, alpha: rgba.as_chunks::<4>().0.iter().map(|p| p[3]).collect() }
}

const fn blend(under: u32, over: u32, alpha: u8) -> u32 {
    const fn mix(under: u32, over: u32, a: u32, shift: u32) -> u32 {
        let (u, o) = ((under >> shift) & 255, (over >> shift) & 255);
        ((u * (255 - a) + o * a + 127) / 255) << shift
    }
    let a = alpha as u32;
    mix(under, over, a, 16) | mix(under, over, a, 8) | mix(under, over, a, 0)
}

pub(super) struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    clip: R,
    font: Type,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, px: vec![FACE; (w * h) as usize], clip: R::new(0, 0, w, h), font: Type::new() }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        (self.w, self.h) = (w, h);
        self.px.clear();
        self.px.resize((w * h) as usize, FACE);
        self.clip = self.bounds();
    }

    pub fn bounds(&self) -> R {
        R::new(0, 0, self.w, self.h)
    }

    /// Limit drawing to `r` and return the previous limit.
    pub fn clip(&mut self, r: R) -> R {
        let old = self.clip;
        self.clip = r.cut(self.bounds());
        old
    }

    pub fn clipped(&self, r: R) -> R {
        r.cut(self.clip)
    }

    pub fn row(&mut self, x: i32, y: i32, w: i32) -> &mut [u32] {
        let at = (y * self.w + x) as usize;
        &mut self.px[at..at + w as usize]
    }

    /// Move the pixels in `r` up by `dy`, or down when `dy` is negative, as [`Window::shift`] does.
    pub fn shift(&mut self, r: R, dy: i32) {
        let r = r.cut(self.bounds());
        let rows = r.h - dy.abs();
        for i in 0..rows.max(0) {
            // Rows are moved in the order that never reads one already written.
            let row = if dy > 0 { i } else { rows - 1 - i };
            let from = ((r.y + row + dy.max(0)) * self.w + r.x) as usize;
            let to = ((r.y + row + (-dy).max(0)) * self.w + r.x) as usize;
            self.px.copy_within(from..from + r.w as usize, to);
        }
    }

    /// The pixels of `r`, row by row.
    pub fn copy(&self, r: R, into: &mut Vec<u32>) {
        let r = r.cut(self.bounds());
        into.clear();
        for y in r.y..r.bottom() {
            let at = (y * self.w + r.x) as usize;
            into.extend_from_slice(&self.px[at..at + r.w as usize]);
        }
    }

    /// Rectangles that cover where `r` differs from `before`, its earlier [`Canvas::copy`].
    pub fn changes(&self, r: R, before: &[u32]) -> Vec<R> {
        let r = r.cut(self.bounds());
        let mut found: Vec<R> = Vec::new();
        for (y, old) in (r.y..r.bottom()).zip(before.chunks_exact(r.w.max(1) as usize)) {
            let at = (y * self.w + r.x) as usize;
            let new = &self.px[at..at + r.w as usize];
            let Some(first) = new.iter().zip(old).position(|(a, b)| a != b) else { continue };
            let last = new.iter().zip(old).rposition(|(a, b)| a != b).unwrap_or(first);
            let row = R::new(r.x + first as i32, y, (last - first) as i32 + 1, 1);
            match found.last_mut().filter(|f| f.bottom() == y) {
                Some(f) => *f = f.join(row),
                None => found.push(row),
            }
        }
        found
    }

    /// Copy a picture as wide as `r`.
    pub fn image(&mut self, r: R, pixels: &[u32]) {
        let seen = self.clipped(r);
        for y in seen.y..seen.bottom() {
            let from = ((y - r.y) * r.w + seen.x - r.x) as usize;
            if let Some(row) = pixels.get(from..from + seen.w as usize) {
                self.row(seen.x, y, seen.w).copy_from_slice(row);
            }
        }
    }

    /// Print a picture as wide as `r`, dark on white, over what is there.
    pub fn stamp(&mut self, r: R, pixels: &[u32]) {
        let seen = self.clipped(r);
        for y in seen.y..seen.bottom() {
            let from = ((y - r.y) * r.w + seen.x - r.x) as usize;
            for (p, over) in self.row(seen.x, y, seen.w).iter_mut().zip(pixels.iter().skip(from)) {
                *p = blend(*p, INK, 255 - (over >> 8) as u8);
            }
        }
    }

    pub fn fill(&mut self, r: R, color: u32) {
        let r = r.cut(self.clip);
        for y in r.y..r.bottom() {
            self.row(r.x, y, r.w).fill(color);
        }
    }

    pub fn invert(&mut self, r: R) {
        let r = r.cut(self.clip);
        for y in r.y..r.bottom() {
            for p in self.row(r.x, y, r.w) {
                *p ^= 0xffffff;
            }
        }
    }

    /// A line that shows on any background. Drawing it again takes it away.
    pub fn invert_line(&mut self, a: (i32, i32), b: (i32, i32)) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steps = dx.abs().max(dy.abs()).max(1);
        let along = |d: i32, i: i32| (i64::from(d) * i64::from(i) / i64::from(steps)) as i32;
        for i in 0..steps {
            self.invert(R::new(a.0 + along(dx, i), a.1 + along(dy, i), 1, 1));
        }
    }

    /// One-pixel box, light on two sides and dark on the others.
    pub fn edge(&mut self, r: R, top: u32, bottom: u32) {
        self.fill(R::new(r.x, r.y, r.w, 1), top);
        self.fill(R::new(r.x, r.y, 1, r.h), top);
        self.fill(R::new(r.x, r.bottom() - 1, r.w, 1), bottom);
        self.fill(R::new(r.right() - 1, r.y, 1, r.h), bottom);
    }

    /// The box of a control that is under the pointer or switched on.
    pub fn lit(&mut self, r: R, color: u32) {
        self.fill(r, color);
        self.edge(r, SELECT, SELECT);
    }

    pub fn raised(&mut self, r: R) {
        self.fill(r, FACE);
        self.edge(r, SHADE, SHADE);
    }

    pub fn sunken(&mut self, r: R, color: u32) {
        self.fill(r, color);
        self.edge(r, SHADE, SHADE);
    }

    pub fn button(&mut self, r: R, label: &str, focused: bool, down: bool) {
        if down {
            self.lit(r, PRESSED);
        } else if focused {
            self.lit(r, HOT);
        } else {
            self.sunken(r, MENU);
        }
        let x = r.x + (r.w - self.width(label, false)) / 2 + i32::from(down);
        self.text(x, r.y + (r.h - LABEL_H) / 2 + i32::from(down), label, INK);
        if focused {
            self.dotted(r.inset(4));
        }
    }

    pub fn dotted(&mut self, r: R) {
        for x in (r.x..r.right()).step_by(2) {
            self.fill(R::new(x, r.y, 1, 1), INK);
            self.fill(R::new(x, r.bottom() - 1, 1, 1), INK);
        }
        for y in (r.y..r.bottom()).step_by(2) {
            self.fill(R::new(r.x, y, 1, 1), INK);
            self.fill(R::new(r.right() - 1, y, 1, 1), INK);
        }
    }

    pub fn width(&mut self, text: &str, bold: bool) -> i32 {
        self.font.label(text, bold).advance
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u32) {
        self.styled(x, y, text, color, false);
    }

    pub fn styled(&mut self, x: i32, y: i32, text: &str, color: u32, bold: bool) {
        if text.is_empty() {
            return;
        }
        let label = self.font.label(text, bold);
        let at = R::new(x - LABEL_PAD, y, label.w, label.h);
        let r = at.cut(self.clip);
        for row in r.y..r.bottom() {
            let from = ((row - at.y) * at.w + r.x - at.x) as usize;
            let alpha = &label.alpha[from..from + r.w as usize];
            for (p, a) in self.row(r.x, row, r.w).iter_mut().zip(alpha) {
                if *a != 0 {
                    *p = blend(*p, color, *a);
                }
            }
        }
    }

    /// Text cut off at `w` pixels.
    pub fn text_in(&mut self, r: R, text: &str, color: u32) {
        let old = self.clip(r.cut(self.clip));
        self.text(r.x, r.y + (r.h - LABEL_H) / 2, text, color);
        self.clip = old;
    }

    /// A label whose `&` marks the underlined access key.
    pub fn access(&mut self, x: i32, y: i32, label: &str, color: u32) {
        let Some(at) = label.find('&') else { return self.text(x, y, label, color) };
        let plain = label.replacen('&', "", 1);
        self.text(x, y, &plain, color);
        let from = self.width(&plain[..at], false);
        let key = plain[at..].chars().next().map_or(0, char::len_utf8);
        let to = self.width(&plain[..at + key], false);
        self.fill(R::new(x + from, y + LABEL_BASE + 1, to - from, 1), color);
    }

    pub fn icon(&mut self, x: i32, y: i32, icon: &Icon, mirror: bool, gray: bool) {
        icons::runs(icon, mirror, |color, left, row, width| {
            let ink = if gray { SHADE } else { icons::rgb(color) };
            if !gray || !matches!(color, 2 | 4 | 7 | 11) {
                self.fill(R::new(x + left as i32, y + row as i32, width as i32, 1), ink);
            }
        });
    }

    pub fn tick(&mut self, x: i32, y: i32, color: u32) {
        for i in 0..7 {
            self.fill(R::new(x + i, y + if i < 3 { 2 + i } else { 6 - i }, 1, 3), color);
        }
    }

    /// Small triangle pointing down (`dir` 1), up (-1), right (2) or left (-2).
    pub fn arrow(&mut self, cx: i32, cy: i32, dir: i32, color: u32) {
        for i in 0..4 {
            let half = 3 - i;
            let d = if dir > 0 { i - 1 } else { 1 - i };
            let r = if dir.abs() == 1 { R::new(cx - half, cy + d, 2 * half + 1, 1) } else { R::new(cx + d, cy - half, 1, 2 * half + 1) };
            self.fill(r, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, R, blend};

    #[test]
    fn drawing_stays_inside_the_clip() {
        let mut c = Canvas::new(40, 30);
        c.fill(c.bounds(), 0);
        c.clip(R::new(10, 5, 8, 6));
        c.fill(R::new(-20, -20, 200, 200), 0xffffff);
        c.text(0, 0, "Word processing", 0xff0000);
        for y in 0..30 {
            for x in 0..40 {
                assert!(R::new(10, 5, 8, 6).has(x, y) || c.px[(y * 40 + x) as usize] == 0, "{x},{y}");
            }
        }
        assert_ne!(c.px[5 * 40 + 10], 0);
    }

    #[test]
    fn a_shifted_picture_differs_only_where_something_new_shows() {
        for dy in [3, -3] {
            let mut c = Canvas::new(20, 30);
            let area = R::new(2, 4, 10, 20);
            let paint = |c: &mut Canvas, scroll: i32| {
                for y in area.y..area.bottom() {
                    c.fill(R::new(area.x, y, area.w, 1), (y + scroll) as u32);
                }
            };
            paint(&mut c, 10);
            c.shift(area, dy);
            let mut before = Vec::new();
            c.copy(area, &mut before);
            paint(&mut c, 10 + dy);
            let new = if dy > 0 { R::new(2, area.bottom() - dy, 10, dy) } else { R::new(2, area.y, 10, -dy) };
            assert_eq!(c.changes(area, &before), [new], "scrolled by {dy}");
        }
    }

    #[test]
    fn blending_reaches_both_ends() {
        assert_eq!(blend(0x123456, 0xabcdef, 0), 0x123456);
        assert_eq!(blend(0x123456, 0xabcdef, 255), 0xabcdef);
    }
}
