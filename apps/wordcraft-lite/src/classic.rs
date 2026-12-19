use super::{Editor, LIMIT, icons};
use eframe::egui::{self, Align, Align2, Color32, Event, FontFamily, FontId, Key, Modifiers, RichText, Stroke, Ui, ViewportCommand, vec2};
use wordcraft_doc::{Block, CharProps, Document, Paragraph, props::Underline};

const FACE: Color32 = Color32::from_rgb(236, 233, 216);
const EDGE: Color32 = Color32::from_rgb(154, 153, 139);
const BLUE: Color32 = Color32::from_rgb(25, 64, 135);
const FONTS: [&str; 3] = ["DejaVu Serif", "DejaVu Sans", "DejaVu Sans Mono"];

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Format {
    family: usize,
    size: u16,
    bold: bool,
    italic: bool,
    underline: bool,
    align: Align,
}

impl Default for Format {
    fn default() -> Self {
        Self { family: 0, size: 12, bold: false, italic: false, underline: false, align: Align::Min }
    }
}

impl Format {
    pub(super) fn document(self, text: &str) -> Document {
        let props = CharProps {
            font: Some(FONTS[self.family].to_string()),
            size: Some(f32::from(self.size)),
            bold: Some(self.bold),
            italic: Some(self.italic),
            underline: Some(if self.underline { Underline::Single } else { Underline::None }),
            ..Default::default()
        };
        let mut doc = Document::new();
        doc.body = text
            .split('\n')
            .map(|line| {
                let mut p = Paragraph::with_text(line, props.clone());
                p.props.align = Some(match self.align {
                    Align::Min => wordcraft_doc::Align::Left,
                    Align::Center => wordcraft_doc::Align::Center,
                    Align::Max => wordcraft_doc::Align::Right,
                });
                std::sync::Arc::new(Block::Para(p))
            })
            .collect();
        doc
    }
}

pub(super) fn setup(ctx: &egui::Context) -> bool {
    let mut fonts = egui::FontDefinitions::default();
    let mut complete = true;
    for name in FONTS {
        for suffix in ["", "-Bold"] {
            let key = format!("{name}{suffix}");
            let stem = key.replace(' ', "");
            let path = format!("/usr/share/fonts/truetype/dejavu/{stem}.ttf");
            let mut names = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
            if let Ok(bytes) = std::fs::read(path) {
                fonts.font_data.insert(key.clone(), egui::FontData::from_owned(bytes).into());
                names.insert(0, key.clone());
            } else {
                complete = false;
            }
            fonts.families.insert(FontFamily::Name(key.into()), names);
        }
    }
    ctx.set_fonts(fonts);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(3.0, 3.0);
        s.spacing.button_padding = vec2(5.0, 2.0);
        s.visuals.panel_fill = FACE;
        s.visuals.menu_corner_radius = egui::CornerRadius::ZERO;
        s.visuals.override_text_color = Some(Color32::from_rgb(22, 26, 31));
        let w = &mut s.visuals.widgets;
        for item in [&mut w.inactive, &mut w.active, &mut w.hovered, &mut w.open, &mut w.noninteractive] {
            item.corner_radius = egui::CornerRadius::ZERO;
        }
        w.inactive.weak_bg_fill = FACE;
        w.hovered.weak_bg_fill = Color32::from_rgb(194, 215, 249);
        w.hovered.bg_stroke = Stroke::new(1.0, BLUE);
        s.visuals.selection.bg_fill = Color32::from_rgb(176, 201, 240);
    });
    complete
}

fn item(ui: &mut Ui, label: &str) -> bool {
    let clicked = ui.button(label).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

fn grip(ui: &mut Ui) {
    let (_, rect) = ui.allocate_space(vec2(6.0, 18.0));
    for i in 0..5 {
        let p = rect.min + vec2(2.0, 4.0 * i as f32);
        ui.painter().circle_filled(p + vec2(1.0, 1.0), 1.0, Color32::WHITE);
        ui.painter().circle_filled(p, 1.0, EDGE);
    }
}

fn command(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }
}

impl Editor {
    fn menus(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if item(ui, "New     Ctrl+N") {
                    self.replace(false);
                }
                if item(ui, "Open text...     Ctrl+O") {
                    self.file_action(true);
                }
                if item(ui, "Save copy...     Ctrl+S") {
                    self.file_action(false);
                }
                ui.separator();
                if item(ui, "Exit") {
                    self.quitting = true;
                }
            });
            ui.menu_button("Edit", |ui| {
                for (name, key) in [("Undo typing    Ctrl+Z", Key::Z), ("Redo typing    Ctrl+Y", Key::Y), ("Select all    Ctrl+A", Key::A)] {
                    if item(ui, name) {
                        self.action = Some(command(key));
                    }
                }
                ui.separator();
                if item(ui, "Cut") {
                    self.action = Some(Event::Cut);
                }
                if item(ui, "Copy") {
                    self.action = Some(Event::Copy);
                }
                if item(ui, "Paste") {
                    self.paste(ui);
                }
            });
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut self.ruler, "Ruler");
                ui.checkbox(&mut self.show_path, "File toolbar");
                ui.checkbox(&mut self.format_bar, "Formatting toolbar");
                if item(ui, "Reset zoom") {
                    self.zoom = 100;
                }
            });
            ui.menu_button("Insert", |ui| {
                for (name, value) in [("Separator", "\n---\n"), ("Bullet", "• "), ("Long dash", "—"), ("Degree sign", "°")] {
                    if item(ui, name) {
                        self.action = Some(Event::Text(value.to_owned()));
                    }
                }
            });
            ui.menu_button("Format", |ui| {
                ui.label("Whole draft");
                ui.checkbox(&mut self.fmt.bold, "Bold    Ctrl+B");
                ui.checkbox(&mut self.fmt.italic, "Italic    Ctrl+I");
                ui.checkbox(&mut self.fmt.underline, "Underline    Ctrl+U");
                if item(ui, "Reset formatting") {
                    self.fmt = Format::default();
                }
            });
            ui.menu_button("Tools", |ui| {
                if item(ui, "Word count") {
                    self.count = true;
                }
            });
            ui.menu_button("Table", |ui| {
                if item(ui, "Insert tab-separated text") {
                    self.grid = true;
                }
                ui.label("No table borders or merged cells.");
            });
            ui.menu_button("Window", |ui| {
                if item(ui, "Maximize") {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(true));
                }
                if item(ui, "Restore") {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(false));
                }
            });
            ui.menu_button("Help", |ui| {
                if item(ui, "Using WordCraft Lite") {
                    self.help = true;
                }
            });
        });
    }

    fn paste(&mut self, ui: &Ui) {
        self.focus = true;
        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
    }

    #[expect(clippy::disallowed_types, reason = "Lite links only eframe to stay small on ARMv6; its fixed-size lists avoid egui#5225")]
    fn standard(&mut self, ui: &mut Ui) {
        use icons::tool;
        ui.horizontal_wrapped(|ui| {
            grip(ui);
            if tool(ui, &icons::NEW, "New (Ctrl+N)", false) {
                self.replace(false);
            }
            if tool(ui, &icons::OPEN, "Open text (Ctrl+O)", false) {
                self.file_action(true);
            }
            if tool(ui, &icons::SAVE, "Save copy (Ctrl+S)", false) {
                self.file_action(false);
            }
            ui.separator();
            if tool(ui, &icons::CUT, "Cut", false) {
                self.action = Some(Event::Cut);
            }
            if tool(ui, &icons::COPY, "Copy", false) {
                self.action = Some(Event::Copy);
            }
            if tool(ui, &icons::PASTE, "Paste", false) {
                self.paste(ui);
            }
            ui.separator();
            if tool(ui, &icons::UNDO, "Undo typing", false) {
                self.action = Some(command(Key::Z));
            }
            if tool(ui, &icons::UNDO, "Redo typing", true) {
                self.action = Some(command(Key::Y));
            }
            ui.separator();
            if tool(ui, &icons::TABLE, "Tab-separated grid", false) {
                self.grid = true;
            }
            if tool(ui, &icons::COUNT, "Word count", false) {
                self.count = true;
            }
            ui.separator();
            egui::ComboBox::from_id_salt("zoom").width(66.0).selected_text(format!("{}%", self.zoom)).show_ui(ui, |ui| {
                for z in [75, 90, 100, 110, 125, 150, 200] {
                    ui.selectable_value(&mut self.zoom, z, format!("{z}%"));
                }
            });
            ui.separator();
            ui.label(RichText::new("Draft   |   Text import").color(BLUE));
        });
    }

    #[expect(clippy::disallowed_types, reason = "Lite links only eframe to stay small on ARMv6; its fixed-size lists avoid egui#5225")]
    fn format_controls(&mut self, ui: &mut Ui) {
        let f = &mut self.fmt;
        ui.horizontal_wrapped(|ui| {
            grip(ui);
            ui.label("Whole draft");
            egui::ComboBox::from_id_salt("family").width(132.0).selected_text(FONTS[f.family]).show_ui(ui, |ui| {
                for (i, name) in FONTS.iter().enumerate() {
                    ui.selectable_value(&mut f.family, i, *name);
                }
            });
            egui::ComboBox::from_id_salt("size").width(48.0).selected_text(f.size.to_string()).show_ui(ui, |ui| {
                for size in [8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 28, 36, 48] {
                    ui.selectable_value(&mut f.size, size, size.to_string());
                }
            });
            ui.separator();
            ui.toggle_value(&mut f.bold, RichText::new("B").strong()).on_hover_text("Bold (Ctrl+B)");
            ui.toggle_value(&mut f.italic, RichText::new("I").italics()).on_hover_text("Italic (Ctrl+I)");
            ui.toggle_value(&mut f.underline, RichText::new("U").underline()).on_hover_text("Underline (Ctrl+U)");
            ui.separator();
            for (value, label) in [(Align::Min, "Left"), (Align::Center, "Center"), (Align::Max, "Right")] {
                ui.selectable_value(&mut f.align, value, label);
            }
        });
    }

    pub(super) fn toolbar(&mut self, ui: &mut Ui) {
        if !self.path_focus && !self.show_path {
            if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::B)) {
                self.fmt.bold ^= true;
            }
            if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::I)) {
                self.fmt.italic ^= true;
            }
            if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::U)) {
                self.fmt.underline ^= true;
            }
        }
        self.menus(ui);
        ui.separator();
        self.standard(ui);
        if self.format_bar {
            ui.separator();
            self.format_controls(ui);
        }
        if self.show_path {
            ui.horizontal(|ui| {
                ui.label("File");
                let path = ui.add(
                    egui::TextEdit::singleline(&mut self.path)
                        .hint_text("Type a .txt or .docx path")
                        .desired_width((ui.available_width() - 150.0).max(80.0)),
                );
                if self.path_focus {
                    path.request_focus();
                    self.path_focus = false;
                }
                if ui.button("Open text").clicked() {
                    self.replace(true);
                }
                if ui.button("Save copy").clicked() {
                    self.save();
                }
            });
        }
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if self.grid {
            let mut insert = false;
            egui::Window::new("Tab-separated text").open(&mut self.grid).show(ctx, |ui| {
                ui.label("Insert numbered column headings and empty rows as plain text.");
                ui.add(egui::Slider::new(&mut self.cols, 2..=8).text("Columns"));
                ui.add(egui::Slider::new(&mut self.rows, 1..=20).text("Rows"));
                insert = ui.button("Insert text").clicked();
            });
            if insert {
                let mut s = (1..=self.cols).map(|i| format!("Column {i}")).collect::<Vec<_>>().join("\t");
                s.push_str(&format!("\n{}", "\t".repeat(self.cols - 1)).repeat(self.rows));
                if s.chars().count() + self.text.chars().count() <= LIMIT {
                    self.action = Some(Event::Text(s));
                    ctx.request_repaint();
                } else {
                    self.status = "Grid exceeds the draft limit".into();
                }
                self.grid = false;
            }
        }
        if self.count {
            egui::Window::new("Word count").open(&mut self.count).show(ctx, |ui| {
                ui.label(format!("Words (whitespace separated)   {}", self.text.split_whitespace().count()));
                ui.label(format!("Characters   {}", self.text.chars().count()));
                ui.label(format!("Paragraphs   {}", self.text.split('\n').count()));
            });
        }
        if self.help {
            egui::Window::new("WordCraft Lite").open(&mut self.help).show(ctx, |ui| {
                ui.label("Ctrl+L     Enter a file path");
                ui.label("Ctrl+O     Import text only from TXT or DOCX");
                ui.label("Ctrl+S     Save a new copy without overwriting");
                ui.label("Formatting applies to the whole draft and saves only in DOCX.");
                ui.label("Ruler ticks show approximate screen units, not print dimensions.");
            });
        }
    }

    pub(super) fn paper(&mut self, ui: &mut Ui) {
        let width = (ui.available_width() - 30.0).clamp(180.0, 680.0);
        let inset = ((ui.available_width() - width) * 0.5).max(0.0);
        let margin = 38.0;
        if self.ruler {
            let (_, strip) = ui.allocate_space(vec2(ui.available_width(), 21.0));
            let origin = strip.min + vec2(inset, 0.0);
            let p = ui.painter();
            p.rect_filled(egui::Rect::from_min_size(origin, vec2(width, 19.0)), 0, FACE);
            let usable = width - 2.0 * margin;
            let start = origin + vec2(margin, 0.0);
            p.rect_filled(egui::Rect::from_min_size(start, vec2(usable, 19.0)), 0, Color32::WHITE);
            for n in 0..=(usable / 9.0) as i32 {
                let a = start + vec2(n as f32 * 9.0, 0.0);
                if n % 4 == 0 {
                    p.text(a + vec2(0.0, 9.0), Align2::CENTER_CENTER, (n / 4).to_string(), FontId::proportional(11.0), Color32::BLACK);
                } else {
                    p.line_segment([a + vec2(0.0, 7.0), a + vec2(0.0, if n % 2 == 0 { 14.0 } else { 11.0 })], Stroke::new(1.0, EDGE));
                }
            }
        }
        ui.add_space(6.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(inset);
                egui::Frame::NONE.fill(Color32::WHITE).inner_margin(38).show(ui, |ui| {
                    ui.set_width(width - margin * 2.0);
                    ui.set_min_height(width * 1.4 - 2.0 * margin);
                    self.body(ui);
                });
            });
        });
    }

    fn body(&mut self, ui: &mut Ui) {
        let id = egui::Id::unique(("body", self.revision));
        if self.focus || self.action.is_some() {
            ui.ctx().memory_mut(|m| m.request_focus(id));
            self.focus = false;
        }
        if let Some(event) = self.action.take() {
            ui.ctx().input_mut(|i| i.events.push(event));
        }
        let f = self.fmt;
        let name = format!("{}{}", FONTS[f.family], if f.bold { "-Bold" } else { "" });
        let font = FontId::new(f32::from(f.size) * self.zoom as f32 / 75.0, FontFamily::Name(name.into()));
        let mut layout = |ui: &Ui, text: &dyn egui::TextBuffer, width: f32| {
            let mut style = egui::TextFormat::simple(font.clone(), Color32::BLACK);
            style.italics = f.italic;
            if f.underline {
                style.underline = Stroke::new(1.0, Color32::BLACK);
            }
            let mut job = egui::text::LayoutJob::simple_format(text.as_str().to_owned(), style);
            job.wrap.max_width = width;
            job.halign = f.align;
            job.keep_trailing_whitespace = true;
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let mut alignment = Align2::LEFT_TOP;
        alignment.set_x(f.align);
        let response = ui.add(
            egui::TextEdit::multiline(&mut self.text)
                .id(id)
                .font(font.clone())
                .align(alignment)
                .layouter(&mut layout)
                .desired_width(f32::INFINITY)
                .desired_rows(36)
                .char_limit(LIMIT)
                .frame(egui::Frame::NONE),
        );
        if response.changed() {
            self.dirty = true;
            self.status = "Editing".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Align, Format};
    #[test]
    fn formatted_paragraphs_reopen() -> crate::Result<()> {
        let f = Format { bold: true, italic: true, underline: true, size: 14, align: Align::Center, ..Default::default() };
        let bytes = wordcraft_docx::write(&f.document("First\nSecond"))?;
        let doc = wordcraft_docx::read(&bytes)?;
        assert_eq!(doc.body.len(), 2);
        for block in &doc.body {
            let p = block.as_para().ok_or("expected paragraph")?;
            let r = &p.runs[0].props;
            assert_eq!((r.bold, r.italic, r.size), (Some(true), Some(true), Some(14.0)));
            assert_eq!(r.underline, Some(wordcraft_doc::props::Underline::Single));
            assert_eq!(p.props.align, Some(wordcraft_doc::Align::Center));
        }
        Ok(())
    }
}
