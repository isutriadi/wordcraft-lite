//! The task pane at the right of the page: new documents, styles, and what was copied.
use std::path::PathBuf;

use serde_json::{Value, json};
use wordcraft_doc::Pos;
use wordcraft_doc::styles::StyleKind;
use wordcraft_engine::Session;
use wordcraft_engine::cmd::edit::CLIP_MAX_ITEMS;

use super::canvas::{CHECKED, FACE, HOT, INK, LIGHT, MENU, R, RULE, SELECT, SHADE};
use super::form;
use super::form::{Field, Form};
use super::menu::{CLIP_CONTEXT, COMMENT_CONTEXT, Item, STYLE_CONTEXT, TASK_MENU};
use super::{App, dialogs};
use crate::Result;
use crate::icons::{self, Icon};
use crate::lang::{fill, tr};

const WIDTH: i32 = 188;
const BAR: i32 = 22;
const EDGE: i32 = 6;
/// The strips that scroll a list longer than the pane.
const STRIP: i32 = 14;
/// The part of an entry that opens its menu.
const MORE: i32 = 18;
/// Characters on one of the two lines that show a copied text.
const CLIP_LINE: usize = 26;
const COMMENT_LINE: usize = 24;
/// Lines of a comment shown, its author included.
const COMMENT_LINES: usize = 9;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Task {
    #[default]
    New,
    Styles,
    Clipboard,
    Comments,
    Merge,
    /// The headings of the document, to go to one.
    Map,
}

/// The panes, their titles, and the actions that show them.
pub(super) const TASKS: [(Task, &str, &str); 6] = [
    (Task::New, "New Document", "ui:pane:new"),
    (Task::Styles, "Styles and Formatting", "ui:pane:styles"),
    (Task::Clipboard, "Clipboard", "ui:pane:clipboard"),
    (Task::Comments, "Comments", "ui:pane:comments"),
    (Task::Merge, "Mail Merge", "ui:pane:merge"),
    (Task::Map, "Document Map", "ui:pane:map"),
];

#[derive(Clone, PartialEq)]
enum Look {
    Head,
    Note,
    Link(&'static Icon),
    /// A style: whether the cursor is in it, and whether it is for characters.
    Style(bool, bool),
    /// A copied text on two lines.
    Clip,
    /// A comment: its number, whether it answers another, and whether it is done. The text is
    /// the author and the lines of what they wrote.
    Comment {
        id: u32,
        reply: bool,
        done: bool,
    },
}

#[derive(Clone, PartialEq)]
struct Row {
    look: Look,
    text: String,
    /// The text is of the program, and shown translated.
    word: bool,
    act: String,
}

impl Row {
    fn word(look: Look, text: &str, act: &str) -> Self {
        Self { look, text: text.to_owned(), word: true, act: act.to_owned() }
    }

    fn shown(&self) -> &str {
        if self.word { tr(&self.text) } else { &self.text }
    }

    fn height(&self) -> i32 {
        match self.look {
            Look::Head => 26,
            Look::Clip => 38,
            Look::Comment { .. } => 6 + 17 * self.text.lines().count() as i32,
            _ => 20,
        }
    }

    fn menu(&self) -> Option<&'static [Item]> {
        match self.look {
            Look::Style(..) => Some(STYLE_CONTEXT),
            Look::Clip => Some(CLIP_CONTEXT),
            Look::Comment { .. } => Some(COMMENT_CONTEXT),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Pane {
    open: bool,
    task: Task,
    /// Every style shows, and not only those a document mostly needs.
    all: bool,
    rows: Vec<Row>,
    top: usize,
    /// The row under the pointer or the keyboard.
    at: Option<usize>,
    /// The pane has the keyboard.
    pub keyed: bool,
    /// The row whose menu is open.
    picked: Option<Row>,
    /// The comments of the document, as the engine lists them.
    comments: Value,
}

/// What the pane for `task` lists.
fn rows(s: &Session, task: Task, all: bool, recent: &[PathBuf], current: &str, comments: &Value) -> Vec<Row> {
    let mut rows = Vec::new();
    match task {
        Task::New => {
            rows.push(Row::word(Look::Head, "New", ""));
            rows.push(Row::word(Look::Link(&icons::NEW), "Blank Document", "ui:new"));
            rows.push(Row::word(Look::Link(&icons::COPY), "From Existing Document...", "ui:newFrom"));
            rows.push(Row::word(Look::Head, "Open a Document", ""));
            let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let file = |(i, p)| Row { look: Look::Link(&icons::NEW), text: name(p), word: false, act: format!("ui:recent{i}") };
            rows.extend(recent.iter().enumerate().map(file));
            rows.push(Row::word(Look::Link(&icons::OPEN), "More Documents...", "ui:open"));
        }
        Task::Styles => {
            rows.push(Row::word(Look::Link(&icons::NEW), "New Style...", "ui:newStyle"));
            rows.push(Row::word(Look::Link(&icons::BRUSH), "Clear Formatting", "format.clear"));
            rows.push(Row::word(Look::Head, "Apply a Style", ""));
            let mut styles: Vec<_> = s.doc.styles.styles.iter().filter(|st| matches!(st.kind, StyleKind::Paragraph | StyleKind::Character)).collect();
            styles.retain(|st| st.name == current || (!st.hidden && (all || st.quick || !st.builtin || st.name.starts_with("Heading"))));
            styles.sort_by_cached_key(|st| st.name.to_lowercase());
            rows.extend(styles.into_iter().map(|st| {
                let letters = st.kind == StyleKind::Character;
                let id = if letters { "format.charStyle" } else { "para.style" };
                let act = format!("{id} {}", json!({"style": st.id}));
                Row { look: Look::Style(st.name == current, letters), text: st.name.clone(), word: false, act }
            }));
            let (icon, more) = (&icons::MARKS, if all { "Show Fewer Styles" } else { "Show All Styles" });
            rows.push(Row::word(Look::Link(icon), more, "ui:pane:all"));
        }
        Task::Clipboard => {
            let items = s.clip_history.items();
            if items.is_empty() {
                rows.push(Row::word(Look::Note, "Nothing copied yet", ""));
                return rows;
            }
            rows.push(Row::word(Look::Link(&icons::PASTE), "Paste All", "edit.pasteAllClipboard"));
            rows.push(Row::word(Look::Link(&icons::CUT), "Clear All", "edit.clearClipboard"));
            let count = fill(tr("{0} of {1} copied items"), &[&items.len().to_string(), &CLIP_MAX_ITEMS.to_string()]);
            rows.push(Row { look: Look::Head, text: count, word: false, act: String::new() });
            rows.extend(items.iter().enumerate().map(|(i, item)| {
                let text = item.preview();
                let word = text.is_empty();
                // A picture or shape alone has no words of its own.
                let text = if word { "(Picture or object)".to_owned() } else { text };
                Row { look: Look::Clip, text, word, act: format!("edit.pasteClipboardItem {}", json!({"index": i})) }
            }));
        }
        Task::Merge => merge_rows(s, &mut rows),
        // `comments` holds the headings while this pane shows.
        Task::Map => {
            for h in comments["headings"].as_array().into_iter().flatten() {
                let level = h["level"].as_u64().unwrap_or(1).clamp(1, 9) as usize;
                let text = format!("{}{}", "   ".repeat(level - 1), h["text"].as_str().unwrap_or_default());
                let act = format!("ui:pane:jump:{}", h["block"].as_u64().unwrap_or(0));
                rows.push(Row { look: Look::Link(&icons::MARKS), text, word: false, act });
            }
            if rows.is_empty() {
                rows.push(Row::word(Look::Note, "No headings yet.", ""));
            }
        }
        Task::Comments => {
            rows.push(Row::word(Look::Link(&icons::NEW), "New Comment...", "ui:comment"));
            let list = comments.as_array().map(Vec::as_slice).unwrap_or_default();
            if list.is_empty() {
                rows.push(Row::word(Look::Note, "No comments", ""));
            }
            rows.extend(list.iter().filter_map(|c| {
                let id = u32::try_from(c["id"].as_u64()?).ok()?;
                let (reply, done) = (c["parent"].is_u64(), c["resolved"] == true);
                let author = c["author"].as_str().filter(|a| !a.is_empty()).unwrap_or("?");
                let text = std::iter::once(author.to_owned()).chain(wrap(c["text"].as_str().unwrap_or_default(), COMMENT_LINE)).collect::<Vec<_>>();
                let act = match &c["anchor"] {
                    Value::Null => "ui:pane:none".to_owned(),
                    at => format!("select.range {}", json!({"anchor": at, "focus": at})),
                };
                Some(Row { look: Look::Comment { id, reply, done }, text: text.join("\n"), word: false, act })
            }));
        }
    }
    rows
}

/// The start of a copied text, broken between words where that is possible.
fn two_lines(text: &str) -> (&str, &str) {
    let Some((cut, _)) = text.char_indices().nth(CLIP_LINE) else { return (text, "") };
    let at = text.match_indices(' ').map(|m| m.0).take_while(|a| *a <= cut).last().filter(|a| *a > 0).unwrap_or(cut);
    (&text[..at], text[at..].trim_start())
}

/// The steps of a mail merge, as far as the recipients allow them.
fn merge_rows(s: &Session, rows: &mut Vec<Row>) {
    let link = |icon, text, act: &str| Row::word(Look::Link(icon), text, act);
    let told = |text: String| Row { look: Look::Note, text, word: false, act: String::new() };
    rows.push(Row::word(Look::Head, "Recipients", ""));
    rows.push(link(&icons::OPEN, "Select Recipients...", "ui:recipients"));
    let count = s.merge.rows.len();
    // A filter that keeps nobody must still be open to change.
    if !s.merge.source.is_empty() {
        rows.push(link(&icons::MARKS, "Sort and Filter...", "ui:sortFilter"));
    }
    if count == 0 {
        rows.push(Row::word(Look::Note, "A CSV file or spreadsheet", ""));
        return;
    }
    rows.push(told(fill(tr("{0} recipients"), &[&count.to_string()])));
    rows.push(Row::word(Look::Head, "Insert", ""));
    rows.push(link(&icons::NEW, "Address Block", "mailings.addressBlock"));
    rows.push(link(&icons::NEW, "Greeting Line", "mailings.greetingLine"));
    rows.extend(s.merge.headers.iter().map(|name| Row {
        look: Look::Link(&icons::PASTE),
        text: name.clone(),
        word: false,
        act: format!("mailings.insertField {}", json!({"field": name})),
    }));
    rows.push(Row::word(Look::Head, "Preview", ""));
    let shown = if s.merge.preview { "Show Field Names" } else { "Preview Results" };
    rows.push(link(&icons::MARKS, shown, "mailings.preview"));
    if s.merge.preview {
        rows.push(told(fill(tr("Record {0} of {1}"), &[&(s.merge.record + 1).to_string(), &count.to_string()])));
        rows.push(link(&icons::MARKS, "Next Record", "mailings.next"));
        rows.push(link(&icons::MARKS, "Previous Record", "mailings.previous"));
    }
    rows.push(Row::word(Look::Head, "Finish", ""));
    rows.push(link(&icons::COPY, "Merge to New Document", "mailings.finish"));
}

/// `text` in lines of at most `width` characters, broken between words where possible. A long
/// text is cut off.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for mut rest in text.lines() {
        while lines.len() < COMMENT_LINES - 1 {
            let Some((cut, _)) = rest.char_indices().nth(width) else { break };
            let at = rest.match_indices(' ').map(|m| m.0).take_while(|a| *a <= cut).last().filter(|a| *a > 0).unwrap_or(cut);
            lines.push(rest[..at].to_owned());
            rest = rest[at..].trim_start();
        }
        if lines.len() == COMMENT_LINES - 1 {
            if let Some(last) = lines.last_mut() {
                last.push('…');
            }
            break;
        }
        lines.push(rest.to_owned());
    }
    lines
}

/// The furthest row a list can start with, so that no room is left under it.
fn last_top(heights: &[i32], room: i32) -> usize {
    let mut left = room;
    heights.len()
        - heights
            .iter()
            .rev()
            .take_while(|h| {
                left -= **h;
                left >= 0
            })
            .count()
}

impl App {
    pub(super) fn pane_rect(&self) -> R {
        // Never more than half of a small window.
        let w = if self.pane.open { WIDTH.min(self.c.w / 2) } else { 0 };
        R::new(self.c.w - w, self.top(), w, self.foot().y - self.top())
    }

    /// Whether the pane called `task` shows, or any pane at all.
    pub(super) fn pane_shows(&self, act: &str) -> bool {
        self.pane.open && (act == "ui:pane" || TASKS.iter().any(|t| t.2 == act && t.0 == self.pane.task))
    }

    pub(super) fn style_is_builtin(&self) -> bool {
        self.pane.picked.as_ref().and_then(|r| self.s.doc.styles.find(&r.text)).is_none_or(|st| st.builtin)
    }

    fn pane_body(&self) -> R {
        let r = self.pane_rect();
        R::new(r.x + 1, r.y + BAR, r.w - 1, r.h - BAR)
    }

    fn pane_scrolls(&self) -> bool {
        self.pane.rows.iter().map(Row::height).sum::<i32>() > self.pane_body().h
    }

    /// Where the rows show: between the strips that scroll them, if there are any.
    fn pane_room(&self) -> R {
        let r = self.pane_body();
        if self.pane_scrolls() { R::new(r.x, r.y + STRIP, r.w, r.h - 2 * STRIP) } else { r }
    }

    fn row_rect(&self, index: usize) -> R {
        let room = self.pane_room();
        if index < self.pane.top || index >= self.pane.rows.len() {
            return R::default();
        }
        let y = room.y + self.pane.rows[self.pane.top..index].iter().map(Row::height).sum::<i32>();
        R::new(room.x, y, room.w, self.pane.rows[index].height()).cut(room)
    }

    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        (self.pane.top..self.pane.rows.len()).find(|i| !self.pane.rows[*i].act.is_empty() && self.row_rect(*i).has(x, y))
    }

    fn scroll_pane(&mut self, by: isize) {
        let heights: Vec<i32> = self.pane.rows.iter().map(Row::height).collect();
        let last = if self.pane_scrolls() { last_top(&heights, self.pane_room().h) } else { 0 };
        let top = self.pane.top.saturating_add_signed(by).min(last);
        if top != self.pane.top {
            self.pane.top = top;
            self.mark(self.pane_rect());
        }
    }

    pub(super) fn wheel_pane(&mut self, x: i32, y: i32, by: isize) -> bool {
        let over = self.pane_rect().has(x, y);
        if over {
            self.scroll_pane(by * 3);
            self.point_at_row(self.row_at(x, y));
        }
        over
    }

    pub(super) fn sync_pane(&mut self) {
        if !self.pane.open {
            return;
        }
        let listing = match self.pane.task {
            Task::Comments => Some("review.comments"),
            Task::Map => Some("link.targets"),
            _ => None,
        };
        if let Some(command) = listing {
            self.pane.comments = self.s.run(command, &json!({})).unwrap_or_default();
        }
        let next = rows(&self.s, self.pane.task, self.pane.all, &self.keep.recent, self.style_name(), &self.pane.comments);
        if next != self.pane.rows {
            self.pane.rows = next;
            self.pane.at = self.pane.at.filter(|i| self.pane.rows.get(*i).is_some_and(|r| !r.act.is_empty()));
            self.mark(self.pane_rect());
        }
        // The window may have grown.
        self.scroll_pane(0);
    }

    /// The `ui:pane` actions: show, close or switch panes, and the menus of their entries.
    pub(super) fn pane_action(&mut self, name: &str) -> Result<()> {
        if let Some(task) = TASKS.iter().find(|t| t.2.strip_prefix("ui:pane:") == Some(name)) {
            self.show_pane(Some(task.0));
            // File > New leads on with Enter.
            if task.0 == Task::New {
                self.enter_pane();
            }
            return Ok(());
        }
        if let Some(block) = name.strip_prefix("jump:") {
            return self.jump(block.parse().unwrap_or(0));
        }
        let picked = self.pane.picked.take();
        match (name, picked) {
            ("", _) => self.show_pane(if self.pane.open { None } else { Some(self.pane.task) }),
            ("all", _) => self.pane.all = !self.pane.all,
            ("apply", Some(row)) => return self.act(&row.act),
            ("reply", Some(Row { look: Look::Comment { id, .. }, .. })) => self.write_comment("replyComment", "Reply", id, ""),
            ("edit", Some(Row { look: Look::Comment { id, .. }, .. })) => {
                let text = self.comment_text(id);
                self.write_comment("editComment", "Edit Comment", id, &text);
            }
            ("done", Some(Row { look: Look::Comment { id, .. }, .. })) => {
                self.command("review.resolveComment", &json!({"id": id}))?;
                self.follow = false;
            }
            ("deleteComment", Some(Row { look: Look::Comment { id, .. }, .. })) => {
                self.command("review.deleteComment", &json!({"id": id}))?;
                self.follow = false;
            }
            ("modifyStyle", Some(row)) => {
                if let Some(form) = super::modstyle::form(&self.s, &row.text) {
                    self.show(form);
                }
                self.follow = false;
            }
            ("match", Some(row)) => {
                self.command("styles.updateToMatch", &json!({"style": row.text}))?;
                self.follow = false;
            }
            ("deleteStyle", Some(row)) => {
                self.command("styles.delete", &json!({"style": row.text}))?;
                self.follow = false;
            }
            ("drop", Some(row)) => {
                let (_, params) = super::menu::parse(&row.act);
                return self.command("edit.deleteClipboardItem", &params);
            }
            _ => {}
        }
        Ok(())
    }

    fn comment_text(&self, id: u32) -> String {
        let list = self.pane.comments.as_array().map(Vec::as_slice).unwrap_or_default();
        list.iter().find(|c| c["id"] == id).and_then(|c| c["text"].as_str()).unwrap_or_default().trim_end_matches('\n').to_owned()
    }

    /// The dialog that changes a comment holds one line: it would join the lines of more.
    pub(super) fn comment_has_lines(&self) -> bool {
        matches!(&self.pane.picked, Some(Row { look: Look::Comment { id, .. }, .. }) if self.comment_text(*id).contains('\n'))
    }

    fn write_comment(&mut self, name: &'static str, title: &str, id: u32, text: &str) {
        let mut form = Form::new(name, title, vec![Field::text("text", "Comment", text)], &["OK", "Cancel"]);
        form.tag = id;
        self.show(form);
    }

    fn show_pane(&mut self, task: Option<Task>) {
        let was = self.pane.open;
        self.pane.open = task.is_some();
        self.pane.task = task.unwrap_or(self.pane.task);
        (self.pane.top, self.pane.at, self.pane.keyed) = (0, None, false);
        self.pane.rows.clear();
        self.touched = true;
        if was != self.pane.open {
            self.arrange();
            self.follow = true;
        }
    }

    // ---- Keyboard ----

    /// Give the pane the keyboard, if one shows.
    pub(super) fn enter_pane(&mut self) {
        if self.pane.open {
            self.sync_pane();
            self.pane.keyed = true;
            self.step_pane(0, true);
        }
    }

    pub(super) fn leave_pane(&mut self) {
        self.pane.keyed = false;
        self.point_at_row(None);
    }

    /// Go to the first row that does something from `from` on.
    fn step_pane(&mut self, from: usize, down: bool) {
        let live = |i: &usize| self.pane.rows.get(*i).is_some_and(|r| !r.act.is_empty());
        let next = if down { (from..self.pane.rows.len()).find(live) } else { (0..=from).rev().find(live) };
        let Some(next) = next else { return };
        if next < self.pane.top {
            // Show the heading over the first row as well.
            self.scroll_pane(if next <= 1 { isize::MIN } else { next as isize - self.pane.top as isize });
        }
        while self.row_rect(next).h < self.pane.rows[next].height() {
            let before = self.pane.top;
            self.scroll_pane(1);
            if self.pane.top == before {
                break;
            }
        }
        self.point_at_row(Some(next));
    }

    /// A key while the pane has the keyboard. False if it is for the text.
    pub(super) fn pane_key(&mut self, key: u32, shift: bool) -> Result<bool> {
        let (at, last) = (self.pane.at.unwrap_or(0), self.pane.rows.len().saturating_sub(1));
        let page = (self.pane_room().h / 20 - 1).max(1) as usize;
        match key {
            form::UP if at > 0 => self.step_pane(at - 1, false),
            form::DOWN => self.step_pane(at + 1, true),
            form::PAGE_UP => self.step_pane(at.saturating_sub(page), true),
            form::PAGE_DOWN => self.step_pane((at + page).min(last), false),
            form::HOME => self.step_pane(0, true),
            form::END => self.step_pane(last, false),
            form::LEFT | form::RIGHT => {
                let now = TASKS.iter().position(|t| t.0 == self.pane.task).unwrap_or(0);
                let next = (now + if key == form::RIGHT { 1 } else { TASKS.len() - 1 }) % TASKS.len();
                self.show_pane(Some(TASKS[next].0));
                self.enter_pane();
            }
            form::ENTER | form::PAD_ENTER | 0x20 => self.press_row(at)?,
            // Shift+F10 and the menu key.
            form::F10 if shift => self.row_menu(at),
            0xff67 => self.row_menu(at),
            form::ESCAPE | form::F6 => self.leave_pane(),
            form::UP => {}
            _ => {
                // Shift alone is the start of a letter.
                if !(0xffe1..=0xffee).contains(&key) {
                    self.leave_pane();
                }
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ---- Pointer ----

    pub(super) fn point_at_row(&mut self, row: Option<usize>) {
        if row == self.pane.at {
            return;
        }
        for i in [self.pane.at, row].into_iter().flatten() {
            self.mark(self.row_rect(i));
        }
        self.pane.at = row;
    }

    pub(super) fn hover_pane(&mut self, x: i32, y: i32) {
        if !self.pane.keyed {
            self.point_at_row(self.row_at(x, y));
        }
    }

    /// A click in the pane. False if it was elsewhere.
    pub(super) fn click_pane(&mut self, x: i32, y: i32) -> Result<bool> {
        let r = self.pane_rect();
        self.leave_pane();
        if !r.has(x, y) {
            return Ok(false);
        }
        let room = self.pane_room();
        if y < r.y + BAR {
            if x >= r.right() - BAR {
                self.show_pane(None);
            } else {
                let entries = self.entries(TASK_MENU);
                self.show_menu(None, entries, r.x, r.y + BAR);
            }
        } else if y < room.y || y >= room.bottom() {
            self.scroll_pane(if y < room.y { -3 } else { 3 });
        } else if let Some(i) = self.row_at(x, y) {
            if x >= r.right() - MORE && self.pane.rows[i].menu().is_some() {
                self.row_menu(i);
            } else {
                self.press_row(i)?;
            }
        }
        Ok(true)
    }

    /// Put the cursor at the start of the block of a heading.
    fn jump(&mut self, block: usize) -> Result<()> {
        let at = Pos::body(block, 0);
        if self.s.doc.para_at(&at).is_some() {
            self.s.sel.anchor = at.clone();
            self.s.sel.focus = at;
            self.leave_pane();
            self.follow = true;
        }
        Ok(())
    }

    pub(super) fn pane_context(&mut self, x: i32, y: i32) {
        if let Some(i) = self.row_at(x, y) {
            self.row_menu(i);
        }
    }

    fn row_menu(&mut self, index: usize) {
        let Some(row) = self.pane.rows.get(index).cloned() else { return };
        let Some(items) = row.menu() else { return };
        let r = self.row_rect(index);
        self.pane.picked = Some(row);
        let entries = self.entries(items);
        self.show_menu(None, entries, r.x, r.bottom());
    }

    fn press_row(&mut self, index: usize) -> Result<()> {
        let Some(act) = self.pane.rows.get(index).map(|r| r.act.clone()).filter(|a| !a.is_empty()) else { return Ok(()) };
        if act.starts_with("ui:pane:") {
            return self.act(&act);
        }
        // A document to work on takes the place of the pane that offered it.
        if self.pane.task == Task::New {
            self.show_pane(None);
        }
        self.leave_pane();
        self.act(&act)
    }

    // ---- Painting ----

    pub(super) fn draw_pane(&mut self) {
        let r = self.pane_rect();
        let room = self.pane_room();
        self.c.fill(r, MENU);
        let bar = R::new(r.x, r.y, r.w, BAR);
        self.c.fill(bar, FACE);
        let title = TASKS.iter().find(|t| t.0 == self.pane.task).map_or("", |t| t.1);
        self.c.styled(bar.x + EDGE + 1, bar.y + 2, tr(title), INK, true);
        self.c.arrow(bar.right() - BAR - 8, bar.y + BAR / 2, 1, INK);
        let (cx, cy) = (bar.right() - BAR / 2 - 1, bar.y + BAR / 2);
        for i in -3..=3 {
            self.c.fill(R::new(cx + i, cy + i, 2, 1), INK);
            self.c.fill(R::new(cx + i, cy - i, 2, 1), INK);
        }
        self.c.fill(R::new(bar.x, bar.bottom() - 1, bar.w, 1), RULE);
        for i in self.pane.top..self.pane.rows.len() {
            let row = self.row_rect(i);
            if row.empty() {
                break;
            }
            self.draw_row(i, row);
        }
        if self.pane_scrolls() {
            let more = self.row_rect(self.pane.rows.len() - 1).h < self.pane.rows.last().map_or(0, Row::height);
            for (y, dir, live) in [(room.y - STRIP, -1, self.pane.top > 0), (room.bottom(), 1, more)] {
                let strip = R::new(r.x, y, r.w, STRIP);
                self.c.fill(strip, FACE);
                self.c.arrow(strip.x + strip.w / 2, y + STRIP / 2, dir, if live { INK } else { RULE });
            }
        }
        self.c.fill(R { w: 1, ..r }, SHADE);
    }

    fn draw_row(&mut self, index: usize, r: R) {
        let old = self.c.clip(self.c.clipped(r));
        let row = &self.pane.rows[index];
        // As tall as it is, even if only its top shows.
        let r = R { h: row.height(), ..r };
        let hot = self.pane.at == Some(index);
        let text = row.shown();
        let more = if hot && row.menu().is_some() { MORE } else { 0 };
        let b = R::new(r.x + 3, r.y + 1, r.w - 7, r.h - 2);
        match &row.look {
            Look::Head => {
                self.c.styled(r.x + EDGE, r.y + 6, text, INK, true);
                self.c.fill(R::new(r.x + EDGE, r.bottom() - 2, r.w - 2 * EDGE, 1), RULE);
            }
            Look::Note => self.c.text_in(R::new(r.x + EDGE, r.y, r.w - EDGE, r.h), text, SHADE),
            Look::Link(icon) => {
                if hot {
                    self.c.lit(b, HOT);
                }
                self.c.icon(b.x + 3, b.y + 1, icon, false, false);
                self.c.text_in(R::new(b.x + 24, b.y, b.w - 26, b.h), text, SELECT);
            }
            Look::Style(now, letters) => {
                match (hot, now) {
                    (true, _) => self.c.lit(b, HOT),
                    (_, true) => self.c.lit(b, CHECKED),
                    _ => {}
                }
                self.c.text_in(R::new(b.x + 5, b.y, b.w - 24 - more, b.h), text, INK);
                if more == 0 {
                    self.c.text(b.right() - 14, b.y, if *letters { "a" } else { "¶" }, SHADE);
                }
            }
            Look::Comment { reply, done, .. } => {
                let b = if *reply { R::new(b.x + 10, b.y, b.w - 10, b.h) } else { b };
                self.c.fill(b, LIGHT);
                if hot {
                    self.c.lit(b, HOT)
                } else {
                    self.c.edge(b, RULE, RULE)
                }
                let mut lines = text.lines();
                let author = lines.next().unwrap_or_default();
                let author = if *done { fill(tr("{0} (done)"), &[author]) } else { author.to_owned() };
                let room = |y: i32| R::new(b.x + 5, y, b.w - 8 - more, 17);
                let old = self.c.clip(self.c.clipped(room(b.y + 2)));
                self.c.styled(b.x + 5, b.y + 2, &author, if *done { SHADE } else { INK }, true);
                self.c.clip(old);
                for (i, line) in lines.enumerate() {
                    self.c.text_in(room(b.y + 2 + 17 * (i as i32 + 1)), line, if *done { SHADE } else { INK });
                }
            }
            Look::Clip => {
                self.c.fill(b, LIGHT);
                if hot {
                    self.c.lit(b, HOT)
                } else {
                    self.c.edge(b, RULE, RULE)
                }
                let (first, second) = two_lines(text);
                for (line, y) in [(first, b.y + 1), (second, b.y + 18)] {
                    self.c.text_in(R::new(b.x + 5, y, b.w - 8 - more, 17), line, INK);
                }
            }
        }
        if more > 0 {
            self.c.arrow(b.right() - 9, b.y + b.h / 2, 1, INK);
        }
        self.c.clip(old);
    }

    /// A new document with everything `path` holds, which stays as it is.
    pub(super) fn copy_document(&mut self, path: &std::path::Path) {
        let made = path.to_str().ok_or("That file name is not valid text".to_owned());
        match made.and_then(|p| dialogs::run(&mut self.s, "file.newFromTemplate", &json!({"path": p, "replaceBlank": true}))) {
            Ok(_) => {
                if !dialogs::has_type(path, &dialogs::TEMPLATES) {
                    self.s.doc.settings.attached_template = None;
                }
                self.follow = true;
                self.arrange();
            }
            Err(e) => self.fail(&e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::canvas::Canvas;

    fn comments(s: &Session) -> Value {
        // Listing is a pure command, but running one takes the session to write.
        let mut s = Session::new(s.doc.clone());
        s.run("review.comments", &json!({})).unwrap()
    }

    fn session() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": "Surat undangan"})).unwrap();
        s
    }

    fn acts(s: &Session, task: Task, all: bool) -> Vec<String> {
        rows(s, task, all, &["/a/surat.docx".into()], "Normal", &comments(s)).into_iter().map(|r| r.act).filter(|a| !a.is_empty()).collect()
    }

    #[test]
    fn every_entry_does_something_the_engine_knows() {
        let mut s = session();
        let copy = |s: &mut Session| {
            s.run("edit.clearClipboard", &json!({})).unwrap();
            s.run("select.all", &json!({})).unwrap();
            s.run("edit.copy", &json!({})).unwrap();
        };
        copy(&mut s);
        for task in TASKS {
            for act in acts(&s, task.0, true).iter().filter(|a| !a.starts_with("ui:")) {
                copy(&mut s);
                let (id, params) = crate::desk::menu::parse(act);
                s.run(id, &params).unwrap_or_else(|e| panic!("{act}: {e}"));
            }
        }
    }

    #[test]
    fn comments_are_listed_with_their_replies_and_lead_to_their_place() {
        let mut s = session();
        s.run("select.all", &json!({})).unwrap();
        s.run("review.newComment", &json!({"text": "Cek tanggalnya"})).unwrap();
        let id = comments(&s)[0]["id"].clone();
        s.run("review.reply", &json!({"id": id, "text": "Sudah"})).unwrap();
        s.run("review.resolveComment", &json!({"id": id})).unwrap();
        let shown: Vec<_> =
            rows(&s, Task::Comments, false, &[], "", &comments(&s)).into_iter().filter(|r| matches!(r.look, Look::Comment { .. })).collect();
        assert!(matches!(shown[0].look, Look::Comment { reply: false, done: true, .. }), "{}", shown[0].text);
        assert!(shown[0].text.ends_with("Cek tanggalnya") && matches!(shown[1].look, Look::Comment { reply: true, .. }));
        let (command, params) = crate::desk::menu::parse(&shown[0].act);
        s.run("select.collapse", &json!({})).ok();
        s.run(command, &params).unwrap();
    }

    #[test]
    fn a_mail_merge_offers_its_steps_and_makes_one_letter_each() {
        let mut s = session();
        let listed = |s: &Session| acts(s, Task::Merge, false);
        assert_eq!(listed(&s), ["ui:recipients"]);
        s.run("mailings.recipients", &json!({"csv": "Nama,Kota\nSari,Palu\nBudi,Makassar\n"})).unwrap();
        let insert = listed(&s).into_iter().find(|a| a.contains("Nama")).unwrap();
        let (command, params) = crate::desk::menu::parse(&insert);
        s.run(command, &params).unwrap();
        s.run("mailings.finish", &json!({})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        let text = s.selected_text();
        assert!(text.contains("Sari") && text.contains("Budi"), "{text}");
    }

    #[test]
    fn a_long_comment_is_broken_and_cut() {
        let lines = wrap("satu dua tiga empat\nlima", 10);
        assert_eq!(lines, ["satu dua", "tiga empat", "lima"]);
        let long = wrap(&"kata ".repeat(200), 10);
        assert_eq!(long.len(), COMMENT_LINES - 1);
        assert!(long.iter().all(|l| l.chars().count() <= 11) && long.last().unwrap().ends_with('…'));
    }

    #[test]
    fn a_new_style_is_listed_without_showing_all() {
        let mut s = session();
        let before = acts(&s, Task::Styles, false);
        s.run("styles.create", &json!({"name": "Kop \"surat\""})).unwrap();
        let after = acts(&s, Task::Styles, false);
        let new: Vec<_> = after.iter().filter(|a| !before.contains(a)).collect();
        assert_eq!(new.len(), 1, "{new:?}");
        assert!(acts(&s, Task::Styles, true).len() > after.len());
    }

    #[test]
    fn the_words_are_translated_and_fit() {
        let words = crate::lang::tests::indonesian();
        let mut c = Canvas::new(1, 1);
        let mut s = session();
        let mut check = |s: &Session, all| {
            for (task, title, _) in TASKS {
                let shown = words.get(title).unwrap_or_else(|| panic!("not translated: {title}"));
                assert!(c.width(shown, true) <= WIDTH - 2 * BAR - EDGE, "{shown}");
                for row in rows(s, task, all, &[], "", &comments(s)).iter().filter(|r| r.word) {
                    let shown = words.get(row.text.as_str()).unwrap_or_else(|| panic!("not translated: {}", row.text));
                    assert!(c.width(shown, row.look == Look::Head) <= WIDTH - 38, "{shown}");
                }
            }
        };
        check(&s, false);
        s.run("select.all", &json!({})).unwrap();
        s.run("edit.copy", &json!({})).unwrap();
        check(&s, true);
    }

    #[test]
    fn a_copied_text_breaks_between_words() {
        assert_eq!(two_lines("Surat"), ("Surat", ""));
        let text = "Dengan hormat kami mengundang Bapak";
        let (a, b) = two_lines(text);
        assert!(a.chars().count() <= CLIP_LINE && format!("{a} {b}") == text, "{a}|{b}");
        let long = "é".repeat(60);
        let (a, b) = two_lines(&long);
        assert_eq!((a.chars().count(), format!("{a}{b}")), (CLIP_LINE, long.clone()));
    }

    #[test]
    fn scrolling_stops_when_the_last_row_shows() {
        let heights = [26, 20, 20, 20, 20];
        assert_eq!(last_top(&heights, 200), 0);
        let top = last_top(&heights, 50);
        assert!(heights[top..].iter().sum::<i32>() <= 50 && heights[top - 1..].iter().sum::<i32>() > 50);
        assert_eq!(last_top(&heights, 5), heights.len());
    }

    #[test]
    fn the_document_map_lists_headings_by_level() {
        let mut s = Session::new(wordcraft_doc::Document::new());
        for (i, (text, style)) in [("Bab", "Heading 1"), ("isi", "Normal"), ("Pasal", "Heading 2")].iter().enumerate() {
            if i > 0 {
                s.run("text.newParagraph", &json!({})).unwrap();
            }
            s.run("text.insert", &json!({"text": text})).unwrap();
            s.run("styles.apply", &json!({"style": style})).unwrap();
        }
        let headings = s.run("link.targets", &json!({})).unwrap();
        let listed: Vec<_> = rows(&s, Task::Map, false, &[], "", &headings).into_iter().map(|r| (r.text, r.act)).collect();
        assert_eq!(listed, [("Bab".to_owned(), "ui:pane:jump:0".to_owned()), ("   Pasal".to_owned(), "ui:pane:jump:2".to_owned())]);
    }
}
