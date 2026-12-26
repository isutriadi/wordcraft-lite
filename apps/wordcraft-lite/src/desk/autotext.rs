//! AutoText: pieces of text saved under a name and kept for every document.

use std::path::{Path, PathBuf};

use serde_json::json;
use wordcraft_doc::{AUTO_TEXT_GALLERY, BuildingBlock, Document, StoryRef};
use wordcraft_engine::{Selection, Session, io};

use super::dialogs::{Reply, run};
use super::form::{Field, Form};
use super::keep;
use crate::lang::tr;

/// Where the saved pieces are, as the building blocks of an otherwise empty document.
pub(super) fn file() -> Option<PathBuf> {
    Some(keep::folder()?.join("autotext.docx"))
}

/// The saved pieces. No file yet means none.
fn load(at: &Path) -> Reply<Document> {
    if !at.exists() {
        return Ok(Document::new());
    }
    io::open_path(at)
}

fn save(at: &Path, store: &Document) -> Reply<()> {
    let bytes = io::save_bytes("autotext.docx", store)?;
    let part = at.with_extension("part");
    let written =
        at.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&part, bytes)).and_then(|()| std::fs::rename(&part, at));
    written.map_err(|e| e.to_string())
}

fn entries(store: &Document) -> impl Iterator<Item = &BuildingBlock> {
    store.glossary.iter().filter(|e| e.gallery == AUTO_TEXT_GALLERY)
}

pub(super) fn names(at: &Path) -> Reply<Vec<String>> {
    let mut names: Vec<String> = entries(&load(at)?).map(|e| e.name.clone()).collect();
    names.sort_by_cached_key(|n| n.to_lowercase());
    Ok(names)
}

/// Save the selection as `name`.
pub(super) fn add(s: &Session, at: &Path, name: &str) -> Reply<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(tr("Type a name.").to_owned());
    }
    let (a, b) = s.sel.ordered();
    if a == b {
        return Err(tr("Select the text to save first.").to_owned());
    }
    // The engine saves from a selection, so the piece passes through the store's own text.
    let mut store = Session::new(load(at)?);
    let blank = store.doc.body.clone();
    store.sel = Selection::caret(store.doc.start_of(StoryRef::Body));
    store.doc.insert_fragment(&store.sel.focus.clone(), &s.doc.copy_range(&a, &b)).map_err(|e| e.to_string())?;
    run(&mut store, "select.all", &json!({}))?;
    run(&mut store, "insert.autoText", &json!({"save": name, "in": "document"}))?;
    store.doc.body = blank;
    save(at, &store.doc)
}

/// Put the piece `name` at the caret, over the selection.
pub(super) fn insert(s: &mut Session, at: &Path, name: &str) -> Reply<()> {
    let store = load(at)?;
    let Some(entry) = entries(&store).find(|e| e.name == name) else {
        return Err(tr("Choose an entry.").to_owned());
    };
    let blocks: Vec<_> = entry.blocks.iter().map(|b| (**b).clone()).collect();
    let media = store.media_of_blocks(&blocks);
    s.building_blocks.insert(name.to_owned(), wordcraft_doc::edit::Fragment::new(blocks, Default::default(), media));
    let done = run(s, "insert.autoText", &json!({"insert": name}));
    s.building_blocks.remove(name);
    done.map(drop)
}

fn delete(at: &Path, name: &str) -> Reply<()> {
    let mut store = load(at)?;
    store.glossary.retain(|e| !(e.gallery == AUTO_TEXT_GALLERY && e.name == name));
    save(at, &store)
}

/// Replace a name typed before the caret with its piece. The longest name wins.
pub(super) fn expand(s: &mut Session, at: &Path) -> Reply<()> {
    let caret = s.sel.focus.clone();
    let before = s.doc.para(caret.story, &caret.path).and_then(|p| p.text.get(..caret.off)).unwrap_or_default();
    let found = names(at)?
        .into_iter()
        .filter_map(|name| {
            let start = before.len().checked_sub(name.len())?;
            let typed = before.get(start..)?;
            let alone = before.get(..start)?.chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            (alone && typed.to_lowercase() == name.to_lowercase()).then_some((start, name))
        })
        .min_by_key(|(start, _)| *start);
    let Some((start, name)) = found else {
        return Err(tr("No AutoText entry matches what was typed.").to_owned());
    };
    let mut anchor = caret;
    anchor.off = start;
    s.sel.anchor = anchor;
    insert(s, at, &name)
}

pub(super) fn form(s: &Session, at: &Path) -> Form {
    let (names, message) = match names(at) {
        Ok(names) => (names, String::new()),
        Err(e) => (Vec::new(), e),
    };
    let selected: String = s.selected_text().trim().lines().next().unwrap_or_default().chars().take(32).collect();
    let chosen = (!names.is_empty() && selected.is_empty()).then_some(0);
    let name = chosen.and_then(|i| names.get(i)).cloned().unwrap_or(selected);
    let fields = vec![Field::list("names", names, chosen, 6), Field::text("name", "Name", name)];
    // Enter saves a selection and otherwise inserts.
    let buttons: &[&str] = if s.sel.is_collapsed() { &["Insert", "Add", "Delete", "Close"] } else { &["Add", "Insert", "Delete", "Close"] };
    let mut form = Form::new("autotext", "AutoText", fields, buttons);
    form.message = message;
    form
}

pub(super) fn submit(s: &mut Session, at: &Path, f: &Form, button: usize) -> Reply<()> {
    let name = f.get("name");
    if f.has_button(button, "Insert") {
        insert(s, at, &name)
    } else if f.has_button(button, "Add") {
        add(s, at, &name)
    } else if f.has_button(button, "Delete") {
        delete(at, &name)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Session, add, delete, expand, insert, json, names};

    fn session(text: &str) -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": text})).unwrap();
        s
    }

    fn text(s: &Session) -> String {
        s.doc.body.iter().filter_map(|b| b.as_para()).map(|p| p.text.clone()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_saved_picture_comes_back_with_its_bytes() {
        let at = std::env::temp_dir().join(format!("wordcraft-autotext-picture-{}.docx", std::process::id()));
        std::fs::remove_file(&at).ok();
        let mut s = session("Ttd ");
        s.run("insert.shape", &json!({"kind": "star"})).unwrap();
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpA9gAAAABJRU5ErkJggg==";
        s.run("insert.picture", &json!({"data": png, "name": "a.png"})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        add(&s, &at, "ttd").unwrap();
        let mut other = session("");
        insert(&mut other, &at, "ttd").unwrap();
        assert_eq!(other.doc.media.len(), 1, "the picture travels with the piece");
        std::fs::remove_file(&at).ok();
    }

    #[test]
    fn a_saved_piece_comes_back_in_another_document_and_can_be_deleted() {
        let at = std::env::temp_dir().join(format!("wordcraft-autotext-{}.docx", std::process::id()));
        std::fs::remove_file(&at).ok();
        let mut s = session("Hormat kami,");
        assert!(add(&s, &at, "salam").is_err(), "nothing is selected");
        s.run("select.all", &json!({})).unwrap();
        add(&s, &at, "salam").unwrap();
        add(&s, &at, "salam").unwrap();
        assert_eq!(names(&at).unwrap(), ["salam"], "saving again replaces");

        let mut other = session("Surat. ");
        insert(&mut other, &at, "salam").unwrap();
        assert!(text(&other).contains("Hormat kami,"));
        let mut typed = session("Penutup: SALAM");
        expand(&mut typed, &at).unwrap();
        assert!(text(&typed).contains("Penutup: Hormat kami,"), "{}", text(&typed));
        typed.run("edit.undo", &json!({})).unwrap();
        assert_eq!(text(&typed), "Penutup: SALAM", "one undo brings the name back");
        assert!(expand(&mut session("kesalam"), &at).is_err(), "a name inside a word stays");

        delete(&at, "salam").unwrap();
        assert!(names(&at).unwrap().is_empty());
        std::fs::remove_file(&at).ok();
    }
}
