//! Literal, single-line matching. Positions always count Unicode scalar values.
use super::{Snapshot, Styles, indices, push};
use crate::{Editor, LIMIT};
use eframe::egui::text::{CCursor, CCursorRange, CharIndex};
use eframe::egui::{self, Key, Modifiers, Ui};
use std::borrow::Cow;
use std::ops::Range;

const FIELD_LIMIT: usize = 1024;

#[derive(Default)]
pub(crate) struct Search {
    visible: bool,
    replace: bool,
    focus: bool,
    exact: bool,
    needle: String,
    replacement: String,
    pub(super) reveal: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Next,
    Replace,
    All,
}

// Keep one scalar per input character, even if a Unicode mapping would expand it.
// A folded byte offset is never used to slice the original string.
fn folded(text: &str, exact: bool) -> Cow<'_, str> {
    if exact {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect())
}

fn cursor(range: Range<usize>) -> CCursorRange {
    CCursorRange::two(CCursor::new(CharIndex(range.start)), CCursor::new(CharIndex(range.end)))
}

fn next_hit(text: &str, needle: &str, start: usize) -> Option<Range<usize>> {
    let split = text.char_indices().nth(start).map_or(text.len(), |(i, _)| i);
    let byte = text[split..].find(needle).map(|i| split + i).or_else(|| text.find(needle))?;
    let pos = text[..byte].chars().count();
    Some(pos..pos + needle.chars().count())
}

// Incremental offsets avoid rescanning the prefix or collecting a large list of matches.
fn hits<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
    let width = needle.chars().count();
    let (mut byte, mut pos) = (0, 0);
    text.match_indices(needle).map(move |(i, m)| {
        let start = pos + text[byte..i].chars().count();
        byte = i + m.len();
        pos = start + width;
        start..pos
    })
}

// X11 may send both an Alt shortcut and a printable character. Remove only
// the matching text event immediately following that shortcut, before either field edits it.
fn take_alt(events: &mut Vec<egui::Event>, key: Key, letter: &str) -> bool {
    let mut pressed = false;
    let mut paired = false;
    events.retain(|event| {
        let skip = paired && matches!(event, egui::Event::Text(s) if s.eq_ignore_ascii_case(letter));
        paired = match event {
            egui::Event::Key { key: k, pressed: true, modifiers, .. } => {
                *k == key && modifiers.alt && !modifiers.ctrl && !modifiers.command && !modifiers.shift
            }
            _ => false,
        };
        pressed |= paired;
        !paired && !skip
    });
    pressed
}

impl Editor {
    fn select_hit(&mut self, range: Range<usize>) {
        self.rich.cursor = cursor(range.clone());
        self.fmt = self.rich.styles.get_mut().current(&self.text, range);
        self.search.reveal = true;
        self.focus = true;
    }

    fn find_from(&mut self, start: usize) -> bool {
        let haystack = folded(&self.text, self.search.exact);
        let needle = folded(&self.search.needle, self.search.exact);
        if let Some(hit) = next_hit(&haystack, &needle, start) {
            self.status = if hit.start < start { "Found (wrapped to start)" } else { "Found" }.into();
            self.select_hit(hit);
            true
        } else {
            self.status = "Text not found".into();
            false
        }
    }

    fn search_action(&mut self, action: Action) {
        if self.search.needle.is_empty() {
            self.status = "Enter text to find".into();
            self.search.focus = true;
            return;
        }
        if self.search.needle.contains(['\n', '\r']) || self.search.replacement.contains(['\n', '\r']) {
            self.status = "Use a single line of text".into();
            return;
        }
        let selection = indices(self.rich.cursor);
        if action == Action::Next {
            self.find_from(selection.end);
            return;
        }
        let exact = self.search.exact;
        let needle = folded(&self.search.needle, exact);
        if action == Action::Replace {
            let selected = self.text.chars().skip(selection.start).take(selection.len()).collect::<String>();
            if folded(&selected, exact) != needle {
                self.find_from(selection.end);
                return;
            }
        }
        let all = action == Action::All;
        let haystack = folded(&self.text, exact);
        let count = if all { haystack.matches(needle.as_ref()).count() } else { 1 };
        if count == 0 {
            self.status = "Text not found".into();
            return;
        }
        let width = self.search.replacement.chars().count();
        let old = self.rich.styles.get_mut();
        let size = old.chars.len() - count * needle.chars().count() + count * width;
        if size > LIMIT {
            self.status = "Replacement exceeds 65,536 characters. Nothing changed.".into();
            return;
        }
        let mut result = String::with_capacity(size);
        let mut chars = Vec::with_capacity(size);
        let mut source = self.text.chars();
        let mut offset = 0;
        let mut last = 0..0;
        let matches = hits(&haystack, &needle).take(if all { count } else { 0 }).chain((!all).then_some(selection));
        for hit in matches {
            result.extend(source.by_ref().take(hit.start - offset));
            chars.extend_from_slice(&old.chars[offset..hit.start]);
            last = chars.len()..chars.len() + width;
            result.push_str(&self.search.replacement);
            // Preserve mixed character styles by position. Extra letters extend the final run.
            let styles = &old.chars[hit.clone()];
            for i in 0..width {
                chars.push(styles[i.min(styles.len() - 1)]);
            }
            let _ = source.by_ref().nth(hit.len() - 1);
            offset = hit.end;
        }
        result.extend(source);
        chars.extend_from_slice(&old.chars[offset..]);
        if self.text != result {
            let updated = Styles { chars, paragraphs: old.paragraphs.clone() };
            let styles = std::mem::replace(old, updated);
            let text = std::mem::replace(&mut self.text, result);
            push(&mut self.rich.undo, Snapshot { text, styles, cursor: self.rich.cursor, typing: self.fmt });
            self.rich.redo.clear();
            self.dirty = true;
        }
        self.select_hit(last.clone());
        if all {
            self.status = format!("Replace All: {count} matches");
        } else if !self.find_from(last.end) {
            self.status = "Replaced. No more matches.".into();
        }
    }

    pub(crate) fn open_search(&mut self, replace: bool) {
        let range = indices(self.rich.cursor);
        if !range.is_empty() && range.len() <= FIELD_LIMIT {
            let selected = self.text.chars().skip(range.start).take(range.len()).collect::<String>();
            if !selected.contains(['\n', '\r']) {
                self.search.needle = selected;
            }
        }
        self.search.visible = true;
        self.search.replace = replace;
        self.search.focus = true;
        self.focus = false;
    }

    pub(crate) fn search_bar(&mut self, ui: &mut Ui) {
        if self.picker.is_some() {
            return;
        }
        let ctx = ui.ctx().clone();
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F)) {
            self.open_search(false);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::H)) {
            self.open_search(true);
        }
        let again = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F3));
        if again {
            self.search.visible = true;
        }
        if !self.search.visible {
            return;
        }
        ui.separator();
        let search = &mut self.search;
        let query = egui::Id::unique("lite-find");
        let target = egui::Id::unique("lite-replace");
        let active = ui.memory(|m| m.has_focus(query) || m.has_focus(target));
        let enter = active && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let mut action = (again || enter).then_some(Action::Next);
        let mut close = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if search.replace {
            if ctx.input_mut(|i| take_alt(&mut i.events, Key::W, "w")) {
                search.focus = false;
                ctx.memory_mut(|m| m.request_focus(target));
            }
            if ctx.input_mut(|i| take_alt(&mut i.events, Key::R, "r")) {
                action = Some(Action::Replace);
            }
            if ctx.input_mut(|i| take_alt(&mut i.events, Key::A, "a")) {
                action = Some(Action::All);
            }
        }
        if search.focus {
            let mut state = egui::TextEdit::load_state(&ctx, query).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::select_all_str(&search.needle)));
            egui::TextEdit::store_state(&ctx, query, state);
            ctx.memory_mut(|m| m.request_focus(query));
            search.focus = false;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([80.0, 22.0], egui::Label::new("Find what"));
            let field = egui::TextEdit::singleline(&mut search.needle).id(query).char_limit(FIELD_LIMIT).desired_width(210.0);
            ui.add(field).accessible_name("Find what");
            if ui.button("Find Next    F3").clicked() {
                action = Some(Action::Next);
            }
            ui.checkbox(&mut search.exact, "Match case");
            ui.toggle_value(&mut search.replace, "Replace");
            close |= ui.button("Close    Esc").clicked();
        });
        if search.replace {
            ui.horizontal_wrapped(|ui| {
                ui.add_sized([80.0, 22.0], egui::Label::new("Replace with"));
                let field = egui::TextEdit::singleline(&mut search.replacement).id(target).char_limit(FIELD_LIMIT).desired_width(210.0);
                ui.add(field).accessible_name("Replace with").on_hover_text("Focus replacement (Alt+W)");
                if ui.button("Replace    Alt+R").clicked() {
                    action = Some(Action::Replace);
                }
                if ui.button("Replace All    Alt+A").clicked() {
                    action = Some(Action::All);
                }
            });
        }
        if close {
            search.visible = false;
            self.focus = true;
            ctx.request_repaint();
        } else if let Some(action) = action {
            self.search_action(action);
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, Editor, LIMIT, Styles, cursor, indices};
    use crate::rich::Rich;
    use crate::{Format, Result};
    use eframe::egui::Align;

    fn draft(text: &str, needle: &str, replacement: &str) -> Editor {
        let mut e = Editor { text: text.into(), rich: Rich::new(Styles::uniform(text, Format::default())), ..Editor::default() };
        e.search.needle = needle.into();
        e.search.replacement = replacement.into();
        e
    }

    #[test]
    fn alt_command_does_not_insert_a_letter_or_swallow_normal_typing() {
        use eframe::egui::{Event, Key, Modifiers};
        let key = Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::ALT };
        let mut events = vec![Event::Text("before".into()), key, Event::Text("a".into()), Event::Text("after".into())];
        assert!(super::take_alt(&mut events, Key::A, "a"));
        assert!(matches!(&events[..], [Event::Text(a), Event::Text(b)] if a == "before" && b == "after"));
        assert!(!super::take_alt(&mut events, Key::A, "a"));
    }

    #[test]
    fn find_wraps_with_case_and_unicode_offsets() {
        let mut e = draft("🍎 CAFÉ\ncafé", "café", "");
        e.search_action(Action::Next);
        assert_eq!(indices(e.rich.cursor), 2..6);
        e.search_action(Action::Next);
        assert_eq!(indices(e.rich.cursor), 7..11);
        e.search_action(Action::Next);
        assert_eq!(indices(e.rich.cursor), 2..6);
        e.search.exact = true;
        e.search_action(Action::Next);
        assert_eq!(indices(e.rich.cursor), 7..11);
        e.search.needle = "missing".into();
        e.search_action(Action::Next);
        assert_eq!(indices(e.rich.cursor), 7..11);
        assert!(!e.dirty && e.rich.undo.is_empty());
    }

    #[test]
    fn replace_selects_before_changing_and_advances() {
        let mut e = draft("a abab", "ab", "x");
        e.rich.cursor = cursor(0..1);
        e.search_action(Action::Replace);
        assert_eq!(e.text, "a abab");
        assert_eq!(indices(e.rich.cursor), 2..4);
        e.search_action(Action::Replace);
        assert_eq!(e.text, "a xab");
        assert_eq!(indices(e.rich.cursor), 3..5);
        e.search.replacement.clear();
        e.search_action(Action::Replace);
        assert_eq!(e.text, "a x");
        assert_eq!(indices(e.rich.cursor), 3..3);
    }

    #[test]
    fn all_keeps_runs_and_paragraphs_through_docx_undo_and_redo() -> Result<()> {
        let text = "Pi\nPi!";
        let mut e = draft(text, "pi", "Été");
        let style = e.rich.styles.get_mut();
        style.chars[0].bold = true;
        style.chars[1].italic = true;
        style.chars[3].underline = true;
        style.chars[4].underline = true;
        style.paragraphs[0].align = Align::Center;
        e.rich.cursor = cursor(3..5);
        e.search_action(Action::All);
        assert_eq!(e.text, "Été\nÉté!");
        let bytes = wordcraft_docx::write(&e.rich.styles.get_mut().document(&e.text))?;
        let doc = wordcraft_docx::read(&bytes)?;
        let styles = Styles::import(&doc, &e.text).ok_or("missing runs")?;
        assert_eq!(styles.paragraphs, [Align::Center, Align::Min].map(crate::rich::Para::new));
        assert!(styles.chars[0].bold && styles.chars[1].italic && styles.chars[2].italic);
        assert!(styles.chars[4..7].iter().all(|c| c.underline));
        assert!(!styles.chars[7].underline);
        assert!(e.rich.restore(&mut e.text, &mut e.fmt, false));
        assert_eq!(e.text, text);
        assert_eq!(indices(e.rich.cursor), 3..5);
        assert!(e.rich.styles.get_mut().chars[1].italic);
        assert!(e.rich.undo.is_empty());
        assert!(e.rich.restore(&mut e.text, &mut e.fmt, true));
        assert_eq!(e.text, "Été\nÉté!");
        Ok(())
    }

    #[test]
    fn replacement_is_bounded_and_does_not_search_its_own_output() {
        let mut e = draft(&"a".repeat(LIMIT), "a", "aa");
        e.search_action(Action::All);
        assert_eq!(e.text.len(), LIMIT);
        assert!(!e.dirty && e.rich.undo.is_empty());
        e.search.needle.clear();
        e.search_action(Action::All);
        assert!(!e.dirty && e.rich.undo.is_empty());
        e.search.needle = "aa".into();
        e.search.replacement = "a".into();
        e.search_action(Action::All);
        assert_eq!(e.text, "a".repeat(LIMIT / 2));
        e.search.needle = "a".into();
        e.search.replacement = "aa".into();
        e.search_action(Action::All);
        assert_eq!(e.text, "a".repeat(LIMIT));
        e.search.replacement.clear();
        e.search_action(Action::All);
        assert!(e.text.is_empty() && e.rich.styles.get_mut().chars.is_empty());
    }
}
