//! Page mode: the desktop editor's document engine under a classic menu and toolbar window.
//!
//! Everything is painted by the CPU into one window-sized canvas. A key repaints only the
//! rectangles it changed, and nothing runs between events.
mod autotext;
mod canvas;
mod chrome;
mod colors;
mod dialogs;
mod drag;
mod equation;
mod files;
mod form;
mod keep;
mod menu;
mod merge;
mod modstyle;
mod objects;
mod page;
mod pane;
mod refs;
mod side;
mod tabs;
mod xwin;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use canvas::{Canvas, R};
use chrome::{Face, Marker, Popup, Ruler, Status};
use colors::Paint;
use files::{Chosen, Files, can_save, save_name};
use form::{Form, List, Reply};
use keep::Keep;
use objects::{Frame, Grip, Ink};
use page::View;
use serde_json::{Value, json};
use wordcraft_doc::props::{LineSpacing, TabAlign};
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::Session;
use wordcraft_engine::cmd::objects::selected_or_text_box;
use wordcraft_engine::cmd::table_resize::Edge;
use wordcraft_engine::io;
use wordcraft_geom::Region;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{ButtonPressEvent, KeyButMask, KeyPressEvent};
use xwin::Window;

use crate::keys;
use crate::lang::{fill, tr};
use crate::{Result, TITLE};

const DOUBLE_CLICK_MS: u32 = 450;
/// Most events handled before the window is painted again.
const BATCH: usize = 64;
const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;

/// Keys with a window action. The engine's own shortcuts cover the rest.
const KEYS: [(&str, &str); 28] = [
    ("Alt+F3", "ui:autotext"),
    ("F3", "ui:expand"),
    ("Mod+N", "ui:new"),
    ("Mod+O", "ui:open"),
    ("Mod+S", "ui:save"),
    ("Mod+Shift+S", "ui:saveAs"),
    ("F12", "ui:saveAs"),
    ("Mod+P", "ui:print"),
    ("Mod+W", "ui:close"),
    ("Mod+F4", "ui:close"),
    ("Alt+F4", "ui:exit"),
    ("Mod+F", "ui:find"),
    ("Mod+H", "ui:replace"),
    ("Mod+G", "ui:goto"),
    ("F5", "ui:goto"),
    ("Mod+K", "ui:link"),
    ("Mod+D", "ui:font"),
    ("Mod+Alt+M", "ui:comment"),
    ("Mod+V", "ui:paste"),
    ("Shift+Insert", "ui:paste"),
    ("Mod+Shift+V", "ui:pasteText"),
    ("Insert", "text.overtype"),
    ("F1", "ui:keys"),
    ("F7", "ui:spelling"),
    ("F6", "ui:tools"),
    ("Mod+F1", "ui:pane"),
    ("F10", "ui:menu"),
    ("Shift+F10", "ui:context"),
];

/// What to do once a document is saved or its changes are given up.
#[derive(Clone, Copy, Default, PartialEq)]
enum Then {
    #[default]
    Stay,
    Close,
    Exit,
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Select,
    /// Offset of the pointer inside the scroll thumb.
    Down(i32),
    Across(i32),
    Indent(Marker, i32),
    Stop(tabs::Held),
    /// The bottom margin, or the top one, and the height of the pointer.
    Margin(bool, i32),
    Object,
    /// A table border: the page and the point it was taken at.
    Border {
        page: usize,
        from: (f32, f32),
        edge: Edge,
    },
    /// The selected text, and whether the pointer has left where it was pressed.
    Text {
        from: (i32, i32),
        moved: bool,
    },
}

struct App {
    s: Session,
    win: Window,
    c: Canvas,
    view: View,
    region: Region,
    keys: HashMap<(u8, String), String>,
    /// The keyboard layout the last event came from.
    group: u8,
    /// Set after switching back to a left to right layout, for the next empty paragraph.
    turn_back: bool,
    keep: Keep,
    popup: Option<Popup>,
    form: Option<Form>,
    files: Option<Files>,
    then: Then,
    dir: PathBuf,
    fit: bool,
    drag: Option<Drag>,
    /// Time, place and count of the last click.
    click: (u32, i32, i32, u8),
    tool: Option<(usize, usize)>,
    /// The toolbar has the keyboard.
    on_bar: bool,
    notice: String,
    /// The session, view or window changed since the last sync.
    touched: bool,
    follow: bool,
    faces: Vec<Vec<Face>>,
    ruler: Ruler,
    side: side::Side,
    pane: pane::Pane,
    /// The page color, watermark and borders last painted.
    paper: String,
    /// The file that waits for its password, or for the sheet to read.
    asked: Option<PathBuf>,
    /// The kind of tab stop a click on the ruler sets.
    kind: TabAlign,
    /// Position of the stop whose menu is open on the ruler.
    stop: f32,
    status: Status,
    selected: Vec<R>,
    caret: R,
    /// The line that follows the pointer while a border or text is dragged.
    guide: R,
    damage: Vec<R>,
    /// How far the page view moved since the last paint.
    scrolled: i32,
    /// The window lost part of the page view, so its picture cannot be moved.
    exposed: bool,
    /// The page view as moved, to find what else has to be sent.
    shifted: Vec<u32>,
    plain_paste: bool,
    /// The Drawing toolbar shows.
    drawing: bool,
    /// The Standard and Formatting toolbars show.
    bars: [bool; 2],
    /// The menu title under the pointer.
    title: Option<usize>,
    /// The toolbar under the page: Drawing, or Equation while one is edited.
    foot: Option<usize>,
    /// Faces of the Equation toolbar and its galleries, drawn when first shown.
    samples: Vec<equation::Picture>,
    galleries: HashMap<String, Rc<equation::Gallery>>,
    /// The drawing tool in hand.
    brush: Option<&'static str>,
    ink: Ink,
    grip: Option<Grip>,
    frame: Frame,
    quit: bool,
}

/// A key's name in the engine's shortcut spelling.
fn key_name(base: u32) -> Option<String> {
    let name = match base {
        form::BACKSPACE => "Backspace",
        form::TAB | form::BACKTAB => "Tab",
        form::ENTER | form::PAD_ENTER => "Enter",
        form::ESCAPE => "Escape",
        form::HOME | 0xff95 => "Home",
        form::LEFT | 0xff96 => "Left",
        form::UP | 0xff97 => "Up",
        form::RIGHT | 0xff98 => "Right",
        form::DOWN | 0xff99 => "Down",
        form::PAGE_UP | 0xff9a => "PageUp",
        form::PAGE_DOWN | 0xff9b => "PageDown",
        form::END | 0xff9c => "End",
        form::DELETE | 0xff9f => "Delete",
        0xff63 | 0xff9e => "Insert",
        0x20 => "Space",
        0xffbe..=0xffc9 => return Some(format!("F{}", base - 0xffbd)),
        _ => return keys::character(base).map(|c| c.to_uppercase().collect()),
    };
    Some(name.to_owned())
}

/// `Mod+Shift+K` as modifiers and a key.
fn shortcut(text: &str) -> (u8, String) {
    let mut mods = 0;
    let mut rest = text;
    while let Some((head, tail)) = rest.split_once('+').filter(|(h, t)| !h.is_empty() && !t.is_empty()) {
        mods |= match head {
            "Mod" | "Ctrl" => CTRL,
            "Shift" => SHIFT,
            "Alt" => ALT,
            _ => break,
        };
        rest = tail;
    }
    (mods, rest.to_owned())
}

fn shortcuts(s: &Session) -> HashMap<(u8, String), String> {
    let mut keys = HashMap::new();
    for spec in s.registry.all() {
        for key in spec.shortcut.split(" / ").filter(|k| !k.is_empty()) {
            keys.entry(shortcut(key)).or_insert_with(|| spec.id.to_owned());
        }
    }
    keys.extend(KEYS.iter().map(|(key, act)| (shortcut(key), (*act).to_owned())));
    keys
}

/// A blank page in the locale's paper size, set in the classic default font.
/// On an Indonesian desktop new documents are written in Indonesian, so Spelling checks them
/// against that dictionary and not the English one.
fn written_in_indonesian(s: &mut Session, yes: bool) {
    if yes && s.run("review.language", &json!({"lang": "id-ID", "default": true, "scope": "document"})).is_ok() {
        s.dirty = false;
        s.reset_history();
    }
}

fn blank(region: &Region) -> Document {
    let mut doc = Document::new();
    let (_, w, h) = region.paper();
    (doc.last_section.page_w, doc.last_section.page_h) = (w, h);
    let styles = Arc::make_mut(&mut doc.styles);
    styles.default_chr.font = Some("Times New Roman".into());
    styles.default_chr.size = Some(12.0);
    styles.default_para.space_after = Some(0.0);
    styles.default_para.line_spacing = Some(LineSpacing::Multiple(1.0));
    doc
}

pub(super) fn run(files: Vec<PathBuf>) -> Result<()> {
    let win = Window::new(800, 560)?;
    let var = |name: &str| std::env::var(name).ok();
    let region = Region::from_locale_vars(var, || None);
    // Without a locale, take the paper most of the world uses.
    let region = if region == Region::default() { Region::from_tag("id-ID") } else { region };
    let mut s = Session::new(blank(&region));
    written_in_indonesian(&mut s, ruztpi_text::lang() == "id");
    s.system_region = region.clone();
    dialogs::proof(&mut s, false);
    // The replacement list is English: it would turn the Indonesian word "teh" into "The".
    s.prefs.autocorrect.replace_text = ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().find_map(var).is_some_and(|l| l.starts_with("en"));
    let keys = shortcuts(&s);
    let keep = Keep::new(&mut s);
    let dir = std::env::current_dir().ok().filter(|d| d.parent().is_some()).or_else(|| std::env::var_os("HOME").map(PathBuf::from));
    let mut app = App {
        s,
        c: Canvas::new(1, 1),
        view: View::new(),
        win,
        region,
        keys,
        keep,
        popup: None,
        form: None,
        files: None,
        then: Then::Stay,
        dir: dir.unwrap_or_else(|| "/".into()),
        fit: true,
        drag: None,
        click: (0, 0, 0, 0),
        tool: None,
        on_bar: false,
        notice: String::new(),
        touched: true,
        follow: true,
        faces: Vec::new(),
        ruler: Ruler::default(),
        side: side::Side::default(),
        pane: pane::Pane::default(),
        group: 0,
        turn_back: false,
        paper: String::new(),
        asked: None,
        kind: TabAlign::Left,
        stop: 0.0,
        status: Status::default(),
        selected: Vec::new(),
        caret: R::default(),
        guide: R::default(),
        damage: Vec::new(),
        scrolled: 0,
        exposed: false,
        shifted: Vec::new(),
        plain_paste: false,
        drawing: true,
        bars: [true; 2],
        title: None,
        foot: Some(menu::DRAWING),
        samples: Vec::new(),
        galleries: HashMap::new(),
        brush: None,
        ink: Ink::default(),
        grip: None,
        frame: Frame::default(),
        quit: false,
    };
    for file in files {
        app.open(&std::path::absolute(&file).unwrap_or(file));
    }
    app.resize(800, 560);
    app.win.show()?;
    app.events()?;
    // Copies of what was saved or given up must not come back at the next start. After an error,
    // such as a lost X server, they stay.
    app.s.finish_recovery();
    Ok(())
}

impl App {
    fn events(&mut self) -> Result<()> {
        while !self.quit {
            let mut batch = Vec::from_iter(self.wait()?);
            while !batch.is_empty()
                && batch.len() < BATCH
                && let Some(event) = self.win.conn.poll_for_event()?
            {
                batch.push(event);
            }
            let mut turns = 0;
            for i in 0..batch.len() {
                // Only the newest of several pointer positions matters.
                let stale = matches!((&batch[i], batch.get(i + 1)), (Event::MotionNotify(_), Some(Event::MotionNotify(_))));
                if stale || is_wheel_release(&batch[i]) {
                    continue;
                }
                if let Event::ButtonPress(b) = &batch[i]
                    && matches!(b.detail, 4 | 5)
                {
                    // Notches that piled up while the window was painting move the page once. The
                    // file window only takes a direction, so it gets them one at a time.
                    turns += 1;
                    let more = self.files.is_none()
                        && batch[i + 1..].iter().find(|e| !is_wheel_release(e)).is_some_and(|e| {
                            matches!(e, Event::ButtonPress(n) if (n.detail, n.state, n.event_x, n.event_y) == (b.detail, b.state, b.event_x, b.event_y))
                        });
                    if !more {
                        self.follow_layout(b.state)?;
                        let by = if b.detail == 4 { -turns } else { turns };
                        self.wheel(b.event_x.into(), b.event_y.into(), by, b.state.contains(KeyButMask::CONTROL));
                        turns = 0;
                    }
                } else if !self.event(&batch[i])? {
                    return Ok(());
                }
            }
            self.sync()?;
            self.paint()?;
        }
        Ok(())
    }

    /// Handle one event. False once the window is gone.
    fn event(&mut self, event: &Event) -> Result<bool> {
        match event {
            Event::KeyPress(k) => {
                self.follow_layout(k.state)?;
                self.key(k)?;
            }
            // The key that switches layouts shows the new one when it is let go.
            Event::KeyRelease(k) => self.follow_layout(k.state)?,
            Event::ButtonPress(b) => {
                self.follow_layout(b.state)?;
                self.press(b)?;
            }
            Event::ButtonRelease(b) if b.detail == 1 => {
                self.release(b.event_x.into(), b.event_y.into(), b.state.contains(KeyButMask::SHIFT), b.state.contains(KeyButMask::CONTROL))?
            }
            Event::MotionNotify(m) => {
                self.follow_layout(m.state)?;
                let (x, y) = (m.event_x.into(), m.event_y.into());
                self.motion(x, y, m.state)?;
            }
            Event::ConfigureNotify(e) => self.resize(e.width.into(), e.height.into()),
            Event::Expose(e) => self.expose(R::new(e.x.into(), e.y.into(), e.width.into(), e.height.into())),
            Event::GraphicsExposure(e) => self.expose(R::new(e.x as i32, e.y as i32, e.width.into(), e.height.into())),
            Event::MappingNotify(_) => self.win.remap()?,
            Event::SelectionRequest(e) => self.win.answer(e)?,
            Event::SelectionClear(_) => self.win.lost_clipboard(),
            Event::SelectionNotify(e) => match self.win.pasted(e) {
                Ok(Some(text)) => self.paste(&text),
                Ok(None) => self.say("The clipboard has no text"),
                Err(e) => self.say(&e.to_string()),
            },
            Event::ClientMessage(e) if self.win.closes(e) => self.act("ui:exit")?,
            Event::DestroyNotify(_) => return Ok(false),
            Event::Error(e) => return Err(format!("X11: {e:?}").into()),
            _ => {}
        }
        Ok(true)
    }

    fn mark(&mut self, r: R) {
        let r = r.cut(self.c.bounds());
        if r.empty() {
            return;
        }
        match self.damage.iter_mut().find(|d| !d.cut(r).empty()) {
            Some(d) => *d = d.join(r),
            None => self.damage.push(r),
        }
    }

    /// The screen no longer shows what was last painted in `r`.
    fn expose(&mut self, r: R) {
        self.exposed |= !r.cut(self.view.area).empty();
        self.mark(r);
    }

    fn say(&mut self, text: &str) {
        let text = tr(text);
        if let Some(form) = &mut self.form {
            text.clone_into(&mut form.message);
            let r = form.r;
            self.mark(r);
        } else {
            text.clone_into(&mut self.notice);
            self.touched = true;
        }
    }

    fn resize(&mut self, w: i32, h: i32) {
        if (w, h) == (self.c.w, self.c.h) || w < 1 || h < 1 {
            return;
        }
        self.c.resize(w, h);
        if let Some(form) = &mut self.form {
            form.place(R::new(0, 0, w, h));
        }
        if let Some(files) = &mut self.files {
            files.place(R::new(0, 0, w, h));
        }
        self.popup = None;
        self.arrange();
    }

    /// Fit the page area between the bars and draw everything again.
    fn arrange(&mut self) {
        let area = self.page_area();
        if self.fit {
            let page = self.s.layout().pages.first().map_or(612.0, |p| p.w);
            let room = (area.w - 30) as f32 / (page * 96.0 / 72.0);
            self.view.zoom = ((room * 100.0).floor() / 100.0).clamp(0.25, 1.0);
        }
        self.s.view.zoom = self.view.zoom;
        self.view.resize(area);
        self.view.raster(&self.s.doc, area);
        self.touched = true;
        // The bars may have moved, so the old picture of the page view is of no use.
        self.exposed = true;
        self.mark(self.c.bounds());
    }

    fn zoom(&mut self, zoom: Option<f32>) {
        self.fit = zoom.is_none();
        let before = self.view.zoom;
        self.view.zoom = zoom.unwrap_or(before).clamp(0.25, 4.0);
        self.view.scroll.1 = (self.view.scroll.1 as f32 * self.view.zoom / before) as i32;
        self.arrange();
        self.follow = true;
    }

    fn scroll(&mut self, x: i32, y: i32) {
        let before = self.view.scroll;
        if self.view.scroll_to(x, y) {
            let strip = self.view.shift(before);
            self.view.raster(&self.s.doc, strip);
            self.scrolled += self.view.scroll.1 - before.1;
            self.touched = true;
            self.mark(self.view.area);
        }
    }

    /// Bring the window's picture up to date with the session after a batch of events.
    fn sync(&mut self) -> Result<()> {
        if !std::mem::take(&mut self.touched) {
            return Ok(());
        }
        self.sync_foot();
        // Only some views have the ruler at the left.
        if self.side_rect().w != self.view.area.x {
            self.arrange();
        }
        let (marks, markup) = (self.s.view.marks, self.s.view.show_markup);
        let edge = self.s.in_header_footer();
        let shown = &mut self.view.display;
        let mut restyle = (shown.marks, shown.markup, shown.dim_body, shown.dim_header) != (marks, markup, edge, !edge);
        (shown.marks, shown.markup, shown.dim_body, shown.dim_header) = (marks, markup, edge, !edge);
        // What lies behind the text is no line of it: a change there repaints the whole page.
        let borders: Vec<_> = self.s.doc.sections().iter().map(|(_, s)| s.page_borders).collect();
        let paper = format!("{:?}{:?}{borders:?}", self.s.doc.settings.page_color, self.s.doc.settings.watermark);
        restyle |= std::mem::replace(&mut self.paper, paper) != self.paper;
        let next = self.s.layout();
        if !Arc::ptr_eq(&next, &self.view.layout) || restyle {
            let mut damage = self.view.replace(next);
            if restyle {
                damage = self.view.area;
            }
            self.view.raster(&self.s.doc, damage);
            self.mark(damage);
        }
        if std::mem::take(&mut self.follow) {
            // An object can be far from its place in the text, and larger than the window.
            match self.object_rect() {
                Some(r) if r.cut(self.view.area).empty() => self.reveal(r),
                Some(_) => {}
                None => {
                    if let Some(c) = self.caret_rect() {
                        self.reveal(c);
                    }
                }
            }
        }
        self.sync_selection();
        self.sync_bars()
    }

    /// The caret in window pixels, even out of view or at the end of a selection.
    fn caret_rect(&self) -> Option<R> {
        if self.s.math.is_some() {
            return self.equation_caret();
        }
        let c = self.view.layout.caret_on(&self.s.sel_ends().focus, self.s.page_hint)?;
        let r = self.view.place(c.page, wordcraft_geom::Rect::new(c.x, c.top, 0.0, c.height));
        Some(R::new(r.x, r.y, 2, r.h))
    }

    /// Move a screenful up or down, keeping the caret at its height in the window.
    fn page_step(&mut self, down: bool, extend: bool) {
        let area = self.view.area;
        let Some(caret) = self.caret_rect() else { return };
        let step = (area.h - 40).max(20) * if down { 1 } else { -1 };
        let before = self.view.scroll.1;
        self.scroll(self.view.scroll.0, before + step);
        let left = step - (self.view.scroll.1 - before);
        self.point(caret.x, (caret.y + caret.h / 2 + left).clamp(area.y, area.bottom() - 1), extend);
        self.follow = true;
    }

    /// Scroll until the caret shows.
    fn reveal(&mut self, caret: R) {
        let (area, (x, y)) = (self.view.area, self.view.scroll);
        let step = |low: i32, high: i32, from: i32, to: i32, room: i32| {
            if low < from {
                low - from - room
            } else if high > to {
                high - to + room
            } else {
                0
            }
        };
        let dy = step(caret.y, caret.bottom(), area.y + 4, area.bottom() - 4, 24);
        let dx = step(caret.x, caret.right(), area.x + 4, area.right() - 4, 60);
        if (dx, dy) != (0, 0) {
            self.scroll(x + dx, y + dy);
        }
    }

    fn sync_selection(&mut self) {
        let layout = self.view.layout.clone();
        let hint = self.s.page_hint;
        let mut rects: Vec<R> = Vec::new();
        let sel = &self.s.sel;
        let object = self.object_rect().is_some();
        if !sel.is_collapsed() && !object {
            let whole = [sel.ordered()];
            let parts = self.s.column_segments().unwrap_or(&whole);
            for (page, r) in parts.iter().flat_map(|(a, b)| layout.selection_rects(&self.s.doc, a, b, hint)) {
                let mut r = self.view.place(page, r).cut(self.view.area);
                // Rounding makes neighbouring lines share a pixel row, which would invert twice.
                for d in &rects {
                    let both = r.cut(*d);
                    if !both.empty() && r.y >= d.y && d.bottom() - r.y <= 2 {
                        r = R::new(r.x, d.bottom(), r.w, r.bottom() - d.bottom());
                    }
                }
                if !r.empty() {
                    rects.push(r);
                }
            }
        }
        let old = std::mem::take(&mut self.selected);
        for r in old.iter().filter(|r| !rects.contains(r)).chain(rects.iter().filter(|r| !old.contains(r))) {
            self.mark(*r);
        }
        self.selected = rects;
        let caret = self.caret_rect().filter(|_| self.selected.is_empty() && !object).unwrap_or_default().cut(self.view.area);
        if caret != self.caret {
            self.mark(self.caret);
            self.mark(caret);
            self.caret = caret;
        }
        self.sync_frame();
    }

    // ---- Commands ----

    /// Run a menu, toolbar or key action.
    fn act(&mut self, act: &str) -> Result<()> {
        self.close_popup();
        self.touched = true;
        self.notice.clear();
        if let Some(name) = act.strip_prefix("ui:") {
            return self.window_action(name);
        }
        if act.is_empty() {
            return Ok(());
        }
        // The same key opens a new equation and leaves it.
        let act = if act == "insert.equation" && self.s.math.is_some() { "equation.exit" } else { act };
        let (id, params) = menu::parse(act);
        self.command(id, &params)?;
        if id == "insert.equation" {
            self.say("Type the formula, such as x^2 or 1/2 and a space. Esc leaves it.");
        }
        Ok(())
    }

    fn command(&mut self, id: &str, params: &Value) -> Result<()> {
        self.touched = true;
        self.follow = id != "select.all";
        let title = self.s.document_id();
        if let Err(e) = self.s.run(id, params) {
            self.say(&e.to_string());
        } else if matches!(id, "edit.copy" | "edit.cut") {
            self.win.offer(self.s.clipboard_text.clone())?;
        }
        if title != self.s.document_id() {
            self.arrange();
        }
        // The engine asks for a dialog when a command needs more than it was given.
        for request in std::mem::take(&mut self.s.ui_requests) {
            let name = match request["open"].as_str() {
                Some("openFile") => "open",
                Some("insertPicture") => "picture",
                Some("exportPdf") => "pdf",
                Some(n @ ("font" | "goto" | "find" | "replace" | "link" | "print" | "saveAs" | "pageSetup" | "paragraph" | "zoom")) => n,
                _ => {
                    self.say("This version has no window for that command");
                    continue;
                }
            };
            self.window_action(name)?;
        }
        Ok(())
    }

    fn window_action(&mut self, name: &str) -> Result<()> {
        match name {
            "new" => {
                let doc = blank(&self.region);
                self.s.add_document(doc);
                written_in_indonesian(&mut self.s, ruztpi_text::lang() == "id");
                self.arrange();
            }
            "save" => self.save(),
            "recover" => self.offer_copies(),
            _ if name == "pane" || name.starts_with("pane:") => return self.pane_action(name[4..].trim_start_matches(':')),
            _ if name.starts_with("stop:") => return self.change_stop(&name[5..]),
            _ if name.starts_with("recent") => self.open_recent(name[6..].parse().unwrap_or(usize::MAX)),
            "close" | "exit" => {
                self.then = if name == "close" { Then::Close } else { Then::Exit };
                self.leave();
            }
            "open" => self.file_dialog("open"),
            "newFrom" => self.file_dialog("newFrom"),
            "saveAs" => self.file_dialog("saveAs"),
            "pdf" => self.file_dialog("pdf"),
            "picture" => self.file_dialog("picture"),
            "insertFile" => self.file_dialog("insertFile"),
            "recipients" => self.file_dialog("recipients"),
            "paste" | "pasteText" => {
                self.plain_paste = name == "pasteText";
                if self.win.owns_clipboard() && self.s.math.is_some() {
                    let text = self.s.clipboard_text.clone();
                    self.paste(&text);
                } else if self.win.owns_clipboard() {
                    let params = if self.plain_paste { json!({"text": self.s.clipboard_text}) } else { json!({}) };
                    self.command("edit.paste", &params)?;
                } else {
                    self.win.ask_clipboard()?;
                }
            }
            "ruler" => {
                self.s.view.ruler = !self.s.view.ruler;
                self.arrange();
            }
            "fitWidth" => self.zoom(None),
            "menu" => self.open_menu(0),
            "context" => self.context(self.caret.x, self.caret.bottom()),
            "tools" => self.enter_bars(),
            "standardBar" => self.toggle_bar(0),
            "formattingBar" => self.toggle_bar(1),
            "drawing" => {
                self.drawing = !self.drawing;
            }
            "zoomList" | "styleList" | "fontList" | "sizeList" | "highlightList" | "colorList" | "shapeList" | "fillList" | "lineList"
            | "weightList" => {
                if self.find_tool(name).is_none() {
                    self.drawing = true;
                    self.s.run("equation.exit", &json!({})).ok();
                    self.sync_foot();
                }
                self.drop(name);
            }
            "spelling" => self.spelling(),
            "expand" => {
                let done = autotext::file().map(|at| autotext::expand(&mut self.s, &at));
                if let Some(Err(e)) = done {
                    self.say(&e);
                }
                self.follow = true;
            }
            "tableProperties" if self.s.why_disabled("table.properties").is_some() => self.say("Put the cursor in a table first"),
            "object" if selected_or_text_box(&self.s).is_none() => self.say("Select a picture or shape first"),
            _ if name.starts_with("draw:") => self.arm(&name[5..]),
            _ if name.starts_with("math:") => self.drop_gallery(name, &name[5..]),
            _ => {
                if let Some(form) = dialogs::build(&mut self.s, name) {
                    self.show(form);
                }
                if name == "zoom"
                    && let Some(f) = self.form.as_mut().and_then(|f| f.field("percent"))
                {
                    f.set(form::number(f64::from(self.view.zoom * 100.0)));
                }
            }
        }
        Ok(())
    }

    fn drop(&mut self, name: &str) {
        let Some((at, tool)) = self.find_tool(name) else { return };
        let paint = match name {
            "colorList" => Some(Paint::Text),
            "highlightList" => Some(Paint::Highlight),
            "fillList" => Some(Paint::Fill),
            "lineList" => Some(Paint::Line),
            _ => None,
        };
        if let Some(paint) = paint {
            self.tool = Some(at);
            return self.drop_colors(paint, tool);
        }
        let state = self.s.run("format.state", &json!({})).unwrap_or_default();
        let text = |s: &str| s.to_owned();
        let (act, items, now) = match name {
            "zoomList" => {
                ("zoom", ["200%", "150%", "125%", "100%", "75%", "50%", "Page Width"].map(text).to_vec(), format!("{:.0}%", self.view.zoom * 100.0))
            }
            "styleList" => ("style", dialogs::styles(&mut self.s), text(state["styleName"].as_str().unwrap_or_default())),
            "fontList" => ("font", dialogs::fonts(), text(state["font"].as_str().unwrap_or_default())),
            "sizeList" => ("size", dialogs::SIZES.map(text).to_vec(), state["size"].as_f64().map(form::number).unwrap_or_default()),
            "shapeList" => ("shape", objects::KINDS.map(|k| text(k.0)).to_vec(), String::new()),
            _ => ("weight", dialogs::WEIGHTS.map(text).to_vec(), format!("{} pt", self.ink.width)),
        };
        let sel = items.iter().position(|i| *i == now);
        let below = R { w: tool.w.max(130), ..tool };
        let below = R { x: below.x.min(self.c.w - below.w).max(0), ..below };
        let words = matches!(name, "zoomList" | "shapeList");
        let list = List::drop(items, words, sel, below, self.c.bounds());
        self.mark(list.r);
        self.tool = Some(at);
        self.popup = Some(Popup::List { act, list });
    }

    /// Apply the item chosen in a toolbar list.
    fn choose(&mut self, act: &str, value: &str) -> Result<()> {
        self.close_popup();
        self.on_bar = false;
        match act {
            "zoom" => {
                self.zoom(value.trim_end_matches('%').parse().ok().map(|v: f32| v / 100.0));
                Ok(())
            }
            "style" => self.command("para.style", &json!({"style": value})),
            "font" => self.command("format.font", &json!({"name": value})),
            "size" => self.command("format.size", &json!({"size": value.parse::<f64>().unwrap_or(12.0)})),
            "shape" => {
                self.brush = None;
                self.arm(dialogs::value_of(&objects::KINDS, value));
                self.touched = true;
                Ok(())
            }
            _ => {
                self.reweigh(value);
                Ok(())
            }
        }
    }

    fn paste(&mut self, text: &str) {
        if let Some(files) = &mut self.files {
            files.text(text);
            let r = files.r;
            self.mark(r);
            return;
        }
        if self.form.is_some() {
            for c in text.lines().next().unwrap_or_default().chars().filter(|c| !c.is_control()) {
                let window = self.c.bounds();
                if let Some(form) = &mut self.form {
                    form.key(0, Some(c), window);
                }
            }
            let r = self.form.as_ref().map(Form::extent).unwrap_or_default();
            self.mark(r);
        } else {
            let done = match self.s.math {
                Some(_) => self.s.run("equation.type", &json!({"text": equation::one_line(text)})),
                None => self.s.run("edit.paste", &json!({"text": text})),
            };
            if let Err(e) = done {
                self.say(&e.to_string());
            }
        }
        self.touched = true;
        self.follow = true;
    }

    // ---- Files ----

    fn show(&mut self, mut form: Form) {
        self.hide();
        form.place(self.c.bounds());
        self.mark(form.r);
        self.form = Some(form);
    }

    fn hide(&mut self) {
        if let Some(form) = self.form.take() {
            self.mark(form.extent());
        }
        if let Some(files) = self.files.take() {
            self.mark(files.r);
        }
    }

    /// Say in a box of its own that something did not work.
    fn fail(&mut self, text: &str) {
        self.then = Then::Stay;
        self.ask("message", TITLE, &[tr(text).to_owned()], &["OK"]);
    }

    fn ask(&mut self, name: &'static str, title: &str, lines: &[String], buttons: &[&'static str]) {
        let fields = lines.iter().map(form::Field::note).collect();
        self.show(Form::new(name, title, fields, buttons));
    }

    fn file_dialog(&mut self, name: &'static str) {
        let stem = self.s.path.as_deref().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned());
        let suggested = match name {
            "saveAs" => {
                let named = self.s.path.as_deref().or_else(|| self.keep.name_of(self.s.document_id()).map(Path::new));
                named.and_then(save_name).unwrap_or_else(|| format!("{}.docx", tr("Document")))
            }
            "pdf" => stem.unwrap_or_else(|| tr("Document").into()) + ".pdf",
            _ => String::new(),
        };
        self.hide();
        let mut files = Files::new(name, &self.dir, &suggested, self.s.path.as_deref());
        files.place(self.c.bounds());
        self.mark(files.r);
        self.files = Some(files);
    }

    fn open(&mut self, path: &Path) {
        self.open_with(path, None);
    }

    fn open_with(&mut self, path: &Path, password: Option<String>) {
        let opened = path.to_str().ok_or("That file name is not valid text".to_owned());
        match opened.and_then(|p| dialogs::run(&mut self.s, "file.open", &json!({"path": p, "password": password}))) {
            Ok(_) => {
                self.keep.remember(path, true);
                self.hide();
                self.follow = true;
                self.arrange();
            }
            Err(e) if io::needs_password(&e) || io::wrong_password(&e) => {
                self.hide();
                if let Err(e) = self.window_action("openPassword") {
                    self.say(&e.to_string());
                }
                if io::wrong_password(&e) {
                    self.say("That password does not open the document.");
                }
                self.asked = Some(path.to_owned());
            }
            Err(e) => self.fail(&e),
        }
    }

    /// Read the list of a mail merge. A workbook with several sheets asks for one first.
    fn load_recipients(&mut self, path: &Path, sheet: Option<String>) {
        let Some(text) = path.to_str() else { return self.fail("That file name is not valid text") };
        match dialogs::run(&mut self.s, "mailings.recipients", &json!({"path": text, "sheet": sheet})) {
            Ok(v) if v["chooseSheet"] == true => {
                let names = v["sheets"].as_array().map(Vec::as_slice).unwrap_or_default();
                let names: Vec<String> = names.iter().filter_map(|n| n.as_str().map(str::to_owned)).collect();
                self.asked = Some(path.to_owned());
                self.show(dialogs::sheets(names));
            }
            Ok(v) => {
                let count = v["records"].as_u64().unwrap_or(0).to_string();
                self.say(&fill(tr("{0} recipients"), &[&count]));
                if let Err(e) = self.window_action("pane:merge") {
                    self.say(&e.to_string());
                }
            }
            Err(e) => self.fail(&e),
        }
    }

    fn save(&mut self) {
        match self.s.path.clone() {
            Some(path) if can_save(&path) => self.write("saveAs", &path),
            Some(path) => {
                self.file_dialog("saveAs");
                let kind = path.extension().unwrap_or_default().to_string_lossy().to_uppercase();
                self.say(&fill(tr("{0} files can only be opened. Save as DOCX, ODT or RTF."), &[&kind]));
            }
            None => self.file_dialog("saveAs"),
        }
    }

    /// Save, export or print to `path`, then go on closing if that is why it was saved.
    fn write(&mut self, name: &str, path: &Path) {
        let Some(text) = path.to_str() else { return self.fail("That file name is not valid text") };
        let id = if name == "pdf" { "file.exportPdf" } else { "file.saveAs" };
        if let Err(e) = dialogs::run(&mut self.s, id, &json!({"path": text})) {
            return self.fail(&e);
        }
        self.hide();
        let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let plain = dialogs::has_type(path, &["txt", "md"]);
        let told = if plain { "{0} saved. This file type keeps the text, not the formatting." } else { "{0} saved" };
        self.say(&fill(tr(told), &[&file]));
        if name != "pdf" {
            self.keep.remember(path, true);
            self.finish();
        }
    }

    /// Ask about unsaved changes, or close.
    fn leave(&mut self) {
        if self.then == Then::Exit
            && !self.s.dirty
            && let Some(d) = self.s.documents().into_iter().find(|d| d.dirty)
            && self.s.switch_document(d.id).is_ok()
        {
            self.arrange();
        }
        if self.s.dirty {
            let lines = [fill(tr("Save the changes to {0}?"), &[&self.name()])];
            self.ask("unsaved", TITLE, &lines, &["Save", "Don't Save", "Cancel"]);
        } else {
            self.finish();
        }
    }

    /// The document is safe: do what was waiting for that.
    fn finish(&mut self) {
        match std::mem::take(&mut self.then) {
            Then::Stay => {}
            Then::Close => self.drop_document(),
            Then::Exit if self.s.documents().iter().any(|d| d.dirty) => {
                self.then = Then::Exit;
                self.leave();
            }
            Then::Exit => self.quit = true,
        }
    }

    fn drop_document(&mut self) {
        let last = self.s.documents().len() == 1;
        if let Err(e) = self.s.close_document(self.s.document_id()) {
            self.say(&e.to_string());
        }
        if last {
            let doc = blank(&self.region);
            self.s.set_document(doc);
            written_in_indonesian(&mut self.s, ruztpi_text::lang() == "id");
        }
        self.follow = true;
        self.arrange();
    }

    fn name(&self) -> String {
        self.s.documents().into_iter().find(|d| d.active).map_or_else(|| tr("Document").into(), |d| d.title)
    }

    fn print(&mut self, form: &Form) -> dialogs::Reply<()> {
        let found = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("lp").is_file()));
        if !found {
            return Err("No lp program. Install cups-client, or use Export PDF".into());
        }
        let copies = form.num("copies")?;
        if !(1.0..=99.0).contains(&copies) {
            return Err("Copies: enter 1 to 99".into());
        }
        let range = match form.get("range").as_str() {
            "Current page" => "current",
            "Selection" => "selection",
            _ => "all",
        };
        // A new private folder, so nobody can plant a link at the file's name.
        let dir = std::env::temp_dir().join(format!("wordcraft-lite-{}-{}", std::process::id(), self.s.rev()));
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        let file = dir.join("print.pdf");
        let mut params = json!({"path": file, "range": range});
        if !form.get("pages").is_empty() {
            params["range"] = json!("custom");
            params["pages"] = json!(form.get("pages"));
        }
        let sent = dialogs::run(&mut self.s, "file.printPdf", &params).and_then(|_| {
            let run = std::process::Command::new("lp").arg("-n").arg(form::number(copies.floor())).arg("--").arg(&file).output();
            let out = run.map_err(|e| e.to_string())?;
            let problem = String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("Printing failed").to_owned();
            if out.status.success() { Ok(()) } else { Err(problem) }
        });
        let _ = std::fs::remove_dir_all(&dir);
        sent
    }

    fn spelling(&mut self) {
        match dialogs::spelling(&mut self.s) {
            Some(form) => self.show(form),
            None => {
                self.hide();
                dialogs::proof(&mut self.s, false);
                match dialogs::missing_dictionary(&self.s) {
                    Some(name) => self.say(&fill(tr("No dictionary for {0}: install hunspell-id"), &[name])),
                    None => self.say("Spelling check complete"),
                }
            }
        }
        self.follow = true;
        self.touched = true;
    }

    // ---- Dialogs ----

    fn reply(&mut self, reply: Reply) -> Result<()> {
        let Some(form) = self.form.take() else { return Ok(()) };
        self.mark(form.extent());
        let name = form.name;
        let button = match reply {
            Reply::Stay => None,
            Reply::Press(b) => Some(b),
            Reply::Cancel => {
                self.then = Then::Stay;
                if name == "spelling" {
                    dialogs::proof(&mut self.s, false);
                }
                self.touched = true;
                return Ok(());
            }
            Reply::Pick(id) => {
                let mut form = form;
                let picked = form.get(id);
                if id == "list"
                    && let Some(f) = form.field("word")
                {
                    f.set(picked.clone());
                }
                if id == "names"
                    && let Some(f) = form.field("name")
                {
                    f.set(picked.clone());
                }
                if id == "stops" {
                    tabs::picked(&self.s, &mut form);
                }
                if id == "source" {
                    refs::picked(&self.s, &mut form);
                }
                self.form = Some(form);
                return Ok(());
            }
            Reply::Open(_) => Some(0),
        };
        self.form = Some(form);
        let Some(button) = button else { return Ok(()) };
        self.touched = true;
        match name {
            "message" => self.hide(),
            "unsaved" => {
                self.hide();
                match button {
                    0 => self.save(),
                    1 => {
                        self.s.dirty = false;
                        // Give up this document, then look at the others.
                        self.finish();
                    }
                    _ => self.then = Then::Stay,
                }
            }
            "recover" => match button {
                0 | 1 => self.choose_copy(button == 0),
                _ => self.hide(),
            },
            "deleteCopy" => self.delete_copy(button == 1),
            "print" if button == 0 => {
                let Some(form) = self.form.take() else { return Ok(()) };
                let sent = self.print(&form);
                self.form = Some(form);
                match sent {
                    Ok(()) => {
                        self.hide();
                        self.say("Sent to the printer");
                    }
                    Err(e) => self.say(&e),
                }
            }
            "zoom" if button == 0 => match self.form.as_ref().map(|f| f.num("percent")) {
                Some(Ok(v)) if (25.0..=400.0).contains(&v) => {
                    self.hide();
                    self.zoom(Some(v as f32 / 100.0));
                }
                _ => self.say("Enter 25 to 400"),
            },
            // The paragraph's settings, then its tab stops.
            "pageNumbers" if button == 2 => {
                self.hide();
                self.window_action("pageFormat")?;
            }
            "paragraph" if button == 2 => {
                self.submit(0);
                if self.form.is_none() {
                    self.window_action("tabs")?;
                }
            }
            _ => self.submit(button),
        }
        Ok(())
    }

    fn submit(&mut self, button: usize) {
        let Some(mut form) = self.form.take() else { return };
        // These two finish reading a file.
        if matches!(form.name, "openPassword" | "sheets") {
            let (name, path, answer) = (form.name, self.asked.take(), form.get("answer"));
            let area = form.extent();
            self.form = Some(form);
            self.hide();
            self.mark(area);
            match path.filter(|_| button == 0) {
                Some(path) if name == "sheets" => self.load_recipients(&path, Some(answer)),
                Some(path) => self.open_with(&path, Some(answer)),
                None => {}
            }
            return;
        }
        let done = dialogs::submit(&mut self.s, &form, button);
        if form.name == "tabs" && done.is_ok() {
            tabs::after(&self.s, &mut form, button);
        }
        let (name, area) = (form.name, form.extent());
        self.follow = true;
        self.form = Some(form);
        match done {
            Ok(dialogs::Next::Close) if name == "spelling" && button < 3 => self.spelling(),
            Ok(dialogs::Next::Close) => {
                if name == "spelling" {
                    dialogs::proof(&mut self.s, false);
                }
                self.hide();
                // A new comment shows nowhere on the page, only its range: list it.
                if name == "comment"
                    && let Err(e) = self.window_action("pane:comments")
                {
                    self.say(&e.to_string());
                }
            }
            Ok(dialogs::Next::Stay(text)) => {
                self.say(&text);
                self.mark(area);
            }
            Err(e) => self.say(&e),
        }
    }

    /// What a key or click did to the file dialog.
    fn choose_file(&mut self, chosen: Chosen) {
        let Some(name) = self.files.as_ref().map(|f| f.name) else { return };
        let path = match chosen {
            Chosen::Nothing => return self.mark(self.files.as_ref().map(|f| f.r).unwrap_or_default()),
            Chosen::Cancel => {
                self.then = Then::Stay;
                return self.hide();
            }
            Chosen::File(path) => path,
        };
        self.hide();
        self.touched = true;
        if let Some(dir) = path.parent() {
            self.dir = dir.to_path_buf();
        }
        match name {
            "open" => self.open(&path),
            "recipients" => self.load_recipients(&path, None),
            "newFrom" => self.copy_document(&path),
            "saveAs" | "pdf" => self.write(name, &path),
            _ => {
                let id = if name == "picture" { "insert.picture" } else { "insert.textFromFile" };
                if let Err(e) = dialogs::run(&mut self.s, id, &json!({"path": path})) {
                    self.fail(&e);
                } else if name == "picture" {
                    self.say("Click the picture to move or resize it");
                }
                self.follow = true;
            }
        }
    }

    // ---- Keyboard ----

    fn key(&mut self, event: &KeyPressEvent) -> Result<()> {
        let (mut sym, base) = self.win.keysym(event);
        // Older keysyms, such as the Arabic ones, in the form fields and dialogs understand.
        if (0x100..0xfd00).contains(&sym)
            && let Some(c) = keys::character(sym)
        {
            sym = 0x0100_0000 + u32::from(c);
        }
        let held = |m: KeyButMask| event.state.contains(m);
        let (ctrl, alt, shift) = (held(KeyButMask::CONTROL), held(KeyButMask::MOD1), held(KeyButMask::SHIFT));
        let typed = keys::character(sym).filter(|_| !ctrl && !alt);
        let written = keys::text(sym).filter(|_| !ctrl && !alt);
        let mods = if shift { SHIFT } else { 0 } | if ctrl { CTRL } else { 0 } | if alt { ALT } else { 0 };
        if self.popup.is_some() {
            return self.popup_key(sym, typed.or_else(|| keys::character(base)));
        }
        if self.form.is_some() || self.files.is_some() {
            if (ctrl && keys::character(base) == Some('v')) || (shift && matches!(sym, 0xff63 | 0xff9e)) {
                return if self.win.owns_clipboard() {
                    let text = self.s.clipboard_text.clone();
                    self.paste(&text);
                    Ok(())
                } else {
                    self.win.ask_clipboard()
                };
            }
            if let Some(files) = &mut self.files {
                let chosen = files.key(sym, ctrl || alt, shift);
                self.choose_file(chosen);
                return Ok(());
            }
            if ctrl || alt {
                return Ok(());
            }
            let key = if base == form::TAB && shift { form::BACKTAB } else { sym };
            let window = self.c.bounds();
            let before = self.form.as_ref().map(Form::extent).unwrap_or_default();
            self.mark(before);
            let reply = self.form.as_mut().map_or(Reply::Stay, |f| f.key(key, typed, window));
            return self.reply(reply);
        }
        if self.on_bar && !ctrl && !alt {
            return self.bar_key(base);
        }
        if self.pane.keyed && !ctrl && !alt && self.pane_key(base, shift)? {
            return Ok(());
        }
        if alt
            && !ctrl
            && let Some(i) = keys::character(base).and_then(|c| menu::access(menu::MENUS.iter().map(|m| tr(m.title)), c))
        {
            self.open_menu(i);
            return Ok(());
        }
        if let Some(text) = written {
            self.notice.clear();
            // The first letters of an empty paragraph set its direction.
            let rtl = self.win.right_to_left(self.group);
            if (rtl || self.turn_back) && self.direct_paragraph(rtl)? {
                self.turn_back = false;
            }
            let id = if self.s.math.is_some() { "equation.type" } else { "text.insert" };
            return self.command(id, &json!({"text": text}));
        }
        let Some(name) = key_name(base) else { return Ok(()) };
        self.notice.clear();
        if !alt && !shift && self.object_key(&name, ctrl) {
            return Ok(());
        }
        if !alt && !ctrl && self.equation_key(&name, shift)? {
            return Ok(());
        }
        if matches!(name.as_str(), "PageUp" | "PageDown") && !ctrl && !alt {
            self.page_step(name == "PageDown", shift);
            return Ok(());
        }
        if let Some(act) = self.keys.get(&(mods, name.clone())).cloned() {
            return self.act(&act);
        }
        // Shift with a caret key extends the selection.
        if let Some(act) = self.keys.get(&(mods & !SHIFT, name)).filter(|a| shift && a.starts_with("caret.")).cloned() {
            return self.command(&act, &json!({"extend": true}));
        }
        Ok(())
    }

    /// Note the keyboard layout in use. Switching between a layout written left to right
    /// and one written right to left turns an empty paragraph the same way.
    fn follow_layout(&mut self, state: KeyButMask) -> Result<()> {
        let group = keys::group(state);
        if group == self.group {
            return Ok(());
        }
        let was = self.win.right_to_left(self.group);
        self.group = group;
        // Layouts may have been added since the keys were read, and a client that uses
        // XKB is not told.
        self.win.remap()?;
        let now = self.win.right_to_left(group);
        if was != now {
            self.turn_back = !now;
            if self.form.is_none() && self.files.is_none() && self.popup.is_none() {
                self.direct_paragraph(now)?;
            }
        }
        Ok(())
    }

    /// Give the caret's paragraph a direction, if it is still empty. Says whether it is.
    fn direct_paragraph(&mut self, rtl: bool) -> Result<bool> {
        let at = &self.s.sel.focus;
        let empty = self.s.doc.para(at.story, &at.path).filter(|p| p.text.is_empty() && self.s.sel.is_collapsed() && self.s.math.is_none());
        let Some(wrong) = empty.map(|p| self.s.doc.styles.resolve_para(&p.props).bidi != rtl) else { return Ok(false) };
        if wrong {
            self.command(if rtl { "para.rtl" } else { "para.ltr" }, &json!({}))?;
        }
        Ok(true)
    }

    // ---- Pointer ----

    fn press(&mut self, b: &ButtonPressEvent) -> Result<()> {
        let (x, y) = (i32::from(b.event_x), i32::from(b.event_y));
        let ctrl = b.state.contains(KeyButMask::CONTROL);
        if matches!(b.detail, 4 | 5) {
            self.wheel(x, y, if b.detail == 4 { -1 } else { 1 }, ctrl);
            return Ok(());
        }
        if !matches!(b.detail, 1 | 3) {
            return Ok(());
        }
        let (time, px, py, n) = self.click;
        let again = b.detail == 1 && b.time.wrapping_sub(time) < DOUBLE_CLICK_MS && (x - px).abs() < 4 && (y - py).abs() < 4;
        let count = if again { n % 3 + 1 } else { 1 };
        self.click = (b.time, x, y, count);
        if self.popup.is_some() {
            // The first click of a double click on a tab stop has opened its menu.
            if count == 2 && self.is_stop_menu() && self.ruler_rect().has(x, y) {
                self.close_popup();
                self.open_stops(self.stop);
                return Ok(());
            }
            return self.popup_press(x, y);
        }
        if let Some(files) = &mut self.files {
            let chosen = files.press(x, y, count == 2, b.state.contains(KeyButMask::SHIFT));
            self.choose_file(chosen);
            return Ok(());
        }
        if self.form.is_some() {
            let window = self.c.bounds();
            let before = self.form.as_ref().map(Form::extent).unwrap_or_default();
            self.mark(before);
            let reply = self.form.as_mut().map_or(Reply::Stay, |f| f.press(x, y, count == 2, window));
            return self.reply(reply);
        }
        // Events still in the same batch, such as a shape just drawn, change what is under the pointer.
        self.sync()?;
        self.on_bar = false;
        self.notice.clear();
        self.touched = true;
        if b.detail == 3 {
            if self.view.area.has(x, y) {
                if !self.pick_object(x, y) && !self.press_equation(x, y)? && (self.s.sel.is_collapsed() || self.object_rect().is_some()) {
                    self.point(x, y, false);
                }
                // Show the frame before the menu opens over it.
                self.sync()?;
                self.context(x, y);
            } else if self.kind_rect().has(x, y) {
                self.turn_kind(true);
            } else if self.pane_rect().has(x, y) {
                self.pane_context(x, y);
            } else if let Some(stop) = self.stop_at(x).filter(|_| self.ruler_rect().has(x, y)) {
                self.stop_menu(stop.pos);
            }
            return Ok(());
        }
        if self.view.area.has(x, y) {
            self.leave_pane();
            return self.click_page(x, y, count, b.state.contains(KeyButMask::SHIFT));
        }
        self.click_chrome(x, y)
    }

    fn wheel(&mut self, x: i32, y: i32, by: i32, ctrl: bool) {
        if let Some(files) = &mut self.files {
            files.wheel(by > 0);
            let r = files.r;
            return self.mark(r);
        }
        if self.popup.is_none() && self.form.is_none() && self.wheel_pane(x, y, by as isize) {
            return;
        }
        match (&mut self.popup, &mut self.form) {
            (Some(Popup::List { list, .. }), _) => {
                list.scroll(by as isize * 3);
                let r = list.r;
                self.mark(r);
            }
            (Some(_), _) => {}
            (None, Some(form)) => {
                form.wheel(x, y, by as isize * 3);
                let r = form.extent();
                self.mark(r);
            }
            _ if ctrl => self.zoom(Some(((self.view.zoom * 10.0).round() - by as f32) / 10.0)),
            _ => self.scroll(self.view.scroll.0, self.view.scroll.1 + by * 60),
        }
    }

    /// The text a press lands in: it moves between the text, notes and text boxes, but a header or
    /// footer being edited keeps it.
    fn story_under(&self, page: usize, x: f32, y: f32) -> StoryRef {
        if self.s.in_header_footer() {
            return self.s.sel.focus.story;
        }
        self.view.layout.story_at(page, x, y).unwrap_or(StoryRef::Body)
    }

    /// Put the caret under the pointer.
    fn point(&mut self, x: i32, y: i32, extend: bool) {
        let (page, px, py) = self.view.locate(x, y);
        let story = if extend { self.s.sel.focus.story } else { self.story_under(page, px, py) };
        if let Err(e) = self.s.run("caret.set", &json!({"page": page, "x": px, "y": py, "extend": extend, "story": story})) {
            self.say(&e.to_string());
        }
        self.touched = true;
    }

    fn click_page(&mut self, x: i32, y: i32, count: u8, extend: bool) -> Result<()> {
        if extend && self.add_object(x, y)? {
            return Ok(());
        }
        if !extend && (self.press_object(x, y, count)? || self.press_equation(x, y)?) {
            return Ok(());
        }
        let (page, _, py) = self.view.locate(x, y);
        if count == 2 {
            let zone = self.view.layout.header_footer_zone(page, py);
            let inside = self.s.in_header_footer();
            match zone {
                Some((_, header)) if !inside => {
                    let id = if header { "insert.editHeader" } else { "insert.editFooter" };
                    return self.command(id, &json!({"page": page}));
                }
                None if inside => {
                    self.command("insert.closeHeader", &json!({}))?;
                    self.point(x, y, false);
                    return Ok(());
                }
                _ => {}
            }
        }
        if !extend && count <= 2 && self.press_border(x, y, count)? {
            return Ok(());
        }
        if !extend && count == 1 && self.on_selection(x, y) {
            self.drag = Some(Drag::Text { from: (x, y), moved: false });
            return Ok(());
        }
        match count {
            1 => {
                self.point(x, y, extend);
                self.drag = Some(Drag::Select);
                Ok(())
            }
            2 => self.command("select.word", &json!({})),
            _ => self.command("select.paragraph", &json!({})),
        }
    }

    fn motion(&mut self, x: i32, y: i32, state: KeyButMask) -> Result<()> {
        let dragged = state.contains(KeyButMask::BUTTON1);
        match self.drag {
            Some(Drag::Object) => self.drag_object(x, y, state.contains(KeyButMask::SHIFT)),
            Some(Drag::Select) => {
                // Past an edge, the page scrolls along with the pointer.
                let area = self.view.area;
                let over = (y - area.bottom()).max(0) + (y - area.y).min(0);
                if over != 0 {
                    self.scroll(self.view.scroll.0, self.view.scroll.1 + over.clamp(-60, 60));
                }
                self.point(x, y.clamp(area.y, area.bottom() - 1), true);
            }
            Some(Drag::Down(grab)) => {
                let (track, thumb) = self.thumb(true);
                let room = (track.h - thumb.h).max(1);
                let to = i64::from(y - grab - track.y) * i64::from(self.view.content().1 - self.view.area.h) / i64::from(room);
                self.scroll(self.view.scroll.0, to as i32);
            }
            Some(Drag::Across(grab)) => {
                let (track, thumb) = self.thumb(false);
                let room = (track.w - thumb.w).max(1);
                self.scroll((x - grab - track.x) * (self.view.content().0 - self.view.area.w) / room, self.view.scroll.1);
            }
            Some(Drag::Indent(marker, _)) => {
                self.drag = Some(Drag::Indent(marker, x));
                self.touched = true;
            }
            Some(Drag::Stop(held)) => self.drag_stop(held, x, y),
            Some(Drag::Margin(bottom, _)) => self.drag_side(bottom, y),
            Some(Drag::Border { edge, .. }) => self.drag_border(edge, x, y),
            Some(Drag::Text { from, moved }) => self.drag_text(from, moved, x, y),
            None if self.popup.is_some() => self.popup_motion(x, y),
            None if self.files.is_some() => {
                if let Some(files) = self.files.as_mut().filter(|_| dragged) {
                    files.motion(x, y);
                    let r = files.r;
                    self.mark(r);
                }
            }
            None if self.form.is_none() && !self.on_bar => {
                let over = self.tool_at(x, y);
                self.point_at(over);
                self.point_at_title(x, y);
                self.hover_pane(x, y);
                self.hover(x, y)?;
            }
            None => {}
        }
        Ok(())
    }

    fn release(&mut self, x: i32, y: i32, shift: bool, ctrl: bool) -> Result<()> {
        match self.drag.take() {
            Some(Drag::Indent(marker, at)) => self.set_indent(marker, at)?,
            Some(Drag::Stop(held)) => self.drop_stop(held)?,
            Some(Drag::Margin(bottom, _)) => self.drop_side(bottom, y)?,
            Some(Drag::Border { page, from, .. }) => self.drop_border(page, from, x, y, shift)?,
            Some(Drag::Text { moved, .. }) => self.drop_text(moved, x, y, ctrl)?,
            Some(Drag::Object) => {
                self.drag_object(x, y, shift);
                self.drop_object();
            }
            Some(Drag::Select) if self.s.painter.is_some() => {
                self.command("edit.pasteFormat", &json!({}))?;
                self.s.painter = None;
            }
            _ => {}
        }
        if self.colors_release(x, y)? {
            return Ok(());
        }
        if let Some(files) = &mut self.files {
            let chosen = files.release(x, y);
            self.choose_file(chosen);
            return Ok(());
        }
        if self.form.is_some() {
            let reply = self.form.as_mut().map_or(Reply::Stay, |f| f.release(x, y));
            return self.reply(reply);
        }
        Ok(())
    }

    /// Story line and column of the caret, from 1.
    fn line_and_column(&self) -> (usize, usize) {
        let pos = &self.s.sel_ends().focus;
        let layout = &self.view.layout;
        let Some(caret) = layout.caret_on(pos, self.s.page_hint) else { return (1, 1) };
        let Some(page) = layout.pages.get(caret.page) else { return (1, 1) };
        let lines = wordcraft_layout::hit::page_lines(page, pos.story);
        // Cells side by side share a line.
        let mut tops: Vec<i32> = lines.iter().map(|l| l.top as i32).collect();
        tops.sort_unstable();
        tops.dedup();
        let own = lines.iter().find(|l| *l.path == pos.path && l.li == l.para.line_of(pos.off));
        let line = own.map_or(1, |l| tops.partition_point(|t| *t <= l.top as i32));
        let start = layout.line_span(pos, self.s.page_hint).map_or(0, |(a, _, _)| a.off);
        let text = self.s.doc.para_at(pos).and_then(|p| p.text.get(start..pos.off)).unwrap_or_default();
        (line, text.chars().count() + 1)
    }

    fn in_text_box(&self) -> bool {
        matches!(self.s.sel.focus.story, StoryRef::Part(id) if self.view.layout.text_box(id, self.s.page_hint).is_some())
    }

    fn in_table(&self) -> bool {
        self.s.sel.focus.story == StoryRef::Body && self.s.sel.focus.path.0.len() > 1
    }
}

/// Wheel notches come as a press and a release; only the press does anything.
fn is_wheel_release(event: &Event) -> bool {
    matches!(event, Event::ButtonRelease(b) if matches!(b.detail, 4 | 5))
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_indonesian_desktop_writes_new_documents_in_indonesian_without_marking_them_changed() {
        let mut s = Session::new(blank(&Region::from_tag("id-ID")));
        written_in_indonesian(&mut s, true);
        assert!(!s.dirty && !s.can_undo());
        assert_eq!(s.doc.styles.default_chr.lang.as_deref(), Some("id-ID"));
        assert_eq!(s.prefs.default_language.as_deref(), Some("id-ID"));
    }

    use super::{ALT, CTRL, Session, blank, shortcut, shortcuts, written_in_indonesian};
    use wordcraft_geom::Region;

    #[test]
    fn shortcuts_split_around_the_plus_key() {
        assert_eq!(shortcut("Mod+Alt+="), (CTRL | ALT, "=".into()));
        assert_eq!(shortcut("Mod++"), (CTRL, "+".into()));
    }

    #[test]
    fn every_key_leads_to_something_that_exists() {
        let s = Session::new(blank(&Region::from_tag("id-ID")));
        for act in shortcuts(&s).values().filter(|a| !a.starts_with("ui:")) {
            assert!(s.registry.get(act).is_some(), "{act}");
        }
    }

    #[test]
    fn a_new_page_uses_the_local_paper() {
        let (id, us) = (blank(&Region::from_tag("id-ID")), blank(&Region::from_tag("en-US")));
        assert!(id.last_section.page_h > us.last_section.page_h);
    }
}
