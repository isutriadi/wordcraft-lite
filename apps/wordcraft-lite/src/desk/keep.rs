//! What outlives the window: copies of unsaved documents, and the list of recent files.
use std::io::{PipeReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Once};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use serde_json::json;
use wordcraft_engine::Session;
use wordcraft_engine::recovery::RecoveryInfo;
use x11rb::connection::Connection;
use x11rb::protocol::Event;

use super::form::{Field, Form};
use super::{App, dialogs};
use crate::Result;
use crate::lang::{fill, tr};

/// Copies are at least this far apart, to spare a slow processor and a memory card.
const SPACING: Duration = Duration::from_secs(60);
/// A copy that is due waits for a pause in the typing, but not for ever.
const PAUSE: Duration = Duration::from_secs(3);
const PATIENCE: Duration = Duration::from_secs(30);
/// Between two looks at whether something is due.
const LOOK: Duration = Duration::from_millis(100);
/// Recent files kept, as many as the menu shows.
pub(super) const RECENT: usize = 4;
/// Longest path the menu shows whole, in characters.
const PATH_CHARS: usize = 40;

pub(super) struct Keep {
    folder: Option<PathBuf>,
    /// Bytes from the thread that writes the copies: it has an answer.
    wake: Option<PipeReader>,
    /// Since when a copy is due.
    due: Option<Instant>,
    looked: Instant,
    /// The last key, click or movement.
    pub input: Instant,
    /// The copies of an earlier run have been offered.
    offered: bool,
    error: String,
    /// What was asked of the thread: the name of the copy to open, or none to delete one.
    asked: Option<Option<String>>,
    /// The copy to delete, once that is confirmed.
    doomed: Option<RecoveryInfo>,
    /// Opened copies and the names their documents had.
    names: Vec<(u64, String)>,
    pub recent: Vec<PathBuf>,
}

/// `$XDG_STATE_HOME/ruztpi-wordcraft`, or the same under `~/.local/state`.
pub(super) fn folder() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p: &PathBuf| p.is_absolute());
    var("XDG_STATE_HOME").or_else(|| Some(var("HOME")?.join(".local/state"))).map(|p| p.join("ruztpi-wordcraft"))
}

impl Keep {
    pub fn new(s: &mut Session) -> Self {
        let folder = folder();
        let started = folder.as_ref().ok_or_else(|| "HOME".to_owned()).and_then(|f| start(s, f.join("recovery")));
        let recent = folder.as_ref().map(|f| read_recent(&f.join("recent"))).unwrap_or_default();
        let (wake, error) = match started {
            Ok(wake) => (Some(wake), String::new()),
            Err(e) => (None, e),
        };
        if !error.is_empty() {
            eprintln!("No recovery copies: {error}");
        }
        let now = Instant::now();
        Self { folder, wake, due: None, looked: now, input: now, offered: false, error, asked: None, doomed: None, names: Vec::new(), recent }
    }

    /// How long nothing needs doing: none without an end, zero when a copy may be written now.
    fn rest(&mut self, s: &Session, now: Instant) -> Option<Duration> {
        let wait = s.recovery_wait()?;
        if wait > LOOK {
            self.due = None;
            return Some(wait);
        }
        let due = *self.due.get_or_insert(now);
        let at = (self.input + PAUSE).min(due + PATIENCE).max(self.looked + LOOK);
        Some(at.saturating_duration_since(now))
    }

    /// The name of the lost document that `id` was opened from.
    pub fn name_of(&self, id: u64) -> Option<&str> {
        self.names.iter().find(|n| n.0 == id).map(|n| n.1.as_str())
    }

    /// Put `path` at the top of the recent files, or take it out. Other windows write the list too.
    pub fn remember(&mut self, path: &Path, keep: bool) {
        let Some(file) = self.folder.as_ref().map(|f| f.join("recent")) else { return };
        self.recent = reorder(read_recent(&file), path, keep);
        let text: String = self.recent.iter().filter_map(|p| p.to_str()).map(|p| format!("{p}\n")).collect();
        let part = file.with_extension("part");
        let written =
            std::fs::create_dir_all(file.with_file_name("")).and_then(|()| std::fs::write(&part, text)).and_then(|()| std::fs::rename(&part, &file));
        if let Err(e) = written {
            eprintln!("Recent files: {e}");
        }
    }
}

/// Start the thread that writes the copies. It answers through the pipe.
fn start(s: &mut Session, root: PathBuf) -> std::result::Result<PipeReader, String> {
    let (reader, writer) = std::io::pipe().map_err(|e| e.to_string())?;
    let nice = Once::new();
    let wake = move || {
        // This runs on that thread, whose turn comes after the typing.
        nice.call_once(|| {
            rustix::process::nice(10).ok();
        });
        (&writer).write_all(&[1]).ok();
    };
    s.enable_recovery(root, Arc::new(wake))?;
    s.space_recovery(SPACING);
    Ok(reader)
}

fn read_recent(file: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().map(PathBuf::from).filter(|p| p.is_absolute()).take(RECENT).collect()
}

fn reorder(mut list: Vec<PathBuf>, path: &Path, keep: bool) -> Vec<PathBuf> {
    list.retain(|p| p != path);
    // One path is one line of the file.
    if keep && path.to_str().is_some_and(|p| !p.contains(['\n', '\r'])) {
        list.insert(0, path.to_path_buf());
    }
    list.truncate(RECENT);
    list
}

/// A path for the menu, with `~` for the home folder and without the middle of a long one.
pub(super) fn short(path: &Path, home: Option<&Path>) -> String {
    let under = home.and_then(|h| path.strip_prefix(h).ok()).map(|p| Path::new("~").join(p));
    let shown = under.as_deref().unwrap_or(path).to_string_lossy().into_owned();
    if shown.chars().count() <= PATH_CHARS {
        return shown;
    }
    let mut name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if name.chars().count() > PATH_CHARS {
        let (start, end): (String, String) =
            (name.chars().take(PATH_CHARS / 2).collect(), name.chars().skip(name.chars().count() - PATH_CHARS / 2).collect());
        name = format!("{start}...{end}");
    }
    let top = if under.is_some() { "~" } else { "" };
    format!("{top}/.../{name}")
}

/// When a copy was written, on this computer's clock.
fn local_time(saved_at: &str) -> String {
    let at = chrono::DateTime::parse_from_rfc3339(saved_at);
    at.map_or_else(|_| saved_at.to_owned(), |t| t.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string())
}

impl App {
    /// The next event, or none when a copy was due or written.
    pub(super) fn wait(&mut self) -> Result<Option<Event>> {
        loop {
            self.win.conn.flush()?;
            if let Some(event) = self.win.conn.poll_for_event()? {
                self.keep.input = Instant::now();
                return Ok(Some(event));
            }
            let rest = self.keep.rest(&self.s, Instant::now());
            if rest == Some(Duration::ZERO) {
                self.tend();
                return Ok(None);
            }
            let limit = rest.and_then(|d| Timespec::try_from(d).ok());
            let mut fds = vec![PollFd::new(self.win.conn.stream(), PollFlags::IN)];
            fds.extend(self.keep.wake.as_ref().map(|w| PollFd::new(w, PollFlags::IN)));
            match poll(&mut fds, limit.as_ref()) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(e.into()),
            }
            if !fds.get(1).is_some_and(|w| !w.revents().is_empty()) {
                continue;
            }
            drop(fds);
            let closed = self.keep.wake.as_mut().is_none_or(|w| !matches!(w.read(&mut [0; 16]), Ok(1..)));
            if closed {
                self.keep.wake = None;
            }
            self.tend();
            return Ok(None);
        }
    }

    /// Take in the thread's answer and give it the next copy to write.
    fn tend(&mut self) {
        self.s.recovery_tick();
        self.keep.looked = Instant::now();
        self.keep.due = None;
        let error = self.s.recovery_error().unwrap_or_default().to_owned();
        if !error.is_empty() && error != self.keep.error {
            self.say(&fill(tr("Recovery copy: {0}"), &[&error]));
        }
        self.keep.error = error;
        if self.s.recovery_busy() {
            return;
        }
        if !self.keep.offered && self.s.recovery_ready() {
            self.keep.offered = true;
            if self.s.recovery_documents().is_empty() {
                return;
            }
            // Never take the keyboard from someone who already types.
            if self.s.dirty || self.popup.is_some() || self.form.is_some() || self.files.is_some() {
                self.say("There are documents to recover. See the File menu.");
            } else {
                self.offer_copies();
            }
            return;
        }
        let Some(asked) = self.keep.asked.take() else { return };
        self.touched = true;
        let opened = asked.filter(|_| self.keep.error.is_empty());
        let told = if opened.is_some() { "Save the recovered document to keep it" } else { "" };
        if let Some(name) = opened {
            self.keep.names.push((self.s.document_id(), name));
            self.follow = true;
            self.arrange();
        }
        if self.s.recovery_documents().is_empty() {
            self.hide();
            self.say(told);
        } else if self.popup.is_none() {
            self.offer_copies();
        }
    }

    /// Show the documents that were lost and still have a copy.
    pub(super) fn offer_copies(&mut self) {
        let items: Vec<String> =
            self.s.recovery_documents().iter().map(|d| format!("{}   {}", lost_name(&d.name), local_time(&d.saved_at))).collect();
        if items.is_empty() {
            return self.say("There are no documents to recover");
        }
        let fields = vec![Field::note(tr("These documents closed without being saved:")), Field::list("list", items, Some(0), 6)];
        self.show(Form::new("recover", "Recover Documents", fields, &["Open", "Delete", "Later"]));
    }

    /// Open the chosen copy, or ask whether to delete it.
    pub(super) fn choose_copy(&mut self, open: bool) {
        let at = self.form.as_mut().and_then(|f| f.field("list")).and_then(|f| f.list.sel);
        let Some(copy) = at.and_then(|i| self.s.recovery_documents().into_iter().nth(i)) else { return };
        if open {
            return self.take_copy(copy, true);
        }
        let lines = [fill(tr("Delete the copy of {0}? It cannot be brought back."), &[&lost_name(&copy.name)])];
        self.keep.doomed = Some(copy);
        self.ask("deleteCopy", "Recover Documents", &lines, &["Cancel", "Delete"]);
    }

    /// Delete the copy asked about, or go back to the list.
    pub(super) fn delete_copy(&mut self, sure: bool) {
        match self.keep.doomed.take().filter(|_| sure) {
            Some(copy) => self.take_copy(copy, false),
            None => self.offer_copies(),
        }
    }

    /// The answer comes to `tend`.
    fn take_copy(&mut self, copy: RecoveryInfo, open: bool) {
        let verb = if open { "restore" } else { "discard" };
        match dialogs::run(&mut self.s, "file.recover", &json!({ verb: copy.id })) {
            Ok(_) => {
                self.keep.asked = Some(open.then(|| lost_name(&copy.name)));
                self.hide();
            }
            Err(e) => self.say(&e),
        }
    }

    /// Open a file of the recent list.
    pub(super) fn open_recent(&mut self, index: usize) {
        let Some(path) = self.keep.recent.get(index).cloned() else { return };
        if !path.is_file() {
            self.keep.remember(&path, false);
            return self.fail(&fill(tr("{0} is no longer there"), &[&path.to_string_lossy()]));
        }
        if let Some(dir) = path.parent() {
            self.dir = dir.to_path_buf();
        }
        self.open(&path);
    }
}

fn lost_name(name: &str) -> String {
    if name == "Untitled draft" { tr("Document").to_owned() } else { name.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::{PATH_CHARS, Path, PathBuf, RECENT, reorder, short};

    #[test]
    fn a_file_is_listed_once_and_the_newest_first() {
        let path = |i: usize| PathBuf::from(format!("/a/{i}.docx"));
        let mut list = Vec::new();
        for i in 0..RECENT + 2 {
            list = reorder(list, &path(i), true);
        }
        assert_eq!((list.len(), &list[0]), (RECENT, &path(RECENT + 1)));
        let list = reorder(list, &path(RECENT), true);
        assert_eq!((list.len(), &list[0]), (RECENT, &path(RECENT)));
        assert_eq!(reorder(list, &path(RECENT), false).len(), RECENT - 1);
        assert!(reorder(Vec::new(), Path::new("/a\nb.docx"), true).is_empty());
    }

    #[test]
    fn long_paths_keep_their_file_name() {
        let home = Some(Path::new("/home/pi"));
        assert_eq!(short(Path::new("/home/pi/surat.docx"), home), "~/surat.docx");
        let deep = short(&Path::new("/home/pi").join("map/".repeat(30)).join("surat.docx"), home);
        assert_eq!(deep, "~/.../surat.docx");
        let long = short(Path::new(&format!("/x/{}.docx", "é".repeat(200))), home);
        assert!(long.chars().count() < PATH_CHARS + 12 && long.ends_with(".docx"), "{long}");
    }
}
