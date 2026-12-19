//! Character offsets in the editor, UTF-8 byte lengths at the WordCraft boundary.
use crate::classic::{FONTS, Format};
use crate::{Editor, LIMIT};
use eframe::egui::text::{CCursorRange, CharIndex, Galley, LayoutJob};
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Key, Modifiers, TextBuffer, Ui};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;
use wordcraft_doc::{Block, CharProps, Document, Paragraph, props::Underline};

pub(crate) mod search;

#[derive(Clone)]
pub(crate) struct Styles {
    chars: Vec<Format>,
    paragraphs: Vec<Align>,
}

impl Default for Styles {
    fn default() -> Self {
        Self::uniform("", Format::default())
    }
}

fn breaks(s: &str) -> usize {
    s.bytes().filter(|&b| b == b'\n').count()
}

fn paragraph(text: &str, index: usize) -> usize {
    text.chars().take(index).filter(|&c| c == '\n').count()
}

fn indices(cursor: CCursorRange) -> Range<usize> {
    let r = cursor.as_sorted_char_range();
    r.start.0..r.end.0
}

impl Format {
    fn props(self) -> CharProps {
        CharProps {
            font: Some(FONTS[self.family].to_string()),
            size: Some(f32::from(self.size)),
            bold: Some(self.bold),
            italic: Some(self.italic),
            underline: Some(if self.underline { Underline::Single } else { Underline::None }),
            ..Default::default()
        }
    }

    fn from_props(p: &CharProps) -> Self {
        Self {
            family: FONTS.iter().position(|name| Some(*name) == p.font.as_deref()).unwrap_or_default(),
            size: p.size.unwrap_or(12.0).round().clamp(8.0, 48.0) as u16,
            bold: p.bold == Some(true),
            italic: p.italic == Some(true),
            underline: p.underline.is_some_and(|u| u != Underline::None),
            ..Default::default()
        }
    }

    fn font(self, zoom: u16) -> FontId {
        let name = format!("{}{}", FONTS[self.family], if self.bold { "-Bold" } else { "" });
        FontId::new(f32::from(self.size) * f32::from(zoom) / 75.0, FontFamily::Name(name.into()))
    }

    fn patch(&mut self, before: Self, after: Self, force: Fields) {
        if before.family != after.family || force.family {
            self.family = after.family;
        }
        if before.size != after.size || force.size {
            self.size = after.size;
        }
        if before.bold != after.bold || force.reset {
            self.bold = after.bold;
        }
        if before.italic != after.italic || force.reset {
            self.italic = after.italic;
        }
        if before.underline != after.underline || force.reset {
            self.underline = after.underline;
        }
        self.align = Align::Min;
    }
}

// Explicit choices must also work when a mixed selection starts with the requested value.
#[derive(Clone, Copy, Default)]
pub(crate) struct Fields {
    pub family: bool,
    pub size: bool,
    pub align: bool,
    pub reset: bool,
}

impl Fields {
    pub fn any(self) -> bool {
        self.family || self.size || self.align || self.reset
    }
}

impl Styles {
    pub fn uniform(text: &str, f: Format) -> Self {
        Self { chars: vec![Format { align: Align::Min, ..f }; text.chars().count()], paragraphs: vec![f.align; breaks(text) + 1] }
    }

    // Avoid applying run offsets to a flattened table, graphic or field.
    pub fn import(doc: &Document, text: &str) -> Option<Self> {
        let mut chars = Vec::with_capacity(text.chars().count());
        let mut paragraphs = Vec::new();
        let mut lines = text.split('\n');
        for block in &doc.body {
            let p = block.as_para()?;
            if lines.next()? != p.text || !p.objects.is_empty() {
                return None;
            }
            if !paragraphs.is_empty() {
                chars.push(Format::default());
            }
            paragraphs.push(match p.props.align {
                Some(wordcraft_doc::Align::Center) => Align::Center,
                Some(wordcraft_doc::Align::Right) => Align::Max,
                _ => Align::Min,
            });
            let mut offset = 0usize;
            for run in &p.runs {
                let end = offset.checked_add(run.len)?;
                let chunk = p.text.get(offset..end)?;
                chars.extend(std::iter::repeat_n(Format::from_props(&run.props), chunk.chars().count()));
                offset = end;
            }
            if offset != p.text.len() {
                return None;
            }
        }
        if lines.next().is_some() || paragraphs.is_empty() {
            return None;
        }
        Some(Self { chars, paragraphs })
    }

    pub fn document(&self, text: &str) -> Document {
        let mut doc = Document::new();
        doc.body.clear();
        let mut offset = 0;
        for (i, line) in text.split('\n').enumerate() {
            let mut p = Paragraph::new();
            let end = offset + line.chars().count();
            let mut bytes = line.chars();
            let runs = self.chars[offset..end].chunk_by(|a, b| a == b).map(|chunk| {
                let len = bytes.by_ref().take(chunk.len()).map(char::len_utf8).sum();
                (len, chunk[0].props())
            });
            p.append_text_runs(line, runs);
            p.props.align = Some(match self.paragraphs[i] {
                Align::Min => wordcraft_doc::Align::Left,
                Align::Center => wordcraft_doc::Align::Center,
                Align::Max => wordcraft_doc::Align::Right,
            });
            doc.body.push(Arc::new(Block::Para(p)));
            offset = end + 1;
        }
        doc
    }

    pub fn current(&self, text: &str, range: Range<usize>) -> Format {
        let pos = range.start.min(self.chars.len());
        let prev = pos.checked_sub(1);
        let after_break = prev.is_some_and(|i| text.chars().nth(i) == Some('\n'));
        let from = if range.is_empty() && !after_break { pos.saturating_sub(1) } else { pos };
        let mut f = self.chars.get(from).copied().unwrap_or_default();
        f.align = self.paragraphs[paragraph(text, pos)];
        f
    }

    fn apply(&mut self, text: &str, r: Range<usize>, before: Format, after: Format, fields: Fields) {
        if before.align != after.align || fields.align {
            let first = paragraph(text, r.start);
            // An end exactly at the next paragraph start leaves that paragraph untouched.
            let last = paragraph(text, r.end.saturating_sub(1).max(r.start));
            self.paragraphs[first..=last].fill(after.align);
        }
        for f in &mut self.chars[r] {
            f.patch(before, after, fields);
        }
    }

    fn layout(&self, ui: &Ui, text: &str, width: f32, zoom: u16, typing: Format) -> Arc<Galley> {
        let mut job = LayoutJob::default();
        job.wrap.max_width = width;
        job.keep_trailing_whitespace = true;
        let mut bytes = text.char_indices();
        let mut start = 0;
        for chunk in self.chars.chunk_by(|a, b| a == b) {
            let end = bytes.by_ref().take(chunk.len()).last().map_or(start, |(at, c)| at + c.len_utf8());
            let f = chunk[0];
            let mut style = egui::TextFormat::simple(f.font(zoom), Color32::BLACK);
            style.italics = f.italic;
            if f.underline {
                style.underline = egui::Stroke::new(1.0, Color32::BLACK);
            }
            job.append(&text[start..end], 0.0, style);
            start = end;
        }
        if text.is_empty() {
            job.append("", 0.0, egui::TextFormat::simple(typing.font(zoom), Color32::BLACK));
        }
        let mut galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        if width.is_finite() && self.paragraphs.iter().any(|&a| a != Align::Min) {
            let g = Arc::make_mut(&mut galley);
            let mut para = 0;
            for row in &mut g.rows {
                let spare = (width - row.row.size.x).max(0.0);
                row.pos.x = match self.paragraphs.get(para).copied().unwrap_or(Align::Min) {
                    Align::Min => 0.0,
                    Align::Center => spare * 0.5,
                    Align::Max => spare,
                };
                if row.ends_with_newline {
                    para += 1;
                }
            }
            g.rect.max.x = g.rect.max.x.max(width);
            g.mesh_bounds.max.x += width;
        }
        galley
    }
}

struct Snapshot {
    text: String,
    styles: Styles,
    cursor: CCursorRange,
    typing: Format,
}

impl Snapshot {
    fn size(&self) -> usize {
        self.text.capacity() + self.styles.chars.capacity() * size_of::<Format>() + self.styles.paragraphs.capacity() * size_of::<Align>()
    }
}

#[derive(Default)]
pub(crate) struct Rich {
    pub styles: RefCell<Styles>,
    pub cursor: CCursorRange,
    undo: VecDeque<Snapshot>,
    redo: VecDeque<Snapshot>,
}

fn push(stack: &mut VecDeque<Snapshot>, state: Snapshot) {
    stack.push_back(state);
    let mut bytes: usize = stack.iter().map(Snapshot::size).sum();
    while stack.len() > 32 || bytes > 2 * 1024 * 1024 {
        let Some(old) = stack.pop_front() else { break };
        bytes = bytes.saturating_sub(old.size());
    }
}

impl Rich {
    pub fn new(styles: Styles) -> Self {
        Self { styles: RefCell::new(styles), ..Default::default() }
    }

    fn restore(&mut self, text: &mut String, typing: &mut Format, redo: bool) -> bool {
        let (from, to) = if redo { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        let Some(mut state) = from.pop_back() else { return false };
        std::mem::swap(text, &mut state.text);
        std::mem::swap(self.styles.get_mut(), &mut state.styles);
        std::mem::swap(&mut self.cursor, &mut state.cursor);
        std::mem::swap(typing, &mut state.typing);
        push(to, state);
        true
    }
}

// Track edits at their actual character offsets, even in runs of repeated letters.
struct Buffer<'a> {
    text: &'a mut String,
    styles: &'a RefCell<Styles>,
    typing: Format,
    cursor: CCursorRange,
    original: Option<Snapshot>,
}

impl Buffer<'_> {
    fn checkpoint(&mut self) {
        if self.original.is_none() {
            self.original =
                Some(Snapshot { text: self.text.clone(), styles: self.styles.borrow().clone(), cursor: self.cursor, typing: self.typing });
        }
    }
}

impl TextBuffer for Buffer<'_> {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text
    }
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Buffer<'static>>()
    }

    fn insert_text(&mut self, text: &str, at: CharIndex) -> usize {
        self.checkpoint();
        let p = paragraph(self.text, at.0);
        let mut s = self.styles.borrow_mut();
        let a = s.paragraphs[p];
        s.paragraphs.splice(p..p, std::iter::repeat_n(a, breaks(text)));
        let count = self.text.insert_text(text, at);
        let style = Format { align: Align::Min, ..self.typing };
        s.chars.splice(at.0..at.0, std::iter::repeat_n(style, count));
        count
    }

    fn delete_char_range(&mut self, r: Range<CharIndex>) {
        if r.is_empty() {
            return;
        }
        self.checkpoint();
        let p = paragraph(self.text, r.start.0);
        let last = paragraph(self.text, r.end.0);
        let mut s = self.styles.borrow_mut();
        s.paragraphs.drain(p + 1..last + 1);
        s.chars.drain(r.start.0..r.end.0);
        self.text.delete_char_range(r);
    }
}

impl Editor {
    pub(crate) fn commit_format(&mut self, before: Format) {
        let fields = std::mem::take(&mut self.fields);
        let range = indices(self.rich.cursor);
        self.focus = true;
        if range.is_empty() && before.align == self.fmt.align && !fields.align {
            self.status = "Format for new text".into();
            return;
        }
        let styles = self.rich.styles.get_mut();
        push(&mut self.rich.undo, Snapshot { text: self.text.clone(), styles: styles.clone(), cursor: self.rich.cursor, typing: before });
        self.rich.redo.clear();
        styles.apply(&self.text, range, before, self.fmt, fields);
        self.dirty = true;
        self.status = "Formatted".into();
    }

    fn history(&mut self, ui: &Ui, id: egui::Id) {
        let key = match self.action.as_ref() {
            Some(egui::Event::Key { key: key @ (Key::Z | Key::Y), .. }) => {
                let key = *key;
                self.action = None;
                Some(key)
            }
            _ if ui.memory(|m| m.has_focus(id)) => ui.ctx().input_mut(|i| {
                if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || i.consume_key(Modifiers::COMMAND, Key::Y) {
                    Some(Key::Y)
                } else if i.consume_key(Modifiers::COMMAND, Key::Z) {
                    Some(Key::Z)
                } else {
                    None
                }
            }),
            _ => None,
        };
        if let Some(key) = key {
            self.focus = true;
            if self.rich.restore(&mut self.text, &mut self.fmt, key == Key::Y) {
                self.dirty = true;
                self.status = if key == Key::Y { "Redone" } else { "Undone" }.into();
                ui.ctx().request_repaint();
            }
        }
    }

    pub(crate) fn body(&mut self, ui: &mut Ui) {
        let id = egui::Id::unique(("body", self.revision));
        self.history(ui, id);
        if self.focus || self.action.is_some() {
            ui.ctx().memory_mut(|m| m.request_focus(id));
            let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(Some(self.rich.cursor));
            egui::TextEdit::store_state(ui.ctx(), id, state);
            self.focus = false;
        }
        if let Some(event) = self.action.take() {
            ui.ctx().input_mut(|i| i.events.push(event));
        }
        let typing = self.fmt;
        let styles = &self.rich.styles;
        let zoom = self.zoom;
        let mut layout = |ui: &Ui, text: &dyn TextBuffer, width: f32| styles.borrow().layout(ui, text.as_str(), width, zoom, typing);
        let mut buffer = Buffer { text: &mut self.text, styles, typing, cursor: self.rich.cursor, original: None };
        let mut out = egui::TextEdit::multiline(&mut buffer)
            .id(id)
            .font(typing.font(zoom))
            .layouter(&mut layout)
            .desired_width(f32::INFINITY)
            .desired_rows(36)
            .char_limit(LIMIT)
            .frame(egui::Frame::NONE)
            .show(ui);
        if std::mem::take(&mut self.search.reveal) {
            let rect = out.galley.pos_from_cursor(self.rich.cursor.secondary).translate(out.galley_pos.to_vec2());
            ui.scroll_to_rect(rect, Some(Align::Center));
        }
        // Text-only undo snapshots would silently discard rich styles.
        out.state.clear_undoer();
        out.state.store(ui.ctx(), id);
        let changed = buffer.original.is_some();
        if let Some(old) = buffer.original.take() {
            push(&mut self.rich.undo, old);
            self.rich.redo.clear();
            self.dirty = true;
            self.status = "Editing".into();
        }
        if let Some(cursor) = out.cursor_range
            && (changed || cursor != self.rich.cursor)
        {
            self.rich.cursor = cursor;
            self.fmt = styles.borrow().current(&self.text, indices(cursor));
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Align, Buffer, CharIndex, Fields, Format, Rich, Styles, TextBuffer};
    use crate::{Editor, Result};
    use eframe::egui::text::{CCursor, CCursorRange};
    use wordcraft_doc::StoryRef;

    fn selection(a: usize, b: usize) -> CCursorRange {
        CCursorRange::two(CCursor::new(CharIndex(a)), CCursor::new(CharIndex(b)))
    }

    #[test]
    fn selection_round_trips_without_changing_neighbours() -> Result<()> {
        let text = "SURAT\nBiaya café hari ini.\n";
        let plain = Format::default();
        let title = Format { bold: true, align: Align::Center, size: 18, ..plain };
        let accent = Format { italic: true, family: 1, ..plain };
        let mut s = Styles::uniform(text, plain);
        s.apply(text, 0..6, plain, title, Fields::default());
        s.apply(text, 12..16, plain, accent, Fields::default());
        let bytes = wordcraft_docx::write(&s.document(text))?;
        let doc = wordcraft_docx::read(&bytes)?;
        assert_eq!(doc.plain_text(StoryRef::Body), text);
        let opened = Styles::import(&doc, text).ok_or("styles lost on import")?;
        assert_eq!(opened.paragraphs, [Align::Center, Align::Min, Align::Min]);
        assert!(opened.chars[0].bold && opened.chars[0].size == 18);
        assert!(!opened.chars[6].bold && !opened.chars[11].italic);
        assert!(opened.chars[12..16].iter().all(|c| c.italic && c.family == 1));
        assert!(!opened.chars[16].italic);
        Ok(())
    }

    #[test]
    fn history_handles_backwards_selection_and_a_caret_on_a_blank_line() {
        let text = "abc\n\nxyz";
        let mut editor = Editor { text: text.into(), rich: Rich::new(Styles::uniform(text, Format::default())), ..Editor::default() };
        editor.rich.cursor = selection(3, 1);
        let before = editor.fmt;
        editor.fmt.bold = true;
        editor.commit_format(before);
        assert!(editor.rich.styles.borrow().chars[1].bold);
        assert!(!editor.rich.styles.borrow().chars[0].bold);
        assert!(editor.rich.restore(&mut editor.text, &mut editor.fmt, false));
        assert!(!editor.rich.styles.borrow().chars[1].bold);
        assert!(editor.rich.restore(&mut editor.text, &mut editor.fmt, true));
        assert!(editor.rich.styles.borrow().chars[2].bold);
        editor.rich.cursor = selection(4, 4);
        let before = editor.fmt;
        editor.fmt.align = Align::Max;
        editor.commit_format(before);
        assert_eq!(editor.rich.styles.borrow().paragraphs, [Align::Min, Align::Max, Align::Min]);
    }

    #[test]
    fn edits_track_offsets_in_repeated_unicode_and_merged_paragraphs() {
        let mut text = "éé\nZ".to_owned();
        let mut s = Styles::uniform(&text, Format::default());
        s.chars[1].bold = true;
        s.paragraphs[1] = Align::Max;
        let rich = Rich::new(s);
        let mut b = Buffer { text: &mut text, styles: &rich.styles, cursor: selection(1, 1), typing: Format::default(), original: None };
        b.insert_text("é", CharIndex(1));
        assert!(b.styles.borrow().chars[2].bold);
        assert!(!b.styles.borrow().chars[1].bold);
        b.delete_char_range(CharIndex(3)..CharIndex(4));
        assert_eq!(b.as_str(), "éééZ");
        assert_eq!(b.styles.borrow().paragraphs, [Align::Min]);
        b.insert_text("\n", CharIndex(3));
        assert_eq!(b.styles.borrow().paragraphs, [Align::Min, Align::Min]);
        assert_eq!(b.styles.borrow().chars.len(), b.as_str().chars().count());
    }
}
