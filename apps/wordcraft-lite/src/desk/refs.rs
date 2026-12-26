//! Dialogs for citations, the bibliography style and the index.

use serde_json::{Value, json};
use wordcraft_engine::Session;

use super::dialogs::{Reply, run, value_of};
use super::form::{Field, Form};
use crate::lang::tr;

const KINDS: [(&str, &str); 6] = [
    ("Book", "book"),
    ("Journal article", "article"),
    ("Website", "website"),
    ("Report", "report"),
    ("Conference paper", "conference"),
    ("Other", "other"),
];
const TEXTS: [(&str, &str); 8] = [
    ("author", "Author"),
    ("title", "Title"),
    ("year", "Year"),
    ("publisher", "Publisher"),
    ("city", "City"),
    ("journal", "Journal"),
    ("volume", "Volume"),
    ("url", "URL"),
];
const STYLES: [&str; 12] = [
    "APA",
    "Chicago",
    "GB/T 7714",
    "GOST (name sort)",
    "GOST (title sort)",
    "Harvard (Anglia)",
    "IEEE",
    "ISO 690 (author-date)",
    "ISO 690 (numerical)",
    "MLA",
    "SIST02",
    "Turabian",
];

pub(super) fn form(s: &Session, name: &str) -> Option<Form> {
    let ok = &["OK", "Cancel"];
    Some(match name {
        "citation" => citation(s),
        "citeStyle" => {
            let now = STYLES.iter().find(|x| **x == s.bib_style).copied().unwrap_or("APA");
            let mut style = Field::choice("paper", "Style", STYLES.iter().map(|x| (*x).to_owned()).collect(), now);
            style.list.words = false;
            Form::new("citeStyle", "Citation Style", vec![style], ok)
        }
        "bibliography" => Form::new("bibliography", "Bibliography", vec![Field::text("title", "Title", tr("References"))], ok),
        "markIndex" => {
            let fields = vec![
                Field::text("text", "Entry", s.selected_text().trim()),
                Field::text("name", "Subentry", ""),
                Field::check("all", "Mark all", false),
            ];
            Form::new("markIndex", "Index Entry", fields, ok)
        }
        "index" => {
            let columns = ["1", "2", "3", "4"].map(str::to_owned).to_vec();
            let fields = vec![
                Field::choice("columns", "Columns", columns, "1"),
                Field::check("headings", "Letter headings", true),
                Field::check("right", "Right-align numbers", false),
            ];
            Form::new("index", "Index", fields, ok)
        }
        _ => return None,
    })
}

fn citation(s: &Session) -> Form {
    let mut sources = vec![tr("(New source)").to_owned()];
    sources.extend(s.doc.sources.iter().map(|x| {
        let who = if x.corporate.is_empty() { &x.author } else { &x.corporate };
        format!("{}: {who} {}", x.tag, x.title)
    }));
    let new = sources.first().cloned().unwrap_or_default();
    let mut source = Field::choice("source", "Source", sources, &new);
    source.list.words = false;
    let mut fields = vec![source, Field::choice("kind", "Type", KINDS.iter().map(|k| k.0.to_owned()).collect(), "Book")];
    fields.extend(TEXTS.iter().map(|&(id, label)| {
        let f = Field::text(id, label, "");
        if matches!(id, "author" | "title" | "url") { f } else { f.half() }
    }));
    fields.push(Field::text("pages", "Cited pages", "").half());
    Form::new("citation", "Citation", fields, &["Insert", "Cancel"])
}

/// The source chosen in the list, if it is not a new one.
fn chosen(s: &Session, f: &mut Form) -> Option<Value> {
    let i = f.field("source")?.list.sel?.checked_sub(1)?;
    serde_json::to_value(s.doc.sources.get(i)?).ok()
}

/// Show the chosen source in the other fields.
pub(super) fn picked(s: &Session, form: &mut Form) {
    let source = chosen(s, form).unwrap_or(Value::Null);
    let part = |key: &str| source[key].as_str().unwrap_or_default().to_owned();
    for (id, _) in TEXTS {
        let mut value = part(id);
        if id == "author" && !part("corporate").is_empty() {
            value = part("corporate");
        }
        if let Some(f) = form.field(id) {
            f.set(value);
        }
    }
    let kind = KINDS.iter().find(|k| k.1 == part("kind")).map_or("Book", |k| k.0);
    if let Some(f) = form.field("kind") {
        f.choose(kind);
    }
}

fn cite(s: &mut Session, f: &Form) -> Reply<()> {
    let sel = f.fields.iter().find(|x| x.id == "source").and_then(|x| x.list.sel).unwrap_or(0);
    let old = sel.checked_sub(1).and_then(|i| s.doc.sources.get(i)).and_then(|x| serde_json::to_value(x).ok());
    let mut source = old.clone().unwrap_or_else(|| json!({}));
    let mut edited = old.is_none();
    for (id, _) in TEXTS {
        // A field left as the chosen source filled it is not an edit.
        let now = f.get(id);
        let was = match id {
            "author" => source["corporate"].as_str().filter(|c| !c.is_empty()).or_else(|| source["author"].as_str()),
            _ => source[id].as_str(),
        };
        if now != was.unwrap_or_default().trim() {
            source[id] = json!(now);
            if id == "author" {
                source["corporate"] = json!("");
            }
            edited = true;
        }
    }
    let kind = value_of(&KINDS, &f.get("kind"));
    if old.as_ref().is_none_or(|o| o["kind"].as_str().is_some_and(|k| k != kind && KINDS.iter().any(|x| x.1 == k))) {
        source["kind"] = json!(kind);
        edited = true;
    }
    if old.is_none() && f.get("title").is_empty() && f.get("author").is_empty() {
        return Err(tr("Type the author or the title.").to_owned());
    }
    let mut params = json!({"pages": f.get("pages")});
    if edited {
        params["source"] = source;
    } else {
        params["tag"] = source["tag"].clone();
    }
    run(s, "references.citation", &params)?;
    Ok(())
}

pub(super) fn submit(s: &mut Session, f: &Form) -> Reply<()> {
    match f.name {
        "citation" => cite(s, f)?,
        "citeStyle" => {
            run(s, "references.citationStyle", &json!({"style": f.get("paper")}))?;
        }
        "bibliography" => {
            run(s, "references.bibliography", &json!({"title": f.get("title")}))?;
        }
        "markIndex" => {
            let entry = f.get("text");
            if entry.is_empty() {
                return Err(tr("Type the entry.").to_owned());
            }
            let all = f.get("all") == "true";
            run(s, "references.markEntry", &json!({"entry": entry, "subentry": f.get("name"), "all": all}))?;
        }
        _ => {
            let params = json!({
                "columns": f.get("columns").parse::<u64>().unwrap_or(1),
                "headings": f.get("headings") == "true",
                "rightAlign": f.get("right") == "true",
            });
            run(s, "references.index", &params)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{STYLES, Session, form, json, picked, submit};

    fn session(text: &str) -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": text})).unwrap();
        s
    }

    fn text(s: &Session) -> String {
        s.doc.body.iter().filter_map(|b| b.as_para()).map(|p| format!("{}{:?}", p.text, p.objects)).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_new_source_is_cited_and_listed_and_can_be_cited_again() {
        let mut s = session("Kata. ");
        let mut f = form(&s, "citation").unwrap();
        assert!(submit(&mut s, &f).is_err(), "an empty source is refused");
        for (id, value) in [("author", "Sutan, Ali"), ("title", "Buku Tanah"), ("year", "2001")] {
            f.field(id).unwrap().set(value.into());
        }
        submit(&mut s, &f).unwrap();
        assert_eq!(s.doc.sources.len(), 1);
        let mut f = form(&s, "citation").unwrap();
        f.field("source").unwrap().list.sel = Some(1);
        picked(&s, &mut f);
        assert_eq!(f.get("title"), "Buku Tanah");
        submit(&mut s, &f).unwrap();
        assert_eq!(s.doc.sources.len(), 1, "citing again adds no source");
        s.run("references.bibliography", &json!({})).unwrap();
        assert!(text(&s).contains("Buku Tanah"));
    }

    #[test]
    fn every_listed_style_is_one_the_engine_knows() {
        let mut s = session("a");
        for style in STYLES {
            s.run("references.citationStyle", &json!({"style": style})).unwrap();
            assert_eq!(s.bib_style, style);
        }
    }

    #[test]
    fn a_marked_word_appears_in_the_index() {
        let mut s = session("gerabah ");
        let mut f = form(&s, "markIndex").unwrap();
        assert!(submit(&mut s, &f).is_err());
        f.field("text").unwrap().set("Tanah liat".into());
        submit(&mut s, &f).unwrap();
        let f = form(&s, "index").unwrap();
        submit(&mut s, &f).unwrap();
        assert!(text(&s).contains("Tanah liat"));
    }
}
