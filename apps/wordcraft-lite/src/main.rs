//! Small X11 draft editor. Rich documents are only ever imported as text.
use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use eframe::egui::{self, Color32, Key, Modifiers, ViewportCommand};
use wordcraft_doc::{Document, StoryRef};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIMIT: usize = 64 * 1024;
const TITLE: &str = "WordCraft Lite";

fn is_docx(path: &Path) -> Result<bool> {
    match path.extension().and_then(|s| s.to_str()) {
        Some(s) if s.eq_ignore_ascii_case("docx") => Ok(true),
        Some(s) if s.eq_ignore_ascii_case("txt") => Ok(false),
        _ => Err("Use a .txt or .docx filename".into()),
    }
}

fn read_draft(path: &Path) -> Result<String> {
    let docx = is_docx(path)?;
    let max = if docx { 2 * 1024 * 1024 } else { LIMIT * 4 };
    let mut bytes = Vec::new();
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err("Select a regular file".into());
    }
    file.take(max as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > max {
        return Err("Input exceeds the draft size limit".into());
    }
    let text = if docx {
        wordcraft_docx::read(&bytes)?.plain_text(StoryRef::Body)
    } else {
        String::from_utf8(bytes)?.replace("\r\n", "\n")
    };
    if text.chars().count() > LIMIT {
        return Err("Draft exceeds 65,536 characters".into());
    }
    Ok(text)
}

fn write_copy(path: &Path, text: &str) -> Result<()> {
    let package;
    let bytes = if is_docx(path)? {
        package = wordcraft_docx::write(&Document::from_text(text))?;
        if wordcraft_docx::read(&package)?.plain_text(StoryRef::Body) != text {
            return Err("DOCX conversion changed the text. Save as TXT instead.".into());
        }
        package.as_slice()
    } else {
        text.as_bytes()
    };
    let mut file = File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

struct Editor {
    text: String,
    path: String,
    status: String,
    dirty: bool,
    font: f32,
    revision: u64,
    focus: bool,
    quitting: bool,
    show_path: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            text: String::new(),
            path: String::new(),
            status: "Ready".into(),
            dirty: false,
            font: 17.0,
            revision: 0,
            focus: true,
            quitting: false,
            show_path: true,
        }
    }
}

impl Editor {
    fn replace(&mut self, open: bool) {
        if self.dirty {
            self.status = "Save a copy before replacing this draft.".into();
            return;
        }
        let path = Path::new(&self.path);
        let result = if open { read_draft(path) } else { Ok(String::new()) };
        match result {
            Ok(text) => {
                self.status = if open { "Imported text only. Use a new name to save." } else { "New draft" }.into();
                self.text = text;
                self.path.clear();
                self.revision += 1;
                self.focus = true;
            }
            Err(e) => self.status = format!("Open failed: {e}"),
        }
    }

    fn save(&mut self) {
        self.show_path = true;
        match write_copy(Path::new(&self.path), &self.text) {
            Ok(()) => {
                self.dirty = false;
                self.status = "Copy saved. Next save requires another filename.".into();
            }
            Err(e) => self.status = format!("Save failed: {e}"),
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New   Ctrl+N").clicked() {
                    self.replace(false);
                    ui.close();
                }
                if ui.button("Import text from path   Ctrl+O").clicked() {
                    self.replace(true);
                    ui.close();
                }
                if ui.button("Save a copy   Ctrl+S").clicked() {
                    self.save();
                    ui.close();
                }
                if ui.button("Exit").clicked() {
                    self.quitting = true;
                    ui.close();
                }
            });
            ui.menu_button("Insert", |ui| {
                if ui.button("Append a separator").clicked() && self.text.chars().count() + 5 <= LIMIT {
                    self.text.push_str("\n---\n");
                    self.dirty = true;
                    ui.close();
                }
            });
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut self.show_path, "File toolbar");
                if ui.button("Reset text size").clicked() {
                    self.font = 17.0;
                    ui.close();
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("New").clicked() {
                self.replace(false);
            }
            if ui.button("Open text").clicked() {
                self.replace(true);
            }
            if ui.button("Save copy").clicked() {
                self.save();
            }
            ui.separator();
            if ui.button("A-").clicked() {
                self.font = (self.font - 2.0).max(11.0);
            }
            if ui.button("A+").clicked() {
                self.font = (self.font + 2.0).min(33.0);
            }
            ui.label("Draft view   |   Text only, no document formatting");
        });
        if self.show_path {
            ui.horizontal(|ui| {
                ui.label("File");
                let path = ui.add(egui::TextEdit::singleline(&mut self.path).hint_text("Path to a .txt or .docx file").desired_width(f32::INFINITY));
                if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::L)) {
                    path.request_focus();
                }
            });
        }
    }
}

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.quitting = true;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::S)) {
            self.save();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::O)) {
            self.replace(true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::N)) {
            self.replace(false);
        }
        egui::Panel::top("tools").show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(if self.dirty { "Modified" } else { "Draft" });
                ui.separator();
                ui.label(format!("{} / {LIMIT}", self.text.chars().count()));
                ui.separator();
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_gray(128)).inner_margin(12)).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::NONE.fill(Color32::WHITE).inner_margin(22).show(ui, |ui| {
                    let response = ui.add(egui::TextEdit::multiline(&mut self.text)
                        .id_salt(("draft", self.revision))
                        .font(egui::FontId::proportional(self.font))
                        .desired_width(f32::INFINITY).desired_rows(24).char_limit(LIMIT).frame(egui::Frame::NONE));
                    if self.focus {
                        response.request_focus();
                        self.focus = false;
                    }
                    if response.changed() {
                        self.dirty = true;
                        self.status = "Editing".into();
                    }
                });
            });
        });
        if self.quitting && !self.dirty {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if self.quitting {
            egui::Window::new("Unsaved draft").collapsible(false).show(&ctx, |ui| {
                ui.label("Close without saving changes?");
                if ui.button("Keep editing").clicked() {
                    self.quitting = false;
                }
                if ui.button("Discard and close").clicked() {
                    self.dirty = false;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            });
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default().with_inner_size([780.0, 540.0]),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| {
        cc.egui_ctx.set_theme(egui::Theme::Light);
        Ok(Box::new(Editor::default()))
    }))
}

#[cfg(test)]
mod tests {
    use super::{Editor, Result, read_draft, write_copy};

    #[test]
    fn preserve_draft_and_original() -> Result<()> {
        let path = std::env::temp_dir().join(format!("wc-lite-{}.docx", std::process::id()));
        let text = "Surat uji & café\n\nLampiran";
        write_copy(&path, text)?;
        assert!(write_copy(&path, "Replacement").is_err());
        assert_eq!(read_draft(&path)?, text);
        let mut editor = Editor { dirty: true, text: "Unsaved".into(), path: path.display().to_string(), ..Editor::default() };
        editor.replace(true);
        assert_eq!(editor.text, "Unsaved");
        std::fs::remove_file(path)?;
        Ok(())
    }
}
