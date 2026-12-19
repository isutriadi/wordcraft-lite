//! Small X11 draft editor. Rich documents are only ever imported as text.
use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use eframe::egui::{self, Color32, Key, Modifiers, ViewportCommand};
use wordcraft_doc::StoryRef;

mod classic;
mod icons;
use classic::Format;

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

fn write_copy(path: &Path, text: &str, fmt: Format) -> Result<()> {
    let package;
    let bytes = if is_docx(path)? {
        package = wordcraft_docx::write(&fmt.document(text))?;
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
    fmt: Format,
    ruler: bool,
    format_bar: bool,
    zoom: u16,
    count: bool,
    help: bool,
    grid: bool,
    cols: usize,
    rows: usize,
    path_focus: bool,
    action: Option<egui::Event>,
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
            fmt: Format::default(),
            ruler: true,
            format_bar: true,
            zoom: 100,
            count: false,
            help: false,
            grid: false,
            cols: 3,
            rows: 2,
            path_focus: false,
            action: None,
            revision: 0,
            focus: true,
            quitting: false,
            show_path: false,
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
                self.fmt = Format::default();
                self.path.clear();
                self.revision += 1;
                self.focus = true;
            }
            Err(e) => self.status = format!("Open failed: {e}"),
        }
    }

    fn save(&mut self) {
        match write_copy(Path::new(&self.path), &self.text, self.fmt) {
            Ok(()) => {
                self.dirty = false;
                self.status = if is_docx(Path::new(&self.path)).unwrap_or(false) {
                    "DOCX copy saved".into()
                } else {
                    "TXT copy saved without formatting".into()
                };
                self.path.clear();
                self.show_path = false;
                self.focus = true;
            }
            Err(e) => self.status = format!("Save failed: {e}"),
        }
    }

    fn file_action(&mut self, open: bool) {
        if !self.show_path || self.path.is_empty() {
            self.path_focus = true;
            self.show_path = true;
            self.status = if open { "Enter a path to import text" } else { "Enter a new filename" }.into();
        } else if open {
            self.replace(true);
        } else {
            self.save();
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
            self.file_action(false);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::O)) {
            self.file_action(true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::N)) {
            self.replace(false);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::L)) {
            self.show_path = true;
            self.path_focus = true;
        }
        let before = self.fmt;
        let revision = self.revision;
        if !self.path_focus && !self.show_path {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::B)) { self.fmt.bold ^= true; }
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::I)) { self.fmt.italic ^= true; }
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::U)) { self.fmt.underline ^= true; }
        }
        egui::Panel::top("tools").show(ui, |ui| self.toolbar(ui));
        if before != self.fmt && revision == self.revision {
            self.dirty = true;
            self.status = "Whole draft formatted".into();
        }
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(if self.dirty { "Modified" } else { "Draft" });
                ui.separator();
                ui.label(format!("{} words", self.text.split_whitespace().count()));
                ui.separator();
                ui.label(format!("{} / {LIMIT}", self.text.chars().count()));
                ui.separator();
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(122, 128, 137)).inner_margin(6))
            .show(ui, |ui| self.paper(ui));
        self.dialogs(&ctx);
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
        let mut editor = Editor::default();
        if !classic::setup(&cc.egui_ctx) {
            editor.status = "Font preview limited. Install fonts-dejavu-core.".into();
        }
        Ok(Box::new(editor))
    }))
}

#[cfg(test)]
mod tests {
    use super::{Editor, Result, read_draft, write_copy};

    #[test]
    fn preserve_draft_and_original() -> Result<()> {
        let path = std::env::temp_dir().join(format!("wc-lite-{}.docx", std::process::id()));
        let text = "Surat uji & café\n\nLampiran";
        write_copy(&path, text, Default::default())?;
        assert!(write_copy(&path, "Replacement", Default::default()).is_err());
        assert_eq!(read_draft(&path)?, text);
        let mut editor = Editor { dirty: true, text: "Unsaved".into(), path: path.display().to_string(), ..Editor::default() };
        editor.replace(true);
        assert_eq!(editor.text, "Unsaved");
        std::fs::remove_file(path)?;
        Ok(())
    }
}
