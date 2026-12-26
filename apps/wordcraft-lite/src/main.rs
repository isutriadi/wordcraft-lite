//! Small X11 draft editor with a deliberately limited DOCX import and save-copy path.
use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use eframe::egui::{self, Color32, Key, Modifiers, ViewportCommand};
use wordcraft_doc::StoryRef;

mod classic;
mod desk;
mod direct;
mod icons;
mod keys;
mod lang;
mod picker;
mod rich;
mod window_icon;
use classic::Format;
use rich::{Fields, Rich, Styles};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIMIT: usize = 64 * 1024;
const BASIC_IMPORT: &str = "Basic styles only. Layout and objects are omitted.";
const TITLE: &str = "Ruztpi WordCraft";

fn is_docx(path: &Path) -> Result<bool> {
    match path.extension().and_then(|s| s.to_str()) {
        Some(s) if s.eq_ignore_ascii_case("docx") => Ok(true),
        Some(s) if s.eq_ignore_ascii_case("txt") => Ok(false),
        _ => Err("Use a .txt or .docx filename".into()),
    }
}

fn read_draft(path: &Path) -> Result<(String, Styles, &'static str)> {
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
    let (text, document) = if docx {
        let doc = wordcraft_docx::read(&bytes)?;
        (doc.plain_text(StoryRef::Body), Some(doc))
    } else {
        (String::from_utf8(bytes)?.replace("\r\n", "\n"), None)
    };
    if text.chars().count() > LIMIT {
        return Err("Draft exceeds 65,536 characters".into());
    }
    if let Some(doc) = document {
        if let Some(styles) = Styles::import(&doc, &text) {
            return Ok((text, styles, BASIC_IMPORT));
        }
        let plain = Styles::uniform(&text, Format::default());
        return Ok((text, plain, "Text only. Tables, graphics and styles are omitted."));
    }
    let plain = Styles::uniform(&text, Format::default());
    Ok((text, plain, "Text imported"))
}

fn write_copy(path: &Path, text: &str, styles: &Styles) -> Result<()> {
    let package;
    let bytes = if is_docx(path)? {
        package = wordcraft_docx::write(&styles.document(text))?;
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
    rich: Rich,
    fields: Fields,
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
    directory: Option<std::path::PathBuf>,
    picker: Option<picker::Picker>,
    para_dialog: Option<rich::paragraph::ParagraphDialog>,
    search: rich::search::Search,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            text: String::new(),
            path: String::new(),
            status: "Ready".into(),
            dirty: false,
            fmt: Format::default(),
            rich: Rich::default(),
            fields: Fields::default(),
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
            directory: None,
            picker: None,
            para_dialog: None,
            search: rich::search::Search::default(),
        }
    }
}

impl Editor {
    fn replace(&mut self, open: bool) -> bool {
        if self.dirty {
            self.status = "Save a copy before replacing this draft.".into();
            return false;
        }
        let path = Path::new(&self.path);
        let result = if open { read_draft(path) } else { Ok((String::new(), Styles::default(), "New draft")) };
        match result {
            Ok((text, styles, status)) => {
                self.status = status.into();
                self.fmt = styles.current(&text, 0..0);
                self.rich = Rich::new(styles);
                self.search = rich::search::Search::default();
                self.fields = Fields::default();
                self.text = text;
                if open {
                    self.directory = path.parent().map(Path::to_path_buf);
                }
                self.path.clear();
                self.show_path = false;
                self.revision += 1;
                self.focus = true;
                true
            }
            Err(e) => {
                self.status = format!("Open failed: {e}");
                false
            }
        }
    }

    fn save(&mut self) -> bool {
        match write_copy(Path::new(&self.path), &self.text, &self.rich.styles.borrow()) {
            Ok(()) => {
                self.dirty = false;
                self.status = if is_docx(Path::new(&self.path)).unwrap_or(false) {
                    "DOCX copy saved".into()
                } else {
                    "TXT copy saved without formatting".into()
                };
                self.directory = Path::new(&self.path).parent().map(Path::to_path_buf);
                self.path.clear();
                self.show_path = false;
                self.focus = true;
                true
            }
            Err(e) => {
                self.status = format!("Save failed: {e}");
                false
            }
        }
    }

    fn file_action(&mut self, open: bool) {
        if open && self.dirty {
            self.status = "Save a copy before replacing this draft.".into();
        } else if !self.show_path || self.path.is_empty() {
            let dir = self.directory.clone().filter(|p| p.is_dir()).unwrap_or_else(picker::home);
            self.picker = Some(picker::Picker::new(open, dir));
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
            self.picker = None;
            self.para_dialog = None;
            self.quitting = true;
        }
        if self.picker.is_none() && self.para_dialog.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::P)) {
            self.open_paragraph();
        }
        if self.picker.is_none() && self.para_dialog.is_none() {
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
        }
        let before = self.fmt;
        let revision = self.revision;
        egui::Panel::top("tools").show(ui, |ui| {
            self.toolbar(ui);
            if (before != self.fmt || self.fields.any()) && revision == self.revision {
                self.commit_format(before);
            }
            if self.para_dialog.is_none() {
                self.search_bar(ui);
            }
        });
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
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(122, 128, 137)).inner_margin(6)).show(ui, |ui| self.paper(ui));
        if self.picker.is_some() {
            self.show_picker(&ctx);
        } else if self.para_dialog.is_some() {
            self.paragraph_dialog(&ctx);
        } else {
            self.dialogs(&ctx);
        }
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

fn main() -> Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-runtime")) {
        let libc = if cfg!(target_env = "musl") { "musl" } else { "gnu" };
        println!("{TITLE}: {} / {libc} (executable loaded, X11 and OpenGL not tested)", std::env::consts::ARCH);
        return Ok(());
    }
    let mut args = std::env::args_os().skip(1).peekable();
    match args.peek().and_then(|a| a.to_str()) {
        Some("--direct") => return direct::run(),
        Some("--classic") => {}
        Some("--page") => return desk::run(args.skip(1).map(Into::into).collect()),
        _ => return desk::run(args.map(Into::into).collect()),
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default().with_inner_size([780.0, 540.0]).with_icon(window_icon::classic()),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Light);
            let mut editor = Editor::default();
            if !classic::setup(&cc.egui_ctx) {
                editor.status = "Font preview limited. Install fonts-dejavu-core.".into();
            }
            Ok(Box::new(editor))
        }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Editor, Result, read_draft, write_copy};

    #[test]
    fn preserve_draft_and_original() -> Result<()> {
        let path = std::env::temp_dir().join(format!("wc-lite-{}.docx", std::process::id()));
        let text = "Surat uji & café\n\nLampiran";
        let styles = super::Styles::uniform(text, Default::default());
        write_copy(&path, text, &styles)?;
        assert!(write_copy(&path, "Replacement", &super::Styles::uniform("Replacement", Default::default())).is_err());
        assert_eq!(read_draft(&path)?.0, text);
        let mut editor = Editor { dirty: true, text: "Unsaved".into(), path: path.display().to_string(), ..Editor::default() };
        editor.replace(true);
        assert_eq!(editor.text, "Unsaved");
        std::fs::remove_file(path)?;
        Ok(())
    }
}
