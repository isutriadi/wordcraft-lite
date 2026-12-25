//! Print Layout pages. Only the lines an edit moved or changed are rasterised again.
use std::sync::Arc;

use vello_cpu::kurbo::Affine;
use wordcraft_doc::Document;
use wordcraft_layout::display::DisplayOptions;
use wordcraft_layout::para::{Line, ParaLayout};
use wordcraft_layout::{DocLayout, Page, Placed};
use wordcraft_render::RenderOptions;

use super::canvas::{Canvas, R};

const GAP: i32 = 12;
const DESK: u32 = 0x808080;
/// Glyph overhang, borders and squiggles reach this far past a line, in points.
const BLEED: f32 = 4.0;

pub(super) struct View {
    /// Where the pages show, in window pixels.
    pub area: R,
    pub zoom: f32,
    pub scroll: (i32, i32),
    pub layout: Arc<DocLayout>,
    pub display: DisplayOptions,
    tops: Vec<i32>,
    widest: i32,
    clean: Vec<u32>,
}

impl View {
    pub fn new() -> Self {
        Self {
            area: R::default(),
            zoom: 1.0,
            scroll: (0, 0),
            layout: Arc::default(),
            // Empty places of an equation are for the screen only.
            display: DisplayOptions { placeholders: true, ..DisplayOptions::default() },
            tops: vec![GAP],
            widest: 0,
            clean: Vec::new(),
        }
    }

    pub fn scale(&self) -> f32 {
        self.zoom * 96.0 / 72.0
    }

    fn size(&self, page: &Page) -> (i32, i32) {
        ((page.w * self.scale()).round() as i32, (page.h * self.scale()).round() as i32)
    }

    fn measure(&mut self) {
        let layout = self.layout.clone();
        self.tops.clear();
        self.widest = 0;
        let mut y = GAP;
        for page in &layout.pages {
            let (w, h) = self.size(page);
            self.tops.push(y);
            self.widest = self.widest.max(w);
            y += h + GAP;
        }
        self.tops.push(y);
        self.scroll_to(self.scroll.0, self.scroll.1);
    }

    pub fn content(&self) -> (i32, i32) {
        (self.widest + 2 * GAP, self.tops.last().copied().unwrap_or(GAP))
    }

    /// Scroll as far as the content allows. True if the view moved.
    pub fn scroll_to(&mut self, x: i32, y: i32) -> bool {
        let (w, h) = self.content();
        let next = (x.clamp(0, (w - self.area.w).max(0)), y.clamp(0, (h - self.area.h).max(0)));
        std::mem::replace(&mut self.scroll, next) != next
    }

    /// The page in window pixels.
    pub fn page_rect(&self, index: usize) -> R {
        let Some(page) = self.layout.pages.get(index) else { return R::default() };
        let (w, h) = self.size(page);
        let left = if self.content().0 <= self.area.w { (self.area.w - w) / 2 } else { GAP + (self.widest - w) / 2 - self.scroll.0 };
        R::new(self.area.x + left, self.area.y + self.tops[index] - self.scroll.1, w, h)
    }

    /// The page nearest a window point, and the point on it in points.
    pub fn locate(&self, x: i32, y: i32) -> (usize, f32, f32) {
        let at = y - self.area.y + self.scroll.1;
        let page = self.tops.partition_point(|t| *t - GAP / 2 <= at).saturating_sub(1).min(self.layout.pages.len().saturating_sub(1));
        let (x, y) = self.on_page(page, x, y);
        (page, x, y)
    }

    /// A window point on a page, in points, even off its paper.
    pub fn on_page(&self, page: usize, x: i32, y: i32) -> (f32, f32) {
        let r = self.page_rect(page);
        ((x - r.x) as f32 / self.scale(), (y - r.y) as f32 / self.scale())
    }

    /// A point of a page, in window pixels.
    pub fn window_point(&self, page: usize, (x, y): (f32, f32)) -> (i32, i32) {
        let r = self.page_rect(page);
        (r.x + (x * self.scale()).round() as i32, r.y + (y * self.scale()).round() as i32)
    }

    /// A rectangle of page points, in window pixels.
    pub fn place(&self, page: usize, r: wordcraft_geom::Rect) -> R {
        let (at, s) = (self.page_rect(page), self.scale());
        let (x, y) = ((r.x * s).floor() as i32, (r.y * s).floor() as i32);
        R::new(at.x + x, at.y + y, ((r.x + r.w) * s).ceil() as i32 - x, ((r.y + r.h) * s).ceil() as i32 - y)
    }

    pub fn resize(&mut self, area: R) {
        self.area = area;
        self.clean = vec![DESK; (area.w * area.h) as usize];
        self.measure();
    }

    /// Show `next`, returning what has to be rasterised.
    pub fn replace(&mut self, next: Arc<DocLayout>) -> R {
        let old = std::mem::replace(&mut self.layout, next);
        let new = self.layout.clone();
        let (tops, scroll) = (self.tops.clone(), self.scroll);
        self.measure();
        let same = old.pages.len() == new.pages.len() && tops == self.tops && scroll == self.scroll;
        if !same || old.pages.iter().zip(&new.pages).any(|(a, b)| a.w != b.w) {
            return self.area;
        }
        let mut damage = R::default();
        for (i, (a, b)) in old.pages.iter().zip(&new.pages).enumerate() {
            let paper = self.page_rect(i);
            if paper.cut(self.area).empty() {
                continue;
            }
            for (a, b) in [(&a.items, &b.items), (&a.header, &b.header), (&a.footer, &b.footer)] {
                if let Some((left, top, bottom)) = changed(a, b) {
                    let (x, y) = (left - BLEED, top - BLEED);
                    let band = wordcraft_geom::Rect::new(x, y, new.pages[i].w - x, bottom + BLEED - y);
                    damage = damage.join(self.place(i, band).cut(paper));
                }
            }
        }
        damage.cut(self.area)
    }

    /// Rasterise the pages under a window rectangle.
    pub fn raster(&mut self, doc: &Document, r: R) {
        let r = r.cut(self.area);
        if r.empty() {
            return;
        }
        for y in r.y..r.bottom() {
            self.clean_row(r.x, y, r.w).fill(DESK);
        }
        let options = RenderOptions { display: self.display.clone(), hinting: true, baseline_snap: true, ..RenderOptions::default() };
        let layout = self.layout.clone();
        for (i, page) in layout.pages.iter().enumerate() {
            let paper = self.page_rect(i);
            // A flat shadow, as on the paper of the time.
            for shadow in [R::new(paper.right(), paper.y + 3, 2, paper.h), R::new(paper.x + 3, paper.bottom(), paper.w - 1, 2)] {
                let s = shadow.cut(r);
                for y in s.y..s.bottom() {
                    self.clean_row(s.x, y, s.w).fill(0x202020);
                }
            }
            let part = paper.cut(r);
            if part.empty() {
                continue;
            }
            let view = Affine::translate((f64::from(paper.x - part.x), f64::from(paper.y - part.y))) * Affine::scale(f64::from(self.scale()));
            let image = wordcraft_render::render_region(doc, page, part.w as u32, part.h as u32, view, &options);
            let pixels = image.pixels.as_chunks::<4>().0;
            for (row, line) in pixels.chunks_exact(image.width.max(1) as usize).enumerate().take(part.h as usize) {
                for (to, p) in self.clean_row(part.x, part.y + row as i32, part.w).iter_mut().zip(line) {
                    *to = u32::from_be_bytes([0, p[0], p[1], p[2]]);
                }
            }
        }
    }

    fn clean_row(&mut self, x: i32, y: i32, w: i32) -> &mut [u32] {
        let at = ((y - self.area.y) * self.area.w + x - self.area.x) as usize;
        &mut self.clean[at..at + w.max(0) as usize]
    }

    /// Move the picture after a scroll and return the strip that came into view.
    pub fn shift(&mut self, before: (i32, i32)) -> R {
        let dy = self.scroll.1 - before.1;
        let (w, h) = (self.area.w, self.area.h);
        if self.scroll.0 != before.0 || dy.abs() >= h {
            return self.area;
        }
        let skip = (dy.abs() * w) as usize;
        let len = self.clean.len();
        if dy > 0 {
            self.clean.copy_within(skip.., 0);
            R::new(self.area.x, self.area.y + h - dy, w, dy)
        } else {
            self.clean.copy_within(..len - skip, skip);
            R::new(self.area.x, self.area.y, w, -dy)
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas) {
        let r = canvas.clipped(self.area);
        for y in r.y..r.bottom() {
            canvas.row(r.x, y, r.w).copy_from_slice(self.clean_row(r.x, y, r.w));
        }
    }
}

/// Left edge, top and bottom, in points, of what differs between two versions of a page's items.
type Span = (f32, f32, f32);

fn changed(a: &[Placed], b: &[Placed]) -> Option<Span> {
    let head = a.iter().zip(b).take_while(|(a, b)| same(a, b)).count();
    let (a, b) = (&a[head..], &b[head..]);
    let tail = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| same(a, b)).count();
    let (a, b) = (&a[..a.len() - tail], &b[..b.len() - tail]);
    if let ([a], [b]) = (a, b)
        && let Some(span) = changed_lines(a, b)
    {
        return Some(span);
    }
    a.iter().chain(b).map(whole).reduce(widen)
}

fn whole(item: &Placed) -> Span {
    let (rect, spin, room) = match item {
        Placed::Shape { rect, spin, stroke_width, effects, .. } => {
            // Arrowheads reach a few line widths past the shape, shadows and glows much further.
            let far = if effects.shadow.is_some() || effects.glow.is_some() { 200.0 } else { 0.0 };
            (rect, spin, far + 3.0 * stroke_width)
        }
        Placed::Image { rect, spin, .. } | Placed::Graphic { rect, spin, .. } | Placed::Clip { rect, spin, .. } => (rect, spin, 0.0),
        _ => {
            let (top, bottom) = item.vertical_span();
            return (0.0, top, bottom);
        }
    };
    let (middle, half) = (rect.y + rect.h / 2.0, spin.extent(rect.w, rect.h).1 / 2.0 + room);
    (0.0, middle - half, middle + half)
}

fn widen(a: Span, b: Span) -> Span {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2))
}

fn same(a: &Placed, b: &Placed) -> bool {
    match (a, b) {
        (Placed::Lines { para: p, l0, l1, x, y, turn, .. }, Placed::Lines { para: q, l0: m0, l1: m1, x: u, y: v, turn: t, .. }) => {
            Arc::ptr_eq(p, q) && (l0, l1, x, y, turn) == (m0, m1, u, v, t)
        }
        (Placed::Lines { .. }, _) | (_, Placed::Lines { .. }) => false,
        _ => format!("{a:?}") == format!("{b:?}"),
    }
}

/// The lines that differ between two versions of one plain paragraph in the same place, from the
/// first character that does.
fn changed_lines(a: &Placed, b: &Placed) -> Option<Span> {
    let (Placed::Lines { para: p, l0, l1, x, y, turn, .. }, Placed::Lines { para: q, l0: m0, l1: m1, x: u, y: v, turn: t, .. }) = (a, b) else {
        return None;
    };
    let plain = |p: &ParaLayout| p.issues.is_empty() && p.maths.is_empty() && p.label.is_none() && p.drop_cap.is_none() && !p.rp.bidi;
    if turn.is_turned() || (l0, l1, x, y, turn) != (m0, m1, u, v, t) || p.rp != q.rp || !plain(p) || !plain(q) {
        return None;
    }
    let origin = y - p.lines.get(*l0)?.top;
    let mut span: Option<Span> = None;
    for i in *l0..*l1 {
        let (l, m) = (p.lines.get(i)?, q.lines.get(i)?);
        if l.top != m.top || l.height != m.height || l.baseline != m.baseline {
            return None;
        }
        let (n, o) = (l.c1 - l.c0, m.c1 - m.c0);
        let kept = (0..n.min(o)).take_while(|k| same_cluster(p, l, q, m, *k)).count();
        if kept < n.max(o) || l.hyphen != m.hyphen {
            // Kerning and ligatures reach back to the character before.
            let left = l.xs.get(kept.saturating_sub(1)).copied().unwrap_or(0.0);
            let at = (x + left, origin + l.top, origin + l.top + l.height);
            span = Some(span.map_or(at, |s| widen(s, at)));
        }
    }
    // Something else about the paragraph changed: redraw all of it.
    span.or_else(|| Some(whole(a)))
}

/// Whether the `k`th character of two lines looks the same and stands in the same place.
fn same_cluster(p: &ParaLayout, l: &Line, q: &ParaLayout, m: &Line, k: usize) -> bool {
    let (Some(c), Some(d)) = (p.clusters.get(l.c0 + k), q.clusters.get(m.c0 + k)) else { return false };
    let styled = match (p.styles.get(c.style as usize), q.styles.get(d.style as usize)) {
        (Some(s), Some(t)) => Arc::ptr_eq(&s.rc, &t.rc) || s.rc == t.rc,
        _ => false,
    };
    let drawn = |p: &ParaLayout, g0: u32, g1: u32| -> Option<Vec<(u32, u32, u32)>> {
        Some(p.glyphs.get(g0 as usize..g1 as usize)?.iter().map(|g| (g.gid, g.dx.to_bits(), g.dy.to_bits())).collect())
    };
    styled && c.kind == d.kind && l.xs.get(k) == m.xs.get(k) && drawn(p, c.g0, c.g1) == drawn(q, d.g0, d.g1)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wordcraft_engine::Session;

    use super::{Document, R, View};

    /// The first and last places two pictures differ. The rasteriser rounds edge coverage a
    /// little differently when a region starts elsewhere, which is not stale.
    fn stale(a: &[u32], b: &[u32], w: usize) -> Option<[(usize, usize); 2]> {
        let far = |a: u32, b: u32| a.to_be_bytes().into_iter().zip(b.to_be_bytes()).any(|(a, b)| a.abs_diff(b) > 40);
        let mut all = a.iter().zip(b).enumerate().filter(|(_, (a, b))| far(**a, **b)).map(|(i, _)| (i % w, i / w));
        let first = all.next()?;
        Some([first, all.next_back().unwrap_or(first)])
    }

    /// What a scroll, an edit or a format change repaints must match a page painted afresh.
    #[test]
    fn repainting_the_damage_equals_repainting_everything() {
        let mut s = Session::new(Document::new());
        let area = R::new(0, 0, 500, 300);
        let mut view = View::new();
        view.replace(s.layout());
        view.resize(area);
        view.raster(&s.doc, area);
        let words = "Surat undangan rapat untuk semua anggota yang hadir pada pagi hari ini ";
        let steps = [
            ("text.insert", json!({"text": words})),
            ("text.insert", json!({"text": "f"})),
            ("text.insert", json!({"text": "i"})),
            ("para.justify", json!({})),
            ("text.insert", json!({"text": words})),
            ("caret.home", json!({})),
            ("text.insert", json!({"text": "di"})),
            ("select.word", json!({})),
            ("format.bold", json!({})),
            ("format.highlight", json!({"color": "yellow"})),
            ("text.newParagraph", json!({})),
            ("insert.table", json!({"rows": 2, "cols": 3})),
            ("text.insert", json!({"text": "Nama"})),
            ("text.backspace", json!({})),
            ("para.bullets", json!({})),
            ("edit.undo", json!({})),
            ("caret.docEnd", json!({})),
            ("insert.equation", json!({"linear": "x=1/2"})),
            ("equation.type", json!({"text": "+y"})),
            ("equation.insertStructure", json!({"id": "nary.sumLimits"})),
            ("equation.exit", json!({})),
            ("insert.shape", json!({"kind": "ellipse"})),
            ("arrange.wrap", json!({"wrap": "inFrontOfText"})),
            ("shape.outline", json!({"width": 6})),
            ("arrange.bounds", json!({"page": 0, "x": 60, "y": 60, "width": 90, "height": 20})),
            ("arrange.rotation", json!({"degrees": 80})),
        ];
        for (id, params) in steps {
            s.run(id, &params).unwrap();
            let damage = view.replace(s.layout());
            view.raster(&s.doc, damage);
            let shown = view.clean.clone();
            view.raster(&s.doc, area);
            assert_eq!(stale(&shown, &view.clean, 500), None, "{id} repainted only {damage:?}");
            let before = view.scroll;
            view.scroll_to(0, if before.1 == 0 { 37 } else { 0 });
            let strip = view.shift(before);
            view.raster(&s.doc, strip);
            let shown = view.clean.clone();
            view.raster(&s.doc, area);
            assert_eq!(stale(&shown, &view.clean, 500), None, "scrolled by {strip:?} after {id}");
        }
    }

    #[test]
    fn typing_at_the_end_repaints_little() {
        let mut s = Session::new(Document::new());
        crate::desk::dialogs::proof(&mut s, false);
        s.run("text.insert", &json!({"text": "Surat undangan rapat"})).unwrap();
        let mut view = View::new();
        view.replace(s.layout());
        view.resize(R::new(0, 0, 900, 600));
        s.run("text.insert", &json!({"text": "a"})).unwrap();
        let typed = view.replace(s.layout());
        let line = view.place(0, view.layout.pages[0].body);
        assert!(!typed.empty() && typed.x > line.x && typed.h * 5 < line.h, "{typed:?} in {line:?}");
    }
}
