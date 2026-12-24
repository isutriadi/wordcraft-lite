//! Character indices are independent of UTF-8 byte offsets and X11 glyphs.
use std::collections::VecDeque;
use std::ops::Range;

use crate::LIMIT;

struct Change {
    start: usize,
    removed: Vec<char>,
    added: Vec<char>,
}

#[derive(Default)]
pub(super) struct Draft {
    pub text: Vec<char>,
    pub pos: usize,
    anchor: usize,
    pub dirty: bool,
    undo: VecDeque<Change>,
    redo: Vec<Change>,
}

impl Draft {
    pub fn new(text: &str) -> Self {
        Self { text: text.chars().collect(), ..Self::default() }
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.pos)..self.anchor.max(self.pos)
    }

    pub fn go(&mut self, pos: usize, extend: bool) {
        self.pos = pos.min(self.text.len());
        if !extend {
            self.anchor = self.pos;
        }
    }

    pub fn replace(&mut self, added: Vec<char>) -> bool {
        let range = self.selection();
        if self.text.len() - range.len() + added.len() > LIMIT {
            return false;
        }
        let start = range.start;
        let removed = self.text.splice(range, added.iter().copied()).collect();
        self.go(start + added.len(), false);
        self.redo.clear();
        self.undo.push_back(Change { start, removed, added });
        while self.undo.len() > 128 || self.undo.iter().map(|c| c.added.len() + c.removed.len()).sum::<usize>() > LIMIT * 2 {
            self.undo.pop_front();
        }
        self.dirty = true;
        true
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
        self.text.splice(change.start..change.start + old.len(), new.iter().copied());
        self.go(change.start + new.len(), false);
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
    use super::{Draft, LIMIT};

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
    fn wrap_and_preserve_empty_rows() {
        let draft = Draft::new("ab cd\n\n1234\n");
        let lines: Vec<String> = draft.rows(4).iter().map(|r| draft.text[r.clone()].iter().collect()).collect();
        assert_eq!(lines, ["ab ", "cd", "", "1234", ""]);
    }
}
