//! Direct paragraph formatting, in twentieths of a point and 240ths of a line.
use super::{Snapshot, indices, paragraph, push};
use crate::Editor;
use eframe::egui::{self, Align, Color32, Key, Modifiers, RichText, Stroke, Ui, vec2};
use std::ops::RangeInclusive;
use wordcraft_doc::{ParaProps, props::LineSpacing};

const BLUE: Color32 = Color32::from_rgb(25, 64, 135);
const FACE: Color32 = Color32::from_rgb(236, 233, 216);
const MAX_INDENT: i16 = 144 * 20;
const MAX_SPACE: i16 = 72 * 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Para {
    pub align: Align,
    pub left: i16,
    pub right: i16,
    pub first: i16,
    pub before: i16,
    pub after: i16,
    pub line: i16,
}

impl Para {
    pub(super) fn new(align: Align) -> Self {
        Self { align, left: 0, right: 0, first: 0, before: 0, after: 0, line: 240 }
    }

    pub(super) fn read(p: &ParaProps) -> Self {
        fn units(v: Option<f32>, min: i16, max: i16) -> i16 {
            ((v.unwrap_or_default() * 20.0).round() as i16).clamp(min, max)
        }
        let align = match p.align {
            Some(wordcraft_doc::Align::Center) => Align::Center,
            Some(wordcraft_doc::Align::Right) => Align::Max,
            _ => Align::Min,
        };
        let first = units(p.indent_first, -MAX_INDENT, MAX_INDENT);
        let line = match p.line_spacing {
            Some(LineSpacing::Multiple(n)) => ((n * 240.0).round() as i16).clamp(240, 720),
            _ => 240,
        };
        Self {
            align,
            left: units(p.indent_left, 0, MAX_INDENT).max(-first),
            right: units(p.indent_right, 0, MAX_INDENT),
            first,
            before: units(p.space_before, 0, MAX_SPACE),
            after: units(p.space_after, 0, MAX_SPACE),
            line,
        }
    }

    pub(super) fn write(self, p: &mut ParaProps) {
        p.align = Some(match self.align {
            Align::Min => wordcraft_doc::Align::Left,
            Align::Center => wordcraft_doc::Align::Center,
            Align::Max => wordcraft_doc::Align::Right,
        });
        p.indent_left = Some(f32::from(self.left) / 20.0);
        p.indent_right = Some(f32::from(self.right) / 20.0);
        p.indent_first = Some(f32::from(self.first) / 20.0);
        p.space_before = Some(f32::from(self.before) / 20.0);
        p.space_after = Some(f32::from(self.after) / 20.0);
        p.line_spacing = Some(LineSpacing::Multiple(f32::from(self.line) / 240.0));
    }

    pub(super) fn indented(self) -> bool {
        self.left != 0 || self.right != 0 || self.first != 0
    }

    // Keep a usable text column at high zoom and on a very narrow screen.
    pub(super) fn margins(self, width: f32, scale: f32) -> (f32, f32, f32) {
        let widest = f32::from(self.left + self.right + self.first.max(0));
        let unit = scale.min((width - 48.0).max(0.0) / widest.max(1.0));
        (unit * f32::from(self.left), unit * f32::from(self.right), unit * f32::from(self.first))
    }
}

#[derive(Default)]
struct Changes {
    align: bool,
    left: bool,
    right: bool,
    first: bool,
    before: bool,
    after: bool,
    line: bool,
}

pub(crate) struct ParagraphDialog {
    range: RangeInclusive<usize>,
    draft: Para,
    changed: Changes,
    mixed: bool,
}

fn points(ui: &mut Ui, name: &str, value: &mut i16, limit: i16) -> bool {
    let mut pt = f32::from(*value) / 20.0;
    let field = egui::DragValue::new(&mut pt).speed(0.5).range(0.0..=f32::from(limit) / 20.0).suffix(" pt").max_decimals(2);
    let response = ui.add_sized([74.0, 23.0], field).accessible_name(name);
    if response.changed() {
        *value = (pt * 20.0).round() as i16;
    }
    response.changed()
}

impl ParagraphDialog {
    // Only edited properties propagate across a mixed selection.
    fn applied(&self, mut p: Para) -> Para {
        let d = self.draft;
        let mask = &self.changed;
        if mask.align {
            p.align = d.align;
        }
        if mask.left {
            p.left = d.left;
        }
        if mask.right {
            p.right = d.right;
        }
        if mask.first {
            p.first = d.first;
        }
        if mask.before {
            p.before = d.before;
        }
        if mask.after {
            p.after = d.after;
        }
        if mask.line {
            p.line = d.line;
        }
        p.left = p.left.max(-p.first);
        p
    }

    fn indents(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        let mask = &mut self.changed;
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([82.0, 22.0], egui::Label::new("Alignment"));
            for (align, label) in [(Align::Min, "Left"), (Align::Center, "Center"), (Align::Max, "Right")] {
                mask.align |= ui.selectable_value(&mut d.align, align, label).clicked();
            }
        });
        ui.separator();
        ui.label(RichText::new("Indentation").strong().color(BLUE));
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([82.0, 22.0], egui::Label::new("Left"));
            let mut left = d.left.max(-d.first);
            if points(ui, "Left indent", &mut left, MAX_INDENT) {
                d.left = left;
                mask.left = true;
            }
            ui.add_space(26.0);
            ui.add_sized([60.0, 22.0], egui::Label::new("Right"));
            mask.right |= points(ui, "Right indent", &mut d.right, MAX_INDENT);
        });
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([82.0, 22.0], egui::Label::new("Special"));
            let hanging = ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::T));
            for (kind, label) in [(0, "None"), (1, "First line"), (-1, "Hanging")] {
                if ui.selectable_label(d.first.signum() == kind, label).clicked() || (hanging && kind == -1) {
                    d.first = kind * if d.first == 0 { 360 } else { d.first.abs() };
                    mask.first = true;
                }
            }
            if d.first != 0 {
                ui.label("By");
                let mut amount = d.first.abs();
                mask.first |= points(ui, "By", &mut amount, MAX_INDENT);
                d.first = d.first.signum() * amount;
            }
        });
    }

    fn spacing(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        let mask = &mut self.changed;
        ui.separator();
        ui.label(RichText::new("Spacing").strong().color(BLUE));
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([82.0, 22.0], egui::Label::new("Before"));
            mask.before |= points(ui, "Before paragraph", &mut d.before, MAX_SPACE);
            ui.add_space(26.0);
            ui.add_sized([60.0, 22.0], egui::Label::new("After"));
            mask.after |= points(ui, "After paragraph", &mut d.after, MAX_SPACE);
        });
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([82.0, 22.0], egui::Label::new("Line spacing"));
            for (line, label, key) in [(240, "Single", Key::Num1), (360, "1.5 lines", Key::Num5), (480, "Double", Key::Num2)] {
                if ui.selectable_label(d.line == line, label).clicked() || ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, key)) {
                    d.line = line;
                    mask.line = true;
                }
            }
            if !matches!(d.line, 240 | 360 | 480) {
                ui.label(format!("{:.2} lines", f32::from(d.line) / 240.0));
            }
        });
    }

    fn preview(&self, ui: &mut Ui) {
        let mut d = self.draft;
        d.left = d.left.max(-d.first);
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 78.0));
        let painter = ui.painter();
        painter.rect_filled(rect, 0, Color32::WHITE);
        let width = rect.width() - 36.0;
        let (left, right, first) = d.margins(width, 0.022);
        let start = rect.left() + 18.0;
        let mut y = rect.top() + 7.0;
        painter.rect_filled(egui::Rect::from_min_size(egui::pos2(start, y), vec2(width * 0.7, 3.0)), 0, Color32::LIGHT_GRAY);
        y += 8.0 + f32::from(d.before) / 120.0;
        for (i, fraction) in [0.93, 1.0, 0.64].into_iter().enumerate() {
            let x = left + if i == 0 { first } else { 0.0 };
            let free = width - x - right;
            let shift = d.align.to_factor() * free * (1.0 - fraction);
            let pos = egui::pos2(start + x + shift, y);
            painter.rect_filled(egui::Rect::from_min_size(pos, vec2(free * fraction, 3.0)), 0, BLUE);
            y += f32::from(d.line) / 48.0;
        }
        y = (y + f32::from(d.after) / 120.0 + 3.0).min(rect.bottom() - 5.0);
        painter.rect_filled(egui::Rect::from_min_size(egui::pos2(start, y), vec2(width * 0.82, 3.0)), 0, Color32::LIGHT_GRAY);
    }

    fn show(&mut self, ui: &mut Ui) -> (bool, bool) {
        let width = (ui.ctx().content_rect().width() - 40.0).clamp(310.0, 426.0);
        ui.set_width(width);
        egui::Frame::NONE.fill(BLUE).inner_margin(5).show(ui, |ui| {
            ui.set_width(width - 10.0);
            ui.label(RichText::new("Paragraph").strong().color(Color32::WHITE));
        });
        if self.mixed {
            ui.label("Mixed selection. Only edited settings will change.");
        }
        self.indents(ui);
        self.spacing(ui);
        ui.separator();
        ui.label(RichText::new("Preview").strong().color(BLUE));
        self.preview(ui);
        ui.horizontal(|ui| {
            ui.label("Ctrl+Enter to apply");
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let cancel = ui.add_sized([75.0, 24.0], egui::Button::new("Cancel")).clicked();
                let accept = ui.add_sized([75.0, 24.0], egui::Button::new("OK").stroke(Stroke::new(1.0, BLUE))).clicked();
                (accept, cancel)
            })
            .inner
        })
        .inner
    }
}

impl Editor {
    pub(crate) fn open_paragraph(&mut self) {
        let r = indices(self.rich.cursor);
        let start = paragraph(&self.text, r.start);
        let end = paragraph(&self.text, r.end.saturating_sub(1).max(r.start));
        let range = start..=end;
        let values = &self.rich.styles.get_mut().paragraphs;
        let draft = values[start];
        let mixed = values[range.clone()].iter().any(|&v| v != draft);
        self.para_dialog = Some(ParagraphDialog { range, draft, mixed, changed: Changes::default() });
    }

    fn apply_paragraph(&mut self, dialog: &ParagraphDialog) {
        let styles = self.rich.styles.get_mut();
        if !styles.paragraphs[dialog.range.clone()].iter().any(|&p| dialog.applied(p) != p) {
            return;
        }
        push(&mut self.rich.undo, Snapshot { text: self.text.clone(), styles: styles.clone(), cursor: self.rich.cursor, typing: self.fmt });
        self.rich.redo.clear();
        for p in &mut styles.paragraphs[dialog.range.clone()] {
            *p = dialog.applied(*p);
        }
        self.fmt.align = styles.paragraphs[*dialog.range.start()].align;
        self.dirty = true;
        self.status = "Paragraph formatted".into();
    }

    pub(crate) fn paragraph_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.para_dialog.take() else { return };
        let frame = egui::Frame::NONE.fill(FACE).stroke(Stroke::new(1.0, BLUE)).inner_margin(8);
        let modal = egui::Modal::new(egui::Id::unique("paragraph")).frame(frame).backdrop_color(Color32::from_black_alpha(42));
        let apply = ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Enter));
        let (ok, cancel) = modal.show(ctx, |ui| dialog.show(ui)).inner;
        if cancel || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.focus = true;
        } else if ok || apply {
            self.apply_paragraph(&dialog);
            self.focus = true;
        } else {
            self.para_dialog = Some(dialog);
            return;
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::{Editor, Para};
    use crate::rich::{Buffer, Rich, Styles};
    use crate::{Format, Result, classic};
    use eframe::egui::text::{CCursor, CCursorRange, CharIndex};
    use eframe::egui::{self, Align, TextBuffer};

    #[test]
    fn docx_keeps_both_indent_kinds_line_spacing_and_gaps() -> Result<()> {
        let text = "Judul\nIsi surat\nLampiran";
        let mut styles = Styles::uniform(text, Format::default());
        styles.paragraphs[0] = Para { before: 120, after: 240, ..Para::new(Align::Center) };
        styles.paragraphs[1] = Para { left: 720, right: 360, first: -360, line: 360, ..Para::new(Align::Min) };
        styles.paragraphs[2] = Para { first: 240, line: 480, ..Para::new(Align::Max) };
        let bytes = wordcraft_docx::write(&styles.document(text))?;
        let doc = wordcraft_docx::read(&bytes)?;
        let saved = Styles::import(&doc, text).ok_or("paragraphs lost")?;
        assert_eq!(saved.paragraphs, styles.paragraphs);
        Ok(())
    }

    #[test]
    fn a_mixed_backwards_selection_skips_the_next_start_and_undo_is_atomic() {
        let text = "Ab\nCd\nEf";
        let mut s = Styles::uniform(text, Format::default());
        s.paragraphs[0].align = Align::Center;
        s.paragraphs[1].left = 480;
        s.chars[3].italic = true;
        let original = s.paragraphs.clone();
        let mut editor = Editor { text: text.into(), rich: Rich::new(s), ..Editor::default() };
        editor.rich.cursor = CCursorRange::two(CCursor::new(CharIndex(6)), CCursor::new(CharIndex(1)));
        editor.open_paragraph();
        let mut dialog = editor.para_dialog.take().expect("paragraph dialog");
        assert!(dialog.mixed);
        editor.apply_paragraph(&dialog);
        assert!(!editor.dirty);
        dialog.draft.line = 360;
        dialog.changed.line = true;
        editor.apply_paragraph(&dialog);
        let updated = &editor.rich.styles.get_mut().paragraphs;
        assert_eq!(updated[0], Para { line: 360, ..original[0] });
        assert_eq!(updated[1], Para { line: 360, ..original[1] });
        assert_eq!(updated[2], original[2]);
        assert!(editor.rich.restore(&mut editor.text, &mut editor.fmt, false));
        assert_eq!(editor.rich.styles.get_mut().paragraphs, original);
        assert!(editor.rich.styles.get_mut().chars[3].italic);
        assert!(editor.rich.restore(&mut editor.text, &mut editor.fmt, true));
        assert_eq!(editor.rich.styles.get_mut().paragraphs[1].line, 360);
    }

    #[test]
    fn split_and_merge_keep_the_paragraph_settings() {
        let mut text = String::from("éx");
        let typing = Format::default();
        let mut s = Styles::uniform(&text, typing);
        let style = Para { left: 360, first: -360, line: 480, ..Para::new(Align::Max) };
        s.paragraphs[0] = style;
        let rich = Rich::new(s);
        let mut b = Buffer { text: &mut text, styles: &rich.styles, typing, cursor: rich.cursor, original: None };
        b.insert_text("\n", CharIndex(1));
        assert_eq!(b.styles.borrow().paragraphs, [style, style]);
        b.delete_char_range(CharIndex(1)..CharIndex(2));
        assert_eq!(b.styles.borrow().paragraphs, [style]);
    }

    #[test]
    fn wrapped_lines_move_without_adding_text_or_losing_empty_paragraphs() {
        let ctx = egui::Context::default();
        classic::setup(&ctx);
        let text = "Uji paragraf panjang dengan café dan beberapa baris teks.\n\nAkhir";
        let typing = Format::default();
        let mut s = Styles::uniform(text, typing);
        ctx.run_ui(Default::default(), |ui| {
            s.paragraphs[0] = Para { left: 360, right: 180, first: 180, ..Para::new(Align::Min) };
            let normal = s.layout(ui, text, 180.0, 100, typing);
            assert!(normal.rows[0].pos.x > normal.rows[1].pos.x);
            s.paragraphs[0].first = -180;
            s.paragraphs[0].line = 480;
            s.paragraphs[0].before = 120;
            s.paragraphs[0].after = 240;
            let spaced = s.layout(ui, text, 180.0, 100, typing);
            let rows = &spaced.rows;
            assert!(rows[0].pos.x < rows[1].pos.x);
            assert!(rows[0].pos.y > normal.rows[0].pos.y);
            assert!(rows[1].pos.y - rows[0].pos.y > rows[0].row.size.y);
            let last = rows.iter().position(|r| r.ends_with_newline).expect("paragraph break");
            assert!(rows[last + 1].pos.y > rows[last].pos.y + rows[last].row.size.y * 2.0);
            assert!(rows[last + 1].ends_with_newline);
            assert_eq!(rows.iter().map(|r| r.char_count_including_newline().0).sum::<usize>(), text.chars().count());
            assert_eq!(spaced.text(), text);
        })
        .drop_without_applying_deltas();
    }
}
