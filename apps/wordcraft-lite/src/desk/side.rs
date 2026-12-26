//! The ruler at the left of the page, and the top and bottom margins it changes.
use serde_json::json;
use wordcraft_layout::ViewMode;

use super::canvas::{DARK, FACE, LIGHT, R, SHADE};
use super::chrome::{CM, SNAP};
use super::form::number;
use super::{App, Drag};
use crate::Result;
use crate::lang::{fill, tr};

const WIDTH: i32 = 18;
/// Text that must stay between the margins, in points.
const LEAST: f32 = 72.0;
/// How near a margin's edge takes hold of it.
const NEAR: i32 = 4;

/// Window positions of the page with the cursor and of its text.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Side {
    paper: (i32, i32),
    text: (i32, i32),
    cm: f32,
}

/// The size of a margin dragged to `at` points from its edge of a page `page` high, beside the other margin.
fn margin(at: f32, page: f32, other: f32) -> f32 {
    ((at / SNAP).round() * SNAP).clamp(0.0, (page - other - LEAST).max(0.0))
}

impl App {
    /// The strip of this ruler: only where pages are shown as printed.
    pub(super) fn side_rect(&self) -> R {
        let top = self.ruler_rect();
        let shown = self.s.view.ruler && self.s.view.mode == ViewMode::Print;
        R::new(0, top.bottom(), if shown { WIDTH } else { 0 }, self.foot().y - top.bottom())
    }

    /// The page with the cursor, its top and bottom margins and its height.
    fn margins(&self) -> Option<(usize, [f32; 2], f32)> {
        let layout = &self.view.layout;
        let index = layout.caret_on(&self.s.sel_ends().focus, self.s.page_hint).map_or(0, |c| c.page);
        let page = layout.pages.get(index)?;
        Some((index, [page.body.y, page.h - page.body.y - page.body.h], page.h))
    }

    /// The margin the pointer drags, as it would be if let go now.
    fn dragged(&self, bottom: bool, y: i32) -> Option<f32> {
        let (index, margins, height) = self.margins()?;
        let at = self.view.on_page(index, 0, y).1;
        Some(margin(if bottom { height - at } else { at }, height, margins[usize::from(!bottom)]))
    }

    pub(super) fn new_side(&self) -> Side {
        let Some((index, mut margins, height)) = self.margins().filter(|_| !self.side_rect().empty()) else { return Side::default() };
        if let Some(Drag::Margin(bottom, y)) = self.drag
            && let Some(size) = self.dragged(bottom, y)
        {
            margins[usize::from(bottom)] = size;
        }
        let at = |y: f32| self.view.window_point(index, (0.0, y)).1;
        Side { paper: (at(0.0), at(height)), text: (at(margins[0]), at(height - margins[1])), cm: CM * self.view.scale() }
    }

    pub(super) fn draw_side(&mut self) {
        let (r, side) = (self.side_rect(), self.side);
        let old = self.c.clip(r);
        self.c.fill(r, FACE);
        let band = |y0: i32, y1: i32| R::new(3, y0, 12, y1 - y0);
        self.c.fill(band(side.paper.0, side.paper.1), 0xa8a6a0);
        self.c.fill(band(side.text.0, side.text.1), LIGHT);
        if side.cm > 1.0 {
            // Only what the window shows: a page can be far taller.
            let half = |y: i32| ((y - side.text.0) as f32 * 2.0 / side.cm) as i32;
            for half in half(side.paper.0.max(r.y))..=half(side.paper.1.min(r.bottom())) {
                let y = side.text.0 + (half as f32 * side.cm / 2.0).round() as i32;
                if half % 2 != 0 {
                    self.c.fill(R::new(7, y, 4, 1), DARK);
                } else if half != 0 {
                    let text = (half / 2).abs().to_string();
                    let w = self.c.width(&text, false);
                    self.c.text(9 - w / 2, y - 7, &text, DARK);
                }
            }
        }
        self.c.fill(R::new(r.right() - 1, r.y, 1, r.h), SHADE);
        self.c.clip(old);
    }

    /// Take hold of a margin, or open Page Setup with a double click.
    pub(super) fn press_side(&mut self, y: i32) -> Result<()> {
        if self.click.3 == 2 {
            return self.window_action("pageSetup");
        }
        let (top, bottom) = self.side.text;
        if (y - top).abs().min((y - bottom).abs()) <= NEAR {
            self.drag_side((y - bottom).abs() < (y - top).abs(), y);
        }
        Ok(())
    }

    pub(super) fn drag_side(&mut self, bottom: bool, y: i32) {
        self.drag = Some(Drag::Margin(bottom, y));
        self.touched = true;
        if let Some(size) = self.dragged(bottom, y) {
            let name = tr(if bottom { "Bottom margin: {0} cm" } else { "Top margin: {0} cm" });
            self.say(&fill(name, &[&number(f64::from(size / CM))]));
        }
    }

    pub(super) fn drop_side(&mut self, bottom: bool, y: i32) -> Result<()> {
        self.notice.clear();
        // A click without a drag leaves an uneven margin as it is.
        let Some(size) = self.dragged(bottom, y).filter(|_| (y - self.click.2).abs() > 2) else { return Ok(()) };
        self.command("layout.margins", &json!({ (if bottom { "bottom" } else { "top" }): size }))?;
        // Stay at the margin, wherever the cursor is.
        self.follow = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_margin_snaps_and_leaves_room_for_text() {
        let (page, other) = (842.0, 72.0);
        let two = margin(2.0 * CM + 1.0, page, other);
        assert!((two - 2.0 * CM).abs() < 0.01, "{two}");
        assert!(margin(-50.0, page, other).abs() < 0.01);
        assert!(margin(5000.0, page, other) + other < page);
    }
}
