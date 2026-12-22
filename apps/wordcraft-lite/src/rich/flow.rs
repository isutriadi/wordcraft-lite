//! Reflow at paragraph-specific widths without changing the text or cursor indices.
use super::{Format, Styles};
use eframe::egui::epaint::text::FontsView;
use eframe::egui::text::{Galley, LayoutJob};
use eframe::egui::{self, Align, Color32, Ui};
use std::sync::Arc;

struct Layout {
    zoom: u16,
    typing: Format,
}

impl Layout {
    fn job(&self, text: &str, chars: &[Format], width: f32) -> LayoutJob {
        let Self { zoom, typing } = *self;
        let mut job = LayoutJob::default();
        job.wrap.max_width = width;
        job.keep_trailing_whitespace = true;
        let mut bytes = text.char_indices();
        let mut start = 0;
        for chunk in chars.chunk_by(|a, b| a == b) {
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
        job
    }

    fn wrap(&self, fonts: &mut FontsView<'_>, text: &str, chars: &[Format], width: f32, first: f32) -> Arc<Galley> {
        let mut part = fonts.layout_job(self.job(text, chars, width - first));
        if first != 0.0 && part.rows.len() > 1 {
            // Keep the first row, then use the normal column width for all continuation rows.
            let count = part.rows[0].row.glyphs.len();
            if let Some((at, _)) = text.char_indices().nth(count) {
                let rest = fonts.layout_job(self.job(&text[at..], &chars[count..], width));
                let g = Arc::make_mut(&mut part);
                g.rows.truncate(1);
                g.rows.extend(rest.rows.iter().cloned());
                g.num_vertices = g.rows.iter().map(|r| r.row.visuals.mesh.vertices.len()).sum();
                g.num_indices = g.rows.iter().map(|r| r.row.visuals.mesh.indices.len()).sum();
            }
        }
        part
    }
}

impl Styles {
    pub(super) fn layout(&self, ui: &Ui, text: &str, width: f32, zoom: u16, typing: Format) -> Arc<Galley> {
        let flow = Layout { zoom, typing };
        let job = flow.job(text, &self.chars, width);
        let scale = f32::from(zoom) / 1500.0;
        let ppp = ui.pixels_per_point();
        let mut galley = ui.fonts_mut(|fonts| {
            if !width.is_finite() || !self.paragraphs.iter().any(|p| p.indented()) {
                return fonts.layout_job(job);
            }
            let mut parts = Vec::with_capacity(self.paragraphs.len());
            let mut offset = 0;
            for (line, p) in text.split('\n').zip(&self.paragraphs) {
                let end = offset + line.chars().count();
                let (left, right, first) = p.margins(width, scale);
                parts.push(flow.wrap(fonts, line, &self.chars[offset..end], width - left - right, first));
                offset = end + 1;
            }
            Arc::new(Galley::concat(Arc::new(job), &parts, ppp))
        });
        if width.is_finite() && self.paragraphs.iter().any(|p| *p != super::Para::new(Align::Min)) {
            self.position_rows(Arc::make_mut(&mut galley), width, scale);
        }
        galley
    }

    fn position_rows(&self, g: &mut Galley, width: f32, scale: f32) {
        let mut index = 0;
        let mut first_row = true;
        let mut y = 0.0;
        let mut after = 0;
        g.mesh_bounds = egui::Rect::NOTHING;
        for row in &mut g.rows {
            let Some(p) = self.paragraphs.get(index) else { break };
            let (left, right, first) = p.margins(width, scale);
            let start = left + if first_row { first } else { 0.0 };
            let spare = (width - start - right - row.row.size.x).max(0.0);
            if first_row {
                y += scale * f32::from(p.before.max(after));
            }
            row.pos.x = start + spare * p.align.to_factor();
            row.pos.y = y;
            g.mesh_bounds |= row.row.visuals.mesh_bounds.translate(row.pos.to_vec2());
            y += row.row.size.y * f32::from(p.line) / 240.0;
            after = p.after;
            first_row = row.ends_with_newline;
            if first_row {
                index += 1;
            }
        }
        g.rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, y + scale * f32::from(after)));
    }
}
