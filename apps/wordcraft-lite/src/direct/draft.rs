//! Character indices are independent of UTF-8 byte offsets and X11 glyphs.
use std::collections::VecDeque;
use std::ops::Range;

use crate::{Format, LIMIT, Styles};

// Two independent flags per character, kept out of the heavyweight document model.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Mark(u8);

impl Mark {
    pub const BOLD: Self = Self(1);
    pub const UNDERLINE: Self = Self(2);

    pub fn has(self, flag: Self) -> bool {
        self.0 & flag.0 != 0
    }

    fn from_format(format: &Format) -> Self {
        Self(u8::from(format.bold) | (u8::from(format.underline) << 1))
    }
}

#[derive(Clone, Default)]
pub(super) struct Fragment {
    pub text: Vec<char>,
    marks: Vec<Mark>,
}

#[derive(Clone, Copy)]
struct Cursor {
    pos: usize,
    anchor: usize,
    typing: Mark,
}

struct Change {
    start: usize,
    removed: Fragment,
    added: Fragment,
    before: Cursor,
    after: Cursor,
}

#[derive(Default)]
pub(super) struct Draft {
    pub text: Vec<char>,
    pub marks: Vec<Mark>,
    pub pos: usize,
    typing: Mark,
    anchor: usize,
    pub dirty: bool,
    undo: VecDeque<Change>,
    redo: Vec<Change>,
}

impl Draft {
    pub fn new(text: &str) -> Self {
        let text: Vec<char> = text.chars().collect();
        Self { marks: vec![Mark::default(); text.len()], text, ..Self::default() }
    }

    pub fn import(text: &str, styles: &Styles) -> Self {
        let mut draft = Self::new(text);
        for (mark, fmt) in draft.marks.iter_mut().zip(styles.formats()) {
            *mark = Mark::from_format(fmt);
        }
        draft.go(0, false);
        draft
    }

    pub fn styles(&self, text: &str) -> Styles {
        let mut styles = Styles::uniform(text, Format::default());
        for (fmt, mark) in styles.formats_mut().iter_mut().zip(&self.marks) {
            fmt.bold = mark.has(Mark::BOLD);
            fmt.underline = mark.has(Mark::UNDERLINE);
        }
        styles
    }

    fn cursor(&self) -> Cursor {
        Cursor { pos: self.pos, anchor: self.anchor, typing: self.typing }
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.pos)..self.anchor.max(self.pos)
    }

    pub fn go(&mut self, pos: usize, extend: bool) {
        self.pos = pos.min(self.text.len());
        if !extend {
            self.anchor = self.pos;
        }
        let at = self.selection().start;
        let index = if self.anchor != self.pos || at == 0 || self.text[at - 1] == '\n' { at } else { at - 1 };
        self.typing = self.marks.get(index).copied().unwrap_or_default();
    }

    pub fn active(&self) -> Mark {
        self.marks[self.selection()].iter().copied().reduce(|a, b| Mark(a.0 & b.0)).unwrap_or(self.typing)
    }

    pub fn toggle(&mut self, flag: Mark) {
        let range = self.selection();
        if range.is_empty() {
            self.typing.0 ^= flag.0;
            return;
        }
        let before = self.cursor();
        let start = range.start;
        let clear = self.active().has(flag);
        let marks = &mut self.marks[range];
        let removed = Fragment { marks: marks.to_vec(), ..Fragment::default() };
        for mark in marks.iter_mut() {
            if clear {
                mark.0 &= !flag.0;
            } else {
                mark.0 |= flag.0;
            }
        }
        self.typing = marks[0];
        let added = Fragment { marks: marks.to_vec(), ..Fragment::default() };
        self.record(Change { start, removed, added, before, after: self.cursor() });
    }

    pub fn copy(&self) -> Fragment {
        Fragment { text: self.text[self.selection()].to_vec(), marks: self.marks[self.selection()].to_vec() }
    }

    pub fn replace(&mut self, text: Vec<char>) -> bool {
        self.paste(Fragment { marks: vec![self.typing; text.len()], text })
    }

    pub fn paste(&mut self, added: Fragment) -> bool {
        let range = self.selection();
        if self.text.len() - range.len() + added.text.len() > LIMIT {
            return false;
        }
        let before = self.cursor();
        let start = range.start;
        let text = self.text.splice(range.clone(), added.text.iter().copied()).collect();
        let marks = self.marks.splice(range, added.marks.iter().copied()).collect();
        self.go(start + added.text.len(), false);
        if let Some(last) = added.marks.last() {
            self.typing = *last;
        }
        self.record(Change { start, removed: Fragment { text, marks }, added, before, after: self.cursor() });
        true
    }

    fn record(&mut self, change: Change) {
        self.redo.clear();
        self.undo.push_back(change);
        while self.undo.len() > 128 || self.undo.iter().map(|c| c.added.marks.len() + c.removed.marks.len()).sum::<usize>() > LIMIT * 2 {
            self.undo.pop_front();
        }
        self.dirty = true;
    }

    pub fn erase(&mut self, backwards: bool) {
        if self.selection().is_empty() {
            self.go(if backwards { self.pos.saturating_sub(1) } else { self.pos + 1 }, true);
        }
        if !self.selection().is_empty() {
            self.replace(Vec::new());
        }
    }

    pub fn history(&mut self, redo: bool) {
        let Some(change) = (if redo { self.redo.pop() } else { self.undo.pop_back() }) else {
            return;
        };
        let (old, new) = if redo { (&change.removed, &change.added) } else { (&change.added, &change.removed) };
        // Pure formatting changes carry no characters, only the affected flags.
        let start = change.start;
        self.text.splice(start..start + old.text.len(), new.text.iter().copied());
        self.marks.splice(start..start + old.marks.len(), new.marks.iter().copied());
        let cursor = if redo { change.after } else { change.before };
        self.pos = cursor.pos;
        self.anchor = cursor.anchor;
        self.typing = cursor.typing;
        self.dirty = true;
        if redo {
            self.undo.push_back(change);
        } else {
            self.redo.push(change);
        }
    }

    // Every logical line has a caret position, including empty and trailing lines.
    pub fn rows(&self, columns: usize) -> Vec<Range<usize>> {
        let mut rows = Vec::new();
        let mut start = 0;
        while start < self.text.len() {
            let end = (start + columns).min(self.text.len());
            let span = &self.text[start..end];
            if let Some(i) = span.iter().position(|c| *c == '\n') {
                rows.push(start..start + i);
                start += i + 1;
            } else if self.text.get(end) == Some(&'\n') {
                rows.push(start..end);
                start = end + 1;
            } else if end < self.text.len() {
                let next = span.iter().rposition(|c| *c == ' ').map_or(end, |i| start + i + 1);
                rows.push(start..next);
                start = next;
            } else {
                break;
            }
        }
        rows.push(start..self.text.len());
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::{Draft, LIMIT, Mark};

    #[test]
    fn replace_backwards_selection_without_losing_unicode() {
        let mut draft = Draft::new("aé水x");
        draft.go(3, false);
        draft.go(1, true);
        assert!(draft.replace(vec!['b']));
        assert_eq!(draft.text, ['a', 'b', 'x']);
        draft.history(false);
        assert_eq!(draft.text, ['a', 'é', '水', 'x']);
        draft.history(true);
        assert_eq!(draft.pos, 2);
        assert!(!draft.replace(vec!['q'; LIMIT]));
        assert_eq!(draft.text, ['a', 'b', 'x']);
    }

    #[test]
    fn backwards_mixed_format_selection_and_paste() {
        let mut d = Draft::new("aé水b");
        d.go(3, false);
        d.go(2, true);
        d.toggle(Mark::UNDERLINE);
        d.go(1, true);
        d.toggle(Mark::BOLD);
        let clip = d.copy();
        d.history(false);
        assert_eq!(d.selection(), 1..3);
        assert_eq!(d.marks[2], Mark::UNDERLINE);
        assert_eq!(d.marks[1], Mark::default());
        d.history(true);
        d.go(0, false);
        assert!(d.paste(clip));
        assert_eq!(d.text, ['é', '水', 'a', 'é', '水', 'b']);
        assert_eq!(&d.marks[0..2], &d.marks[3..5]);
        assert!(d.marks[1].has(Mark::BOLD) && d.marks[1].has(Mark::UNDERLINE));
        d.go(0, true);
        d.toggle(Mark::UNDERLINE);
        assert!(d.active().has(Mark::UNDERLINE));
        d.toggle(Mark::UNDERLINE);
        assert_eq!(d.marks[..2], [Mark::BOLD, Mark::BOLD]);
    }

    #[test]
    fn typing_style_and_docx_survive_delete_undo_and_reopen() -> crate::Result<()> {
        let mut d = Draft::default();
        d.toggle(Mark::BOLD);
        assert!(!d.dirty);
        d.replace("Café".chars().collect());
        d.toggle(Mark::BOLD);
        d.replace(vec!['\n']);
        d.toggle(Mark::UNDERLINE);
        d.replace("Surat".chars().collect());
        d.go(2, false);
        d.go(7, true);
        d.erase(false);
        d.history(false);
        let text: String = d.text.iter().collect();
        assert_eq!(text, "Café\nSurat");
        let bytes = wordcraft_docx::write(&d.styles(&text).document(&text))?;
        let doc = wordcraft_docx::read(&bytes)?;
        let imported = crate::Styles::import(&doc, &text).ok_or("lost document runs")?;
        let reopened = Draft::import(&text, &imported);
        assert_eq!(reopened.marks[..4], [Mark::BOLD; 4]);
        assert_eq!(reopened.marks[5..], [Mark::UNDERLINE; 5]);
        Ok(())
    }

    #[test]
    fn wrap_and_preserve_empty_rows() {
        let draft = Draft::new("ab cd\n\n1234\n");
        let lines: Vec<String> = draft.rows(4).iter().map(|r| draft.text[r.clone()].iter().collect()).collect();
        assert_eq!(lines, ["ab ", "cd", "", "1234", ""]);
    }
}
