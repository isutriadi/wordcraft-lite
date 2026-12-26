//! Dragging on the page: table borders, to size columns and rows, and selected text, to move it.

use serde_json::json;
use wordcraft_engine::Session;
use wordcraft_engine::cmd::table_resize::{self, Edge};
use wordcraft_engine::doc::Pos;
use wordcraft_geom::Rect;

use super::canvas::R;
use super::{App, Drag};
use crate::Result;

/// How near a border the pointer takes hold of it, in pixels.
const REACH: f32 = 4.0;
/// How far the pointer goes before a press on selected text is a drag and not a click.
const SLACK: i32 = 4;
/// X11 cursor font shapes.
const SIZE_COLUMN: u16 = 108;
const SIZE_ROW: u16 = 116;
const SIZE_TABLE: u16 = 14;

/// Move the selected text to `to`, or copy it there, as one step to undo. Nothing happens when
/// `to` is inside the selection.
pub(super) fn move_text(s: &mut Session, to: Pos, copy: bool) -> std::result::Result<bool, String> {
    let source = s.sel.clone();
    let (start, end) = source.ordered();
    if source.is_collapsed()
        || s.cell_range().is_some()
        || to.story != start.story
        || (to > start && to < end)
        || (!copy && (to == start || to == end))
    {
        return Ok(false);
    }
    let run = |s: &mut Session, id: &str| s.run(id, &json!({})).map(drop).map_err(|e| e.to_string());
    let kept = (s.clipboard.clone(), s.clipboard_text.clone(), s.clipboard_html.clone(), s.clipboard_rtf.clone());
    let mark = s.undo_mark();
    let done = (|| {
        run(s, "edit.copy")?;
        // Whatever comes later in the text changes first, so that the other position still holds.
        if to >= end {
            s.sel.anchor = to.clone();
            s.sel.focus = to.clone();
            run(s, "edit.paste")?;
            if !copy {
                let pasted = s.sel.focus.clone();
                s.sel = source.clone();
                run(s, "text.delete")?;
                // Text moved up if it landed later in the same paragraph.
                let same = start.path == end.path && to.path == start.path;
                s.sel.focus = pasted;
                if same {
                    s.sel.focus.off = s.sel.focus.off.saturating_sub(end.off - start.off);
                }
                s.sel.anchor = s.sel.focus.clone();
            }
        } else {
            if !copy {
                run(s, "text.delete")?;
            }
            s.sel.anchor = to.clone();
            s.sel.focus = to.clone();
            run(s, "edit.paste")?;
        }
        Ok::<_, String>(())
    })();
    (s.clipboard, s.clipboard_text, s.clipboard_html, s.clipboard_rtf) = kept;
    if let Err(e) = done {
        s.revert_since(mark);
        return Err(e);
    }
    s.merge_undo_since(mark);
    Ok(true)
}

impl App {
    /// The table border under the pointer.
    fn border_at(&self, x: i32, y: i32) -> Option<(usize, f32, f32, Edge)> {
        if !self.view.area.has(x, y) {
            return None;
        }
        let (page, px, py) = self.view.locate(x, y);
        let target = table_resize::resize_target(&self.view.layout, &self.s.doc, page, px, py, REACH / self.view.scale())?;
        Some((page, px, py, target.edge))
    }

    /// The pointer's shape over a table border, or 0.
    pub(super) fn border_cursor(&self, x: i32, y: i32) -> u16 {
        match self.border_at(x, y).map(|b| b.3) {
            Some(Edge::Column(_)) => SIZE_COLUMN,
            Some(Edge::Row(_)) => SIZE_ROW,
            Some(Edge::Corner) => SIZE_TABLE,
            None => 0,
        }
    }

    /// Take hold of a table border, or with a double click fit the column to its text.
    pub(super) fn press_border(&mut self, x: i32, y: i32, count: u8) -> Result<bool> {
        let Some((page, px, py, edge)) = self.border_at(x, y) else { return Ok(false) };
        let reach = REACH / self.view.scale();
        if count == 2 && matches!(edge, Edge::Column(_)) {
            self.command("table.fitColumn", &json!({"page": page, "x": px, "y": py, "reach": reach}))?;
        } else {
            self.drag = Some(Drag::Border { page, from: (px, py), edge });
        }
        Ok(true)
    }

    /// Show where the border would go.
    pub(super) fn drag_border(&mut self, edge: Edge, x: i32, y: i32) {
        let area = self.view.area;
        let line = match edge {
            Edge::Column(_) => R::new(x, area.y, 1, area.h),
            Edge::Row(_) => R::new(area.x, y, area.w, 1),
            Edge::Corner => R::new(x - 4, y - 4, 8, 8),
        };
        self.show_guide(line.cut(area));
    }

    pub(super) fn drop_border(&mut self, page: usize, from: (f32, f32), x: i32, y: i32, shift: bool) -> Result<()> {
        self.show_guide(R::default());
        let to = self.view.on_page(page, x, y);
        if (to.0 - from.0).abs() + (to.1 - from.1).abs() < 1.0 {
            return Ok(());
        }
        let reach = REACH / self.view.scale();
        self.command("table.resizeDrag", &json!({"page": page, "x": from.0, "y": from.1, "toX": to.0, "toY": to.1, "shift": shift, "reach": reach}))
    }

    /// Whether the pointer is on the selected text.
    pub(super) fn on_selection(&self, x: i32, y: i32) -> bool {
        !self.s.sel.is_collapsed() && self.s.cell_range().is_none() && self.s.column_segments().is_none() && self.selected.iter().any(|r| r.has(x, y))
    }

    fn text_at(&self, x: i32, y: i32) -> Option<Pos> {
        let (page, px, py) = self.view.locate(x, y);
        self.view.layout.hit(page, px, py, self.s.sel.focus.story)
    }

    pub(super) fn drag_text(&mut self, from: (i32, i32), moved: bool, x: i32, y: i32) {
        let moved = moved || (x - from.0).abs().max((y - from.1).abs()) > SLACK;
        self.drag = Some(Drag::Text { from, moved });
        if !moved {
            return;
        }
        let area = self.view.area;
        let over = (y - area.bottom()).max(0) + (y - area.y).min(0);
        if over != 0 {
            self.scroll(self.view.scroll.0, self.view.scroll.1 + over.clamp(-60, 60));
        }
        let place = self.text_at(x, y.clamp(area.y, area.bottom() - 1)).and_then(|p| self.view.layout.caret_on(&p, self.s.page_hint));
        let bar = place.map(|c| self.view.place(c.page, Rect::new(c.x, c.top, 0.0, c.height)));
        self.show_guide(bar.map(|r| R::new(r.x, r.y, 2, r.h).cut(area)).unwrap_or_default());
    }

    pub(super) fn drop_text(&mut self, moved: bool, x: i32, y: i32, copy: bool) -> Result<()> {
        self.show_guide(R::default());
        if !moved {
            self.point(x, y, false);
            return Ok(());
        }
        let Some(to) = self.text_at(x, y) else { return Ok(()) };
        match move_text(&mut self.s, to, copy) {
            Ok(done) => self.touched |= done,
            Err(e) => self.say(&e),
        }
        self.follow = true;
        Ok(())
    }

    pub(super) fn show_guide(&mut self, line: R) {
        if line != self.guide {
            self.mark(self.guide);
            self.mark(line);
            self.guide = line;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_engine::Selection;
    use wordcraft_engine::doc::Document;

    fn session(lines: &[&str]) -> Session {
        let mut s = Session::new(Document::new());
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                s.run("text.newParagraph", &json!({})).unwrap();
            }
            s.run("text.insert", &json!({"text": line})).unwrap();
        }
        s
    }

    fn at(s: &Session, para: usize, off: usize) -> Pos {
        let mut p = s.doc.start_of(s.sel.focus.story);
        for _ in 0..para {
            let end = Pos { off: s.doc.para_at(&p).unwrap().text.len(), ..p.clone() };
            let mut probe = Session::new(s.doc.clone());
            probe.sel = Selection { anchor: end.clone(), focus: end };
            probe.run("caret.right", &json!({})).unwrap();
            p = probe.sel.focus.clone();
        }
        Pos { off, ..p }
    }

    fn text(s: &Session) -> String {
        let story = s.sel.focus.story;
        s.doc.copy_range(&s.doc.start_of(story), &s.doc.end_of(story)).plain_text().trim_end().to_owned()
    }

    fn select(s: &mut Session, para: usize, from: usize, to: usize) {
        s.sel = Selection { anchor: at(s, para, from), focus: at(s, para, to) };
    }

    #[test]
    fn dragged_text_moves_either_way_and_undoes_in_one_step() {
        let mut s = session(&["satu dua tiga"]);
        for (from, to, target, expect) in [(0, 5, 13, "dua tigasatu "), (9, 13, 0, "tigasatu dua "), (0, 5, 9, "dua satu tiga")] {
            select(&mut s, 0, from, to);
            let target = at(&s, 0, target);
            assert!(move_text(&mut s, target, false).unwrap());
            assert_eq!(text(&s), expect.trim_end());
            assert!(s.undo());
            assert_eq!(text(&s), "satu dua tiga");
        }
    }

    #[test]
    fn dragged_text_crosses_paragraphs_and_can_be_copied() {
        let mut s = session(&["satu ", "dua"]);
        select(&mut s, 0, 0, 5);
        let target = at(&s, 1, 3);
        assert!(move_text(&mut s, target, false).unwrap());
        assert_eq!(text(&s), "\nduasatu");
        s.undo();
        select(&mut s, 0, 0, 5);
        let target = at(&s, 1, 0);
        assert!(move_text(&mut s, target, true).unwrap());
        assert_eq!(text(&s), "satu \nsatu dua");
    }

    #[test]
    fn dropping_text_on_itself_changes_nothing_and_keeps_the_clipboard() {
        let mut s = session(&["satu dua"]);
        select(&mut s, 0, 0, 4);
        s.clipboard_text = "lama".into();
        let inside = at(&s, 0, 2);
        assert!(!move_text(&mut s, inside, false).unwrap());
        let end = at(&s, 0, 8);
        move_text(&mut s, end, false).unwrap();
        assert_eq!(s.clipboard_text, "lama");
    }
}
