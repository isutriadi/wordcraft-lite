//! Modal file picker for the Lite editor. No native toolkit or thumbnail cache.
use super::{Editor, Result, icons, is_docx};
use eframe::egui::{self, Color32, Key, Modifiers, RichText, Stroke, Ui, vec2};
use std::path::{Path, PathBuf};

const MAX_ROWS: usize = 1024;
const BLUE: Color32 = Color32::from_rgb(26, 64, 132);
const FACE: Color32 = Color32::from_rgb(236, 233, 216);

struct Entry {
    name: String,
    folder: bool,
}

pub(super) struct Picker {
    open: bool,
    dir: PathBuf,
    name: String,
    rows: Vec<Entry>,
    filter: Option<bool>,
    selected: Option<usize>,
    focus: bool,
    scroll: Option<f32>,
    limited: bool,
    error: String,
}

pub(super) fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_dir()).unwrap_or_else(|| PathBuf::from("."))
}

fn listing(dir: &Path, filter: Option<bool>) -> Result<(Vec<Entry>, bool)> {
    let mut rows = Vec::new();
    let mut limited = false;
    for item in dir.read_dir()? {
        let entry = item?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        if name.starts_with('.') {
            continue;
        }
        let kind = entry.file_type()?;
        let folder = kind.is_dir();
        if !folder {
            let Ok(docx) = is_docx(Path::new(&name)) else { continue };
            if !kind.is_file() || filter.is_some_and(|f| f != docx) {
                continue;
            }
        }
        if rows.len() == MAX_ROWS {
            limited = true;
            break;
        }
        rows.push(Entry { name, folder });
    }
    rows.sort_unstable_by(|a, b| b.folder.cmp(&a.folder).then_with(|| a.name.cmp(&b.name)));
    Ok((rows, limited))
}

impl Picker {
    pub(super) fn new(open: bool, dir: PathBuf) -> Self {
        let mut picker = Self {
            open,
            dir: PathBuf::new(),
            name: String::new(),
            rows: Vec::new(),
            filter: if open { None } else { Some(true) },
            selected: None,
            focus: true,
            scroll: None,
            limited: false,
            error: String::new(),
        };
        picker.visit(dir);
        picker
    }

    fn visit(&mut self, path: PathBuf) {
        let result = path.canonicalize().map_err(Into::into).and_then(|dir| listing(&dir, self.filter).map(|list| (dir, list)));
        match result {
            Ok((dir, (rows, limited))) => {
                self.dir = dir;
                self.rows = rows;
                self.limited = limited;
                self.selected = None;
                self.scroll = Some(0.0);
                self.name.clear();
                self.error.clear();
            }
            Err(e) => self.error = format!("Cannot read folder: {e}"),
        }
        self.focus = true;
    }

    fn choose_type(&mut self, filter: Option<bool>) {
        let mut name = std::mem::take(&mut self.name);
        if !self.open
            && let Some(docx) = filter
            && is_docx(Path::new(&name)).is_ok()
        {
            let path = Path::new(&name).with_extension(if docx { "docx" } else { "txt" });
            name = path.display().to_string();
        }
        self.filter = filter;
        self.visit(self.dir.clone());
        self.name = name;
    }

    fn target(&self) -> Result<PathBuf> {
        if self.name.trim().is_empty() {
            return Err("Enter a file name or select a folder.".into());
        }
        let mut path = self.dir.join(&self.name);
        if path.is_dir() {
            return Ok(path);
        }
        if !self.open && path.extension().is_none() {
            path.set_extension(if self.filter == Some(false) { "txt" } else { "docx" });
        }
        let docx = is_docx(&path)?;
        if self.open && !path.is_file() {
            return Err("Select an existing file.".into());
        }
        if !self.open && self.filter != Some(docx) {
            return Err("Choose the file type matching the extension.".into());
        }
        if !self.open && path.try_exists()? {
            return Err("File already exists. Enter a new name.".into());
        }
        Ok(path)
    }

    fn select(&mut self, index: usize) {
        if let Some(entry) = self.rows.get(index) {
            self.selected = Some(index);
            self.name.clone_from(&entry.name);
            self.error.clear();
            self.focus = true;
        }
    }

    fn location(&mut self, ui: &mut Ui) {
        let up = ui.ctx().input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowUp));
        ui.horizontal(|ui| {
            ui.label(if self.open { "Look in" } else { "Save in" });
            if ui.button("Up").on_hover_text("Parent folder (Alt+Up)").clicked() || up {
                self.visit(self.dir.join(".."));
            }
            if ui.button("Home").clicked() {
                self.visit(home());
            }
            if ui.button("Refresh").clicked() {
                self.visit(self.dir.clone());
            }
            let path = self.dir.display().to_string();
            ui.add(egui::Label::new(path.as_str()).truncate()).on_hover_text(path);
        });
    }

    fn list(&mut self, ui: &mut Ui) -> bool {
        let height = (ui.ctx().content_rect().height() - 194.0).clamp(62.0, 212.0);
        let mut activate = false;
        let mut scroll = egui::ScrollArea::vertical().max_height(height).auto_shrink([false, false]);
        if let Some(y) = self.scroll.take() {
            scroll = scroll.vertical_scroll_offset(y);
        }
        scroll.show_rows(ui, 20.0, self.rows.len(), |ui, range| {
            for index in range {
                let entry = &self.rows[index];
                let folder = entry.folder;
                let name = &entry.name;
                let label = if folder { format!("{name}/") } else { name.clone() };
                let button = egui::Button::selectable(self.selected == Some(index), label).truncate();
                let response = ui.horizontal(|ui| {
                    let (_, rect) = ui.allocate_space(vec2(18.0, 20.0));
                    icons::draw(ui, if folder { &icons::OPEN } else { &icons::NEW }, rect, false);
                    ui.add_sized([ui.available_width(), 20.0], button)
                });
                let row = response.inner.on_hover_text(name);
                if row.clicked() || row.double_clicked() {
                    self.select(index);
                    activate = row.double_clicked();
                }
            }
        });
        activate
    }

    fn keys(&mut self, ui: &Ui, field: egui::Id) -> bool {
        if ui.ctx().input_mut(|i| i.consume_key(Modifiers::CTRL, Key::L)) {
            self.focus = true;
        }
        if !ui.memory(|m| m.has_focus(field)) {
            return false;
        }
        let down = ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        if !self.rows.is_empty() && (down || up) {
            let last = self.rows.len() - 1;
            let index = match self.selected {
                Some(n) if down => (n + 1).min(last),
                Some(n) => n.saturating_sub(1),
                None if down => 0,
                None => last,
            };
            self.select(index);
            self.scroll = Some(index.saturating_sub(1) as f32 * (20.0 + ui.spacing().item_spacing.y));
        }
        ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
    }

    fn contents(&mut self, ui: &mut Ui) -> (bool, bool) {
        let width = (ui.ctx().content_rect().width() - 42.0).clamp(310.0, 492.0);
        ui.set_width(width);
        let title = if self.open { "Open" } else { "Save As" };
        egui::Frame::NONE.fill(BLUE).inner_margin(5).show(ui, |ui| {
            ui.set_width(width - 10.0);
            ui.label(RichText::new(title).strong().color(Color32::WHITE));
        });
        self.location(ui);
        let field = egui::Id::unique("file-picker-name");
        let mut accept = self.keys(ui, field);
        let frame = egui::Frame::NONE.fill(Color32::WHITE).inner_margin(3).stroke(Stroke::new(1.0, Color32::GRAY));
        accept |= frame.show(ui, |ui| self.list(ui)).inner;
        let mut cancel = false;
        ui.horizontal(|ui| {
            ui.add_sized([84.0, 22.0], egui::Label::new("File name"));
            let input = egui::TextEdit::singleline(&mut self.name).id(field).desired_width(ui.available_width() - 92.0).char_limit(4096);
            let response = ui.add(input).accessible_name("File name");
            if response.changed() {
                self.selected = None;
                self.error.clear();
                if !self.open
                    && let Ok(docx) = is_docx(Path::new(&self.name))
                    && self.filter != Some(docx)
                {
                    self.choose_type(Some(docx));
                }
            }
            if self.focus {
                response.request_focus();
                self.focus = false;
            }
            let folder = self.selected.and_then(|i| self.rows.get(i)).is_some_and(|e| e.folder);
            let action = if self.open || folder { "Open" } else { "Save" };
            accept |= ui.add_sized([82.0, 23.0], egui::Button::new(action).stroke(Stroke::new(1.0, BLUE))).clicked();
        });
        ui.horizontal(|ui| {
            ui.add_sized([84.0, 22.0], egui::Label::new(if self.open { "Files of type" } else { "Save as type" }));
            if self.open && ui.selectable_label(self.filter.is_none(), "Both").clicked() {
                self.choose_type(None);
            }
            for (docx, label) in [(true, "DOCX"), (false, "TXT")] {
                if ui.selectable_label(self.filter == Some(docx), label).clicked() {
                    self.choose_type(Some(docx));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                cancel = ui.add_sized([82.0, 23.0], egui::Button::new("Cancel")).clicked();
            });
        });
        if !self.error.is_empty() {
            ui.colored_label(Color32::from_rgb(152, 25, 22), &self.error);
        } else if self.limited {
            ui.label("First 1,024 entries only. Type a path for other files.");
        } else if self.open {
            ui.label("Up / Down to select, Enter to open, Esc to cancel.");
        } else {
            ui.label("New files only. TXT saves text without formatting.");
        }
        (accept, cancel)
    }
}

impl Editor {
    pub(super) fn show_picker(&mut self, ctx: &egui::Context) {
        let Some(mut picker) = self.picker.take() else { return };
        let frame = egui::Frame::NONE.fill(FACE).stroke(Stroke::new(1.0, BLUE)).inner_margin(8);
        let modal = egui::Modal::new(egui::Id::unique("file-picker")).frame(frame).backdrop_color(Color32::from_black_alpha(42));
        let (accept, cancel) = modal.show(ctx, |ui| picker.contents(ui)).inner;
        if cancel || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.focus = true;
            ctx.request_repaint();
            return;
        }
        if accept {
            match picker.target() {
                Ok(path) if path.is_dir() => picker.visit(path),
                Ok(path) => {
                    let previous = std::mem::replace(&mut self.path, path.display().to_string());
                    let success = if picker.open { self.replace(true) } else { self.save() };
                    if success {
                        ctx.request_repaint();
                        return;
                    }
                    self.path = previous;
                    picker.error.clone_from(&self.status);
                }
                Err(e) => picker.error = e.to_string(),
            }
            picker.focus = true;
            ctx.request_repaint();
        }
        self.picker = Some(picker);
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_ROWS, Picker, Result, listing};
    use std::fs;

    #[test]
    fn navigate_filter_and_protect_original() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("lite-picker-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let sub = dir.join("Letters");
        fs::create_dir(&sub)?;
        fs::write(dir.join("old.TXT"), "keep")?;
        fs::write(dir.join("letter.docx"), "existing")?;
        fs::write(dir.join("photo.png"), "skip")?;
        let mut picker = Picker::new(true, dir.clone());
        assert_eq!(picker.rows.len(), 3);
        picker.choose_type(Some(false));
        assert_eq!(picker.rows.len(), 2);
        picker.select(0);
        assert_eq!(picker.target()?, sub.canonicalize()?);
        picker.visit(picker.target()?);
        assert!(picker.rows.is_empty());
        picker.visit(picker.dir.join(".."));
        picker.select(1);
        assert_eq!(picker.target()?, dir.canonicalize()?.join("old.TXT"));
        let mut save = Picker::new(false, dir.clone());
        save.name = "letter".into();
        assert!(save.target().is_err());
        save.name = "café".into();
        assert!(save.target()?.ends_with("café.docx"));
        save.choose_type(Some(false));
        assert!(save.target()?.ends_with("café.txt"));
        save.name = "old.TXT".into();
        assert!(save.target().is_err());
        assert_eq!(fs::read_to_string(dir.join("old.TXT"))?, "keep");
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn large_folder_is_bounded() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("lite-limit-{}", std::process::id()));
        fs::create_dir(&dir)?;
        for n in 0..=MAX_ROWS {
            fs::File::create_new(dir.join(format!("{n}.txt")))?;
        }
        let (items, limited) = listing(&dir, None)?;
        assert!(limited);
        assert_eq!(items.len(), MAX_ROWS);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
