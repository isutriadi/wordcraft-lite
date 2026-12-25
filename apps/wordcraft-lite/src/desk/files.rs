//! Open, Save As and Insert: the file dialog the Ruztpi applications share, in a frame of ours.

use std::path::{Path, PathBuf};

use ruztpi_dialog::{FileDialog, FileIcon, HEIGHT, Outcome, WIDTH};

use crate::lang::tr;

use super::canvas::{Canvas, R};
use super::dialogs::{DOCUMENTS, PICTURES};

const BAR: i32 = 20;
const EDGE: i32 = 3;
const SELECT: u32 = 0x0a246a;

pub(super) struct Files {
    pub name: &'static str,
    title: String,
    dialog: FileDialog,
    pub r: R,
}

/// What a file dialog came to.
pub(super) enum Chosen {
    Nothing,
    Cancel,
    File(PathBuf),
}

impl From<Outcome> for Chosen {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Stay => Self::Nothing,
            Outcome::Cancel => Self::Cancel,
            Outcome::Accept(path) => Self::File(path),
        }
    }
}

/// A dialog of `w` by `h` with our frame around it, in the middle of the window.
pub(super) fn framed(w: i32, h: i32, window: R) -> R {
    let (w, h) = (w + 2 * EDGE, h + BAR + 2 * EDGE);
    R::new(((window.w - w) / 2).max(0), ((window.h - h) / 2).max(0), w, h)
}

/// A window position in the dialog's own pixels.
pub(super) fn inside(r: R, x: i32, y: i32) -> (i32, i32) {
    (x - r.x - EDGE, y - r.y - EDGE - BAR)
}

/// Draw the frame and return the place for the dialog's picture.
pub(super) fn frame(c: &mut Canvas, r: R, title: &str) -> R {
    c.raised(r);
    c.fill(R::new(r.x + EDGE, r.y + EDGE, r.w - 2 * EDGE, BAR - 2), SELECT);
    c.styled(r.x + 9, r.y + EDGE, title, 0xffffff, true);
    R::new(r.x + EDGE, r.y + EDGE + BAR, r.w - 2 * EDGE, r.h - BAR - 2 * EDGE)
}

impl Files {
    /// `name` is the action: open, saveAs, pdf, picture or insertFile. `current` is the document's
    /// own file, which Save As may replace without asking.
    pub fn new(name: &'static str, dir: &Path, suggested: &str, current: Option<&Path>) -> Self {
        let (title, dialog) = match name {
            "saveAs" => ("", FileDialog::save(dir, suggested).extensions(&DOCUMENTS).current(current)),
            "pdf" => ("Export PDF", FileDialog::save(dir, suggested).extensions(&["pdf"])),
            "picture" => ("Insert Picture", FileDialog::open(dir).extensions(&PICTURES).icon(FileIcon::Picture)),
            "insertFile" => ("Insert File", FileDialog::open(dir).extensions(&DOCUMENTS)),
            _ => ("", FileDialog::open(dir).extensions(&DOCUMENTS)),
        };
        // The dialog names itself in the language of its labels.
        let title = if title.is_empty() { dialog.title() } else { tr(title) }.to_owned();
        Self { name, title, dialog, r: framed(WIDTH, HEIGHT, R::default()) }
    }

    pub fn place(&mut self, window: R) {
        self.r = framed(WIDTH, HEIGHT, window);
    }

    fn inside(&self, x: i32, y: i32) -> (i32, i32) {
        inside(self.r, x, y)
    }

    pub fn key(&mut self, symbol: u32, held: bool) -> Chosen {
        self.dialog.key(symbol, held).into()
    }

    /// Type text into the name, as pasting does.
    pub fn text(&mut self, text: &str) {
        for c in text.lines().next().unwrap_or_default().chars().filter(|c| !c.is_control()) {
            let code = u32::from(c);
            // X11 has keys of its own for Latin-1 only.
            self.dialog.key(if code < 0x100 { code } else { 0x0100_0000 + code }, false);
        }
    }

    pub fn press(&mut self, x: i32, y: i32, double: bool) -> Chosen {
        let (x, y) = self.inside(x, y);
        self.dialog.press(x, y, double).into()
    }

    pub fn motion(&mut self, x: i32, y: i32) {
        let (x, y) = self.inside(x, y);
        self.dialog.motion(x, y);
    }

    pub fn release(&mut self, x: i32, y: i32) -> Chosen {
        let (x, y) = self.inside(x, y);
        self.dialog.release(x, y).into()
    }

    pub fn wheel(&mut self, down: bool) {
        self.dialog.wheel(down);
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        let r = frame(c, self.r, &self.title);
        // Rendering costs time, so leave it out when only the frame is touched.
        if !c.clipped(r).empty() {
            c.image(r, self.dialog.render());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Chosen, Files};

    const RETURN: u32 = 0xff0d;

    #[test]
    fn saving_adds_a_type_and_asks_before_replacing() {
        let dir = std::env::temp_dir().join(format!("wc-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let mut save = Files::new("saveAs", &dir, "Document.docx", None);
        save.text("nota 1.2");
        assert!(matches!(save.key(RETURN, false), Chosen::File(p) if p == dir.join("nota 1.2.docx")));
        let old = dir.join("lama.docx");
        std::fs::write(&old, "").unwrap();
        let mut other = Files::new("saveAs", &dir, "lama.docx", None);
        assert!(matches!(other.key(RETURN, false), Chosen::Nothing));
        assert!(matches!(other.key(RETURN, false), Chosen::File(p) if p == old));
        let mut own = Files::new("saveAs", &dir, "lama.docx", Some(&old));
        assert!(matches!(own.key(RETURN, false), Chosen::File(p) if p == old));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
