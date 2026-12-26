//! What each dialog asks, and the engine commands its answers become.
use std::path::Path;

use serde_json::{Value, json};
use wordcraft_doc::para::InlineObject;
use wordcraft_engine::Session;
use wordcraft_engine::cmd::objects::selected_or_text_box;
use wordcraft_fonts::FontDb;

use super::objects::{WRAPS, wrap_value};
use crate::lang::{fill, tr};
use std::sync::Arc;
use wordcraft_doc::props::{Border, Rgb, TextColor};
use wordcraft_doc::styles::{Style, StyleKind, StyleSheet};

use super::form::{Field, Form, Sample, number};

pub(super) const RECIPIENTS: [&str; 7] = ["csv", "tsv", "txt", "xlsx", "xlsm", "xls", "ods"];
pub(super) const DOCUMENTS: [&str; 9] = ["docx", "doc", "odt", "rtf", "txt", "md", "html", "htm", "docm"];
pub(super) const TEMPLATES: [&str; 3] = ["dotx", "dot", "ott"];
/// Those Save As offers. DOC files are only read.
pub(super) const SAVED: [&str; 7] = ["docx", "odt", "rtf", "txt", "md", "html", "docm"];
pub(super) const PICTURES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "svg"];
pub(super) const SIZES: [&str; 16] = ["8", "9", "10", "11", "12", "14", "16", "18", "20", "22", "24", "26", "28", "36", "48", "72"];
/// The colours of the dialogs, whose lists show a sample of each.
pub(super) const COLORS: [(&str, &str); 16] = [
    ("Automatic", "auto"),
    ("Black", "000000"),
    ("Blue", "0000FF"),
    ("Turquoise", "00FFFF"),
    ("Bright Green", "00FF00"),
    ("Pink", "FF00FF"),
    ("Red", "FF0000"),
    ("Yellow", "FFFF00"),
    ("White", "FFFFFF"),
    ("Dark Blue", "000080"),
    ("Teal", "008080"),
    ("Green", "008000"),
    ("Violet", "800080"),
    ("Dark Red", "800000"),
    ("Dark Yellow", "808000"),
    ("Gray", "808080"),
];
/// Widths of lines and borders.
pub(super) const WEIGHTS: [&str; 9] = ["0.25 pt", "0.5 pt", "0.75 pt", "1 pt", "1.5 pt", "2.25 pt", "3 pt", "4.5 pt", "6 pt"];
/// Paper names and portrait sizes in points. F4 is 215 x 330 mm, as sold in Indonesia.
const PAPERS: [(&str, f64, f64); 6] = [
    ("A4", 595.3, 841.9),
    ("F4 (215 x 330 mm)", 609.4, 935.4),
    ("Letter", 612.0, 792.0),
    ("Legal", 612.0, 1008.0),
    ("A5", 419.5, 595.3),
    ("A3", 841.9, 1190.6),
];
const DATES: [&str; 8] = ["d MMMM yyyy", "dddd, d MMMM yyyy", "dd/MM/yyyy", "M/d/yyyy", "yyyy-MM-dd", "d MMM yy", "HH:mm", "h:mm AM/PM"];
const SYMBOLS: &str = "©®™§¶†‡•…–—‘’“”«»°±×÷≈≠≤≥∞√∑∫∂∆πµΩαβγδθλσφω←↑→↓↔½¼¾¹²³€£¥¢ƒ♠♣♥♦■□▲▼●○";
const ALIGNS: [(&str, &str); 4] = [("Left", "left"), ("Centered", "center"), ("Right", "right"), ("Justified", "justify")];

pub(super) type Reply<T> = std::result::Result<T, String>;

/// Whether a dialog stays after its button did its work.
#[derive(Debug, PartialEq)]
pub(super) enum Next {
    Close,
    Stay(String),
}

pub(super) fn run(s: &mut Session, id: &str, params: &Value) -> Reply<Value> {
    s.run(id, params).map_err(|e| e.to_string())
}

fn names<const N: usize>(table: &[(&'static str, &'static str); N]) -> Vec<String> {
    table.iter().map(|t| t.0.to_owned()).collect()
}

/// The table's value for a shown name.
pub(super) fn value_of(table: &[(&'static str, &'static str)], name: &str) -> &'static str {
    table.iter().find(|t| t.0 == name).map_or("", |t| t.1)
}

fn name_of(table: &[(&'static str, &'static str)], value: &str) -> &'static str {
    table.iter().find(|t| t.1.eq_ignore_ascii_case(value)).map_or("", |t| t.0)
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

/// Centimetres shown for a length in points.
pub(super) fn cm(pt: &Value) -> f64 {
    pt.as_f64().unwrap_or(0.0) * 2.54 / 72.0
}

pub(super) fn pt(cm: f64) -> f64 {
    cm * 72.0 / 2.54
}

fn flag(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

/// Names of the paragraph styles worth listing.
pub(super) fn styles(s: &mut Session) -> Vec<String> {
    let list = s.run("styles.list", &json!({})).unwrap_or_default();
    let shown = |v: &&Value| v["kind"] == "paragraph" && (v["quick"] == true || v["name"].as_str().is_some_and(|n| n.starts_with("Heading")));
    list.as_array().into_iter().flatten().filter(shown).filter_map(|v| v["name"].as_str().map(str::to_owned)).collect()
}

/// Families for new text. The classic names come first: metric-compatible fonts stand in for them.
pub(super) fn fonts() -> Vec<String> {
    let mut all = strings(&["Times New Roman", "Arial", "Courier New"]);
    let mut rest = FontDb::global().families();
    rest.retain(|f| !all.contains(f) && !f.starts_with('.'));
    rest.sort_unstable_by_key(|f| f.to_lowercase());
    all.append(&mut rest);
    all
}

fn paragraph(s: &mut Session) -> Value {
    s.run("document.paragraph", &json!({})).map(|mut v| v["resolved"].take()).unwrap_or_default()
}

/// The dialog called `name`. Files, messages and unsaved work have their own.
pub(super) fn build(s: &mut Session, name: &str) -> Option<Form> {
    const OK: [&str; 2] = ["OK", "Cancel"];
    let selected = || s.selected_text().lines().next().unwrap_or_default().chars().take(200).collect::<String>();
    Some(match name {
        "font" => font(s),
        "paragraph" => paragraph_form(s),
        "pageSetup" => page_setup(s),
        "find" | "replace" => {
            let mut fields = vec![Field::text("text", "Find what", selected())];
            if name == "replace" {
                fields.push(Field::text("with", "Replace with", ""));
            }
            fields.extend([Field::check("case", "Match case", false), Field::check("word", "Whole words", false)]);
            if name == "find" {
                Form::new("find", "Find", fields, &["Find Next", "Previous", "Close"])
            } else {
                Form::new("replace", "Replace", fields, &["Find Next", "Replace", "Replace All", "Close"])
            }
        }
        "goto" => Form::new("goto", "Go To", vec![Field::text("page", "Page number", "")], &OK),
        "zoom" => Form::new("zoom", "Zoom", vec![Field::text("percent", "Percent", "100")], &OK),
        "table" => {
            let fields = vec![Field::number("cols", "Columns", 5.0), Field::number("rows", "Rows", 2.0)];
            Form::new("table", "Insert Table", fields, &OK)
        }
        "formula" => Form::new("formula", "Formula", vec![Field::text("formula", "Formula", "=SUM(ABOVE)")], &OK),
        "splitCells" => {
            let fields = vec![Field::number("cols", "Columns", 2.0), Field::number("rows", "Rows", 1.0)];
            Form::new("splitCells", "Split Cells", fields, &OK)
        }
        "tableProperties" => {
            let v = s.run("table.properties", &json!({})).ok()?;
            let height = v["row"]["height"].as_f64().map(|h| number(h * 2.54 / 72.0)).unwrap_or_default();
            let fields = vec![
                Field::choice("align", "Table position", strings(&["Left", "Center", "Right"]), ""),
                Field::text("height", "Row height (cm)", height),
                Field::text("width", "Column width (cm)", number(cm(&v["columnWidth"]))),
                Field::choice("valign", "Text in cells", strings(&["Top", "Center", "Bottom"]), ""),
                Field::check("header", "Heading row", flag(&v["row"]["header"])),
                Field::check("split", "Row may break", !flag(&v["row"]["cantSplit"])),
            ];
            Form::new("tableProperties", "Table Properties", fields, &OK)
        }
        "object" => object(s)?,
        "borders" => borders(),
        "columns" => {
            let v = s.run("layout.pageSetup", &json!({})).unwrap_or_default();
            let c = &v["columns"];
            let fields = vec![
                Field::number("count", "Columns", c["count"].as_f64().unwrap_or(1.0)),
                Field::number("space", "Spacing (cm)", cm(&c["space"])),
                Field::check("line", "Line between", flag(&c["separator"])),
            ];
            Form::new("columns", "Columns", fields, &OK)
        }
        "tabs" => super::tabs::build(s),
        "newStyle" => {
            let note = Field::note(tr("It takes the formatting of the text at the cursor."));
            Form::new("newStyle", "New Style", vec![Field::text("name", "Name", ""), note], &OK)
        }
        "pageNumbers" => {
            let fields = vec![
                Field::choice("position", "Position", strings(&["Bottom of page", "Top of page"]), "Bottom of page"),
                Field::choice("align", "Alignment", strings(&["Left", "Center", "Right"]), "Right"),
                Field::check("total", "Page X of Y", false),
            ];
            Form::new("pageNumbers", "Page Numbers", fields, &["OK", "Cancel", "Format..."])
        }
        "pageFormat" => {
            let v = s.run("layout.section", &json!({})).unwrap_or_default();
            let now = NUMBER_FORMATS.iter().find(|f| v["pageNumFormat"] == f.1).map_or(NUMBER_FORMATS[0].0, |f| f.0);
            let start = v["pageNumStart"].as_u64().map(|n| n.to_string()).unwrap_or_default();
            let fields = vec![
                Field::choice("format", "Number format", NUMBER_FORMATS.map(|f| f.0.to_owned()).into(), now),
                Field::text("start", "Start at", start),
                Field::note(tr("Empty: continue from the section before.")),
            ];
            Form::new("pageFormat", "Page Number Format", fields, &OK)
        }
        "lists" => lists(s),
        "crop" => {
            let (_, obj) = selected_or_text_box(s)?;
            let InlineObject::Image { crop, .. } = obj else { return None };
            let mut fields: Vec<Field> =
                CROP.iter().zip(crop).map(|((id, label), v)| Field::number(id, label, (f64::from(v) * 1000.0).round() / 10.0)).collect();
            fields.push(Field::note(tr("The part of the picture cut off each side.")));
            Form::new("crop", "Crop Picture", fields, &OK)
        }
        "watermark" => {
            let now = s.doc.settings.watermark.clone();
            let color = now.as_ref().map(|w| w.color.hex()).unwrap_or_default();
            let color = name_of(&COLORS, &color);
            let fields = vec![
                Field::text("text", "Text", now.as_ref().map_or("", |w| w.text.as_str())),
                Field::choice("color", "Color", names(&COLORS), if color.is_empty() { COLORS[0].0 } else { color }),
                Field::check("diagonal", "Diagonal", now.as_ref().is_none_or(|w| w.diagonal)),
            ];
            Form::new("watermark", "Watermark", fields, &["OK", "Remove", "Cancel"])
        }
        "pageColor" => {
            let now = s.doc.settings.page_color.map(|c| c.hex()).unwrap_or_default();
            let now = name_of(&COLORS, &now);
            let fields = vec![Field::choice("color", "Color", names(&COLORS), if now.is_empty() { COLORS[0].0 } else { now })];
            Form::new("pageColor", "Page Color", fields, &OK)
        }
        "pageBorders" => {
            let fields = vec![
                Field::choice("kind", "Border", strings(&["None", "Box"]), "Box"),
                Field::choice("style", "Line", strings(&["Single", "Double", "Dotted", "Dashed", "Thick", "Triple", "Wave"]), "Single"),
                Field::text("width", "Width (pt)", "1"),
                Field::choice("color", "Color", names(&COLORS), COLORS[0].0),
                Field::choice("applyTo", "Apply to", strings(&["Whole document", "This section"]), "Whole document"),
            ];
            Form::new("pageBorders", "Page Borders", fields, &OK)
        }
        "password" => {
            let note = Field::note(tr("Empty: no password. DOCX and ODT only."));
            let fields = vec![Field::secret("password", "Password"), Field::secret("again", "Type it again"), note];
            Form::new("password", "Password", fields, &OK)
        }
        "envelopes" => {
            let mut fields: Vec<Field> = TO.iter().map(|(id, label)| Field::text(id, label, "")).collect();
            fields.extend(FROM.iter().map(|(id, label)| Field::text(id, label, "")));
            fields.push(Field::choice("paper", "Size", strings(&ENVELOPES), ENVELOPES[0]));
            if !s.merge.rows.is_empty() {
                fields.push(Field::note(tr("Empty: the address of the recipient shown.")));
            }
            Form::new("envelopes", "Envelopes", fields, &OK)
        }
        "labels" => {
            let mut fields = vec![Field::choice("paper", "Label sheet", LABELS.map(|l| l.0.to_owned()).into(), LABELS[0].0)];
            fields.extend(TO.iter().map(|(id, label)| Field::text(id, label, "")));
            if !s.merge.rows.is_empty() {
                fields.push(Field::note(tr("Empty: one label for each recipient.")));
            }
            Form::new("labels", "Labels", fields, &OK)
        }
        "caption" => {
            let fields = vec![
                Field::choice("paper", "Label", CAPTIONS.map(|c| tr(c).to_owned()).into(), tr(CAPTIONS[0])),
                Field::text("text", "Caption text", ""),
                Field::choice("position", "Position", strings(&["Below", "Above"]), "Below"),
            ];
            Form::new("caption", "Caption", fields, &OK)
        }
        "figures" => {
            let labels: Vec<String> = CAPTIONS.map(|c| tr(c).to_owned()).into();
            Form::new("figures", "Table of Figures", vec![Field::choice("paper", "Label", labels, tr(CAPTIONS[0]))], &OK)
        }
        "crossRef" => {
            let items: Vec<String> = targets(s).into_iter().map(|t| t.0).collect();
            if items.is_empty() {
                let note = Field::note(tr("No heading, caption or bookmark to refer to."));
                return Some(Form::new("crossRef", "Cross-reference", vec![note], &["Close"]));
            }
            let first = items[0].clone();
            let mut target = Field::choice("paper", "Refer to", items, &first);
            target.list.words = false;
            let show = Field::choice("show", "Insert", strings(&["Text", "Page number", "Number", "Above or below"]), "Text");
            Form::new("crossRef", "Cross-reference", vec![target, show], &OK)
        }
        "tableStyle" => {
            let id = s.run("table.properties", &json!({})).ok()?["style"].as_str().unwrap_or_default().to_owned();
            let look = s.sel.focus.path.cell().and_then(|(table, _, _)| s.doc.table(s.sel.focus.story, &table)).map(|t| t.props.look)?;
            let sheet = table_styles(&s.doc.styles);
            let names: Vec<String> = sheet.styles.iter().filter(|st| listed(st)).map(|st| st.name.clone()).collect();
            let now = sheet.styles.iter().find(|st| listed(st) && st.id == id).map(|st| st.name.clone());
            let chosen = now.and_then(|n| names.iter().position(|x| *x == n)).or(Some(0));
            let samples = sheet.styles.iter().filter(|st| listed(st)).map(|st| sample(&sheet, &st.id)).collect();
            let mut style = Field::list("paper", names, chosen, 5);
            style.list.words = false;
            let fields = vec![
                style,
                Field::samples(samples),
                Field::check("headerRow", "Heading row", look.header_row),
                Field::check("bandedRows", "Banded rows", look.banded_rows),
                Field::check("firstColumn", "First column", look.first_column),
                Field::check("totalRow", "Total row", look.total_row),
            ];
            Form::new("tableStyle", "Table Style", fields, &OK)
        }
        "citation" | "citeStyle" | "markIndex" | "index" | "bibliography" => super::refs::form(s, name)?,
        "autotext" => super::autotext::form(s, &super::autotext::file()?),
        "sortFilter" => super::merge::form(s)?,
        "modifyStyle" => {
            let v = s.run("document.paragraph", &json!({})).unwrap_or_default();
            let id = v["props"]["style"].as_str().unwrap_or("Normal").to_owned();
            super::modstyle::form(s, &id)?
        }
        "language" => {
            let now = language_here(s).unwrap_or_default();
            let now = LANGUAGES.iter().find(|l| l.1 == now).map_or(LANGUAGES[0].0, |l| l.0);
            let fields = vec![
                Field::choice("format", "Language", LANGUAGES.map(|l| l.0.to_owned()).into(), now),
                Field::check("whole", "Whole document", s.sel.anchor == s.sel.focus),
            ];
            Form::new("language", "Language", fields, &OK)
        }
        "openPassword" => {
            let fields = vec![Field::secret("answer", "Password"), Field::note(tr("This document has a password."))];
            Form::new("openPassword", "Password", fields, &OK)
        }
        "date" => {
            let fields = vec![Field::choice("format", "Format", strings(&DATES), DATES[0]), Field::check("update", "Update itself", false)];
            Form::new("date", "Date and Time", fields, &OK)
        }
        "symbol" => Form::new("symbol", "Symbol", vec![Field::palette("char", SYMBOLS)], &["Insert", "Close"]),
        "footnote" => Form::new("footnote", "Footnote", vec![Field::text("text", "Note text", "")], &OK),
        "endnote" => Form::new("endnote", "Endnote", vec![Field::text("text", "Note text", "")], &OK),
        "comment" => Form::new("comment", "Comment", vec![Field::text("text", "Comment", "")], &OK),
        "bookmark" => Form::new("bookmark", "Bookmark", vec![Field::text("name", "Name", "")], &["Add", "Go To", "Delete", "Close"]),
        "link" => {
            let fields = vec![Field::text("url", "Address", "https://"), Field::text("text", "Text", selected())];
            Form::new("link", "Hyperlink", fields, &OK)
        }
        "properties" => {
            let v = s.run("file.info", &json!({})).unwrap_or_default();
            let p = |key: &str| v["properties"][key].as_str().unwrap_or_default().to_owned();
            let fields = vec![
                Field::text("title", "Title", p("title")),
                Field::text("subject", "Subject", p("subject")),
                Field::text("author", "Author", p("creator")),
                Field::text("keywords", "Keywords", p("keywords")),
                Field::text("comments", "Comments", p("description")),
            ];
            Form::new("properties", "Properties", fields, &OK)
        }
        "count" => {
            let v = s.run("review.wordCount", &json!({})).unwrap_or_default();
            let rows = [
                ("Pages", "pages"),
                ("Words", "words"),
                ("Characters (no spaces)", "characters"),
                ("Characters (with spaces)", "charactersWithSpaces"),
                ("Paragraphs", "paragraphs"),
                ("Lines", "lines"),
            ];
            let mut fields: Vec<_> =
                rows.iter().map(|(label, key)| Field::note(format!("{}:  {}", tr(label), v[key].as_u64().unwrap_or(0)))).collect();
            let text = s.selected_text();
            if !text.is_empty() {
                fields.push(Field::note(format!("{}:  {}", tr("Words in selection"), text.split_whitespace().count())));
            }
            Form::new("message", "Word Count", fields, &["Close"])
        }
        "autocorrect" => {
            let v = s.run("tools.autocorrect", &json!({})).unwrap_or_default();
            let fields = AUTOCORRECT.iter().map(|(label, key)| Field::check(key, label, flag(&v[key]))).collect();
            Form::new("autocorrect", "AutoCorrect", fields, &OK)
        }
        "print" => {
            let fields = vec![
                Field::choice("range", "Pages", strings(&["All", "Current page", "Selection"]), "All"),
                Field::text("pages", "Or page numbers", ""),
                Field::number("copies", "Copies", 1.0),
            ];
            Form::new("print", "Print", fields, &["Print", "Cancel"])
        }
        "keys" => {
            let rows = [
                "F10 or Alt+letter: menus.  F6: toolbars, then the task pane.",
                "Task pane (Ctrl+F1): arrows, Enter, Shift+F10 for a menu, Esc.",
                "Ctrl+B, I, U: bold, italic, underline.  Ctrl+D: font.",
                "Ctrl+L, E, R, J: align left, center, right, justify.",
                "Ctrl+Alt+1, 2, 3: heading styles.  Ctrl+Shift+N: normal style.",
                "Ctrl+] and Ctrl+[: larger and smaller text.  Ctrl+1, 2, 5: line spacing.",
                "Ctrl+F: find.  Ctrl+H: replace.  F5: go to page.",
                "Ctrl+Enter: new page.  Shift+Enter: new line.  Alt+F9: field codes.",
                "Ctrl+wheel: zoom.  Double-click the page edge: header or footer.",
            ];
            Form::new("message", "Keyboard Shortcuts", rows.map(|r| Field::note(tr(r))).into(), &["Close"])
        }
        "about" => {
            let rows = [
                &fill(tr("Version {0} for Raspberry Pi 1 and Zero"), &[env!("CARGO_PKG_VERSION")]),
                "Based on the open-source WordCraft document engine.",
                "MIT or Apache 2.0 license.  Source: github.com/isutriadi/wordcraft-lite",
            ];
            Form::new("message", "About Ruztpi WordCraft", rows.map(|r| Field::note(tr(r))).into(), &["OK"])
        }
        _ => return None,
    })
}

const AUTOCORRECT: [(&str, &str); 8] = [
    ("Replace as you type", "replaceText"),
    ("Capital after a period", "capSentences"),
    ("Fix TWo capitals", "twoInitialCaps"),
    ("Curly quotes", "smartQuotes"),
    ("Dashes", "dashes"),
    ("Bulleted lists", "bullets"),
    ("Numbered lists", "numbering"),
    ("Web links", "links"),
];

/// Character switches: label, state key and command.
/// The ways to number pages: how a dialog shows each, and the engine's name.
const NUMBER_FORMATS: [(&str, &str); 5] =
    [("1, 2, 3", "decimal"), ("i, ii, iii", "lowerRoman"), ("I, II, III", "upperRoman"), ("a, b, c", "lowerLetter"), ("A, B, C", "upperLetter")];

/// The list styles of the dialog: how it shows each, and the command and kind that make it.
const LISTS: [(&str, &str, &str); 14] = [
    ("Unchanged", "", ""),
    ("No list", "para.numbering", ""),
    ("•  •  •", "para.bullets", "bullet"),
    ("○  ○  ○", "para.bullets", "○"),
    ("■  ■  ■", "para.bullets", "■"),
    ("–  –  –", "para.bullets", "–"),
    ("✓  ✓  ✓", "para.bullets", "✓"),
    ("1.  2.  3.", "para.numbering", "numbered"),
    ("1)  2)  3)", "para.numbering", "numberedParen"),
    ("a.  b.  c.", "para.numbering", "lowerLetterDot"),
    ("a)  b)  c)", "para.numbering", "lowerLetter"),
    ("A.  B.  C.", "para.numbering", "upperLetter"),
    ("i.  ii.  iii.", "para.numbering", "lowerRoman"),
    ("1.  1.1.  1.1.1.", "para.numbering", "legal"),
];

const LEVELS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// The list level of the paragraph with the cursor, if it is in a list.
fn list_level(s: &Session) -> Option<u8> {
    let props = s.doc.styles.resolve_para(&s.doc.para_at(&s.sel.focus)?.props);
    props.numbering.filter(|n| n.num != 0).map(|n| n.level)
}

fn lists(s: &Session) -> Form {
    let level = usize::from(list_level(s).unwrap_or(0)).min(LEVELS.len() - 1);
    let fields = vec![
        Field::choice("kind", "Style", LISTS.map(|l| l.0.to_owned()).into(), LISTS[0].0),
        Field::choice("level", "Level", strings(&LEVELS), LEVELS[level]),
        Field::text("start", "Start at", ""),
        Field::note(tr("Empty: the numbers go on as they are.")),
    ];
    Form::new("lists", "Bullets and Numbering", fields, &["OK", "Cancel"])
}

fn apply_lists(s: &mut Session, f: &Form) -> Reply<()> {
    if let Some((_, command, kind)) = LISTS.iter().find(|l| l.0 == f.get("kind") && !l.1.is_empty()) {
        if kind.is_empty() {
            run(s, command, &json!({"off": true}))?;
        } else {
            let (listed, mark) = (list_level(s).is_some(), s.undo_mark());
            run(s, command, &json!({"kind": kind}))?;
            // Asked for the style they already have, the engine takes paragraphs out of the list.
            if listed && list_level(s).is_none() {
                s.revert_since(mark);
            }
        }
    }
    let level = f.get("level").parse::<u8>().unwrap_or(1).saturating_sub(1);
    if list_level(s).is_some_and(|now| now != level) {
        run(s, "para.listLevel", &json!({"level": level}))?;
    }
    if !f.get("start").trim().is_empty() {
        run(s, "para.setNumberingValue", &json!({"value": whole(f, "start")?}))?;
    }
    Ok(())
}

const CAPTIONS: [&str; 3] = ["Figure", "Table", "Equation"];

/// What a cross-reference can point at: how it is listed, the engine's kind and its name there.
fn targets(s: &mut Session) -> Vec<(String, String, String)> {
    let mut kinds = vec![("Heading", "heading".to_owned()), ("Bookmark", "bookmark".to_owned())];
    for label in CAPTIONS {
        // Captions made here carry the word in the user's language; others the English one.
        if tr(label) != label {
            kinds.push((label, format!("label:{}", tr(label))));
        }
        kinds.push((label, label.to_lowercase()));
    }
    let mut all = Vec::new();
    for (name, to) in kinds {
        let found = s.run("insert.crossReference", &json!({"to": to})).unwrap_or_default();
        for target in found.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_str) {
            all.push((format!("{}: {target}", tr(name)), to.clone(), target.to_owned()));
        }
    }
    all
}

const TO: [(&str, &str); 3] = [("to1", "Name"), ("to2", "Street"), ("to3", "City")];
const FROM: [(&str, &str); 2] = [("from1", "Sender"), ("from2", "Sender's address")];
const ENVELOPES: [&str; 8] = ["DL", "C6", "C5", "C4", "B5", "Envelope #10", "#9", "Monarch"];
/// Label sheets: the name shown (paper, columns by rows) and the engine's.
const LABELS: [(&str, &str); 9] = [
    ("A4  3 x 7", "a4-3x7"),
    ("A4  3 x 8", "a4-3x8"),
    ("A4  2 x 7", "a4-2x7"),
    ("A4  2 x 4", "a4-2x4"),
    ("Letter  3 x 10", "letter-3x10"),
    ("Letter  2 x 10", "letter-2x10"),
    ("Letter  2 x 7", "letter-2x7"),
    ("Letter  2 x 5", "letter-2x5"),
    ("Letter  4 x 20", "letter-4x20"),
];

/// Ask which sheet of a workbook holds the recipients.
pub(super) fn sheets(names: Vec<String>) -> Form {
    let first = names.first().cloned().unwrap_or_default();
    let mut field = Field::choice("answer", "Sheet", names, &first);
    field.list.words = false;
    Form::new("sheets", "Select Recipients", vec![field], &["OK", "Cancel"])
}

const CROP: [(&str, &str); 4] = [("left", "Left (%)"), ("top", "Top (%)"), ("right", "Right (%)"), ("bottom", "Bottom (%)")];

/// Cut the picture's sides. What stays keeps its size on the page.
fn apply_crop(s: &mut Session, f: &Form) -> Reply<()> {
    let Some((_, InlineObject::Image { crop, w, h, .. })) = selected_or_text_box(s) else {
        return Err("Select a picture first".into());
    };
    let mut next = crop;
    for (side, (id, _)) in next.iter_mut().zip(CROP) {
        if f.changed(id) {
            let v = f.num(id)?;
            if !(0.0..=90.0).contains(&v) {
                return Err(tr("Enter a part from 0 to 90 percent.").to_owned());
            }
            *side = (v / 100.0) as f32;
        }
    }
    let scale = |len: f32, lo: usize, hi: usize| len * (1.0 - next[lo] - next[hi]).max(0.05) / (1.0 - crop[lo] - crop[hi]).max(0.05);
    let params = json!({"left": next[0], "top": next[1], "right": next[2], "bottom": next[3], "width": scale(w, 0, 2), "height": scale(h, 1, 3)});
    run(s, "picture.crop", &params)?;
    Ok(())
}

const EFFECTS: [(&str, &str, &str); 9] = [
    ("Bold", "bold", "format.bold"),
    ("Italic", "italic", "format.italic"),
    ("Underline", "underline", "format.underline"),
    ("Strikethrough", "strike", "format.strikethrough"),
    ("Superscript", "superscript", "format.superscript"),
    ("Subscript", "subscript", "format.subscript"),
    ("Small caps", "smallCaps", "format.smallCaps"),
    ("All caps", "caps", "format.allCaps"),
    ("Hidden", "hidden", "format.hidden"),
];

fn font(s: &mut Session) -> Form {
    let v = s.run("format.state", &json!({})).unwrap_or_default();
    let mut fields = vec![
        Field::choice("font", "Font", fonts(), v["font"].as_str().unwrap_or_default()),
        Field::text("size", "Size", v["size"].as_f64().map(number).unwrap_or_default()),
        Field::choice("color", "Color", names(&COLORS), name_of(&COLORS, v["color"].as_str().unwrap_or_default().trim_start_matches('#'))),
        Field::number("spacing", "Spacing (pt)", v["spacing"].as_f64().unwrap_or(0.0)),
    ];
    fields.extend(EFFECTS.iter().map(|(label, key, _)| Field::check(key, label, flag(&v[key]))));
    Form::new("font", "Font", fields, &["OK", "Cancel"])
}

fn paragraph_form(s: &mut Session) -> Form {
    let v = paragraph(s);
    let first = cm(&v["indentFirst"]);
    let special = if first > 0.0 {
        "First line"
    } else if first < 0.0 {
        "Hanging"
    } else {
        "None"
    };
    let line = &v["lineSpacing"];
    let amount = line["value"].as_f64().unwrap_or(1.0);
    let rule = match line["rule"].as_str() {
        Some("atLeast") => "At least (pt)",
        Some("exactly") => "Exactly (pt)",
        _ => "Multiple",
    };
    let fields = vec![
        Field::choice("align", "Alignment", names(&ALIGNS), name_of(&ALIGNS, v["align"].as_str().unwrap_or_default())),
        Field::number("left", "Left (cm)", cm(&v["indentLeft"])).half(),
        Field::number("right", "Right (cm)", cm(&v["indentRight"])).half(),
        Field::choice("special", "Special", strings(&["None", "First line", "Hanging"]), special).half(),
        Field::number("by", "By (cm)", first.abs()).half(),
        Field::number("before", "Before (pt)", v["spaceBefore"].as_f64().unwrap_or(0.0)).half(),
        Field::number("after", "After (pt)", v["spaceAfter"].as_f64().unwrap_or(0.0)).half(),
        Field::choice("rule", "Line spacing", strings(&["Multiple", "At least (pt)", "Exactly (pt)"]), rule).half(),
        Field::number("at", "At", amount).half(),
        Field::check("keepNext", "Keep with next", flag(&v["keepNext"])),
        Field::check("keepLines", "Keep lines together", flag(&v["keepLines"])),
        Field::check("pageBreakBefore", "Page break before", flag(&v["pageBreakBefore"])),
        Field::check("widowControl", "Widow control", flag(&v["widowControl"])),
    ];
    Form::new("paragraph", "Paragraph", fields, &["OK", "Cancel", "Tabs..."])
}

fn page_setup(s: &mut Session) -> Form {
    let v = s.run("layout.pageSetup", &json!({})).unwrap_or_default();
    let landscape = flag(&v["landscape"]);
    let (w, h) = (v["pageW"].as_f64().unwrap_or(0.0), v["pageH"].as_f64().unwrap_or(0.0));
    let (w, h) = if landscape { (h, w) } else { (w, h) };
    let paper = PAPERS.iter().find(|p| (p.1 - w).abs() < 2.0 && (p.2 - h).abs() < 2.0).map_or("", |p| p.0);
    let odd_even = s.doc.settings.even_odd_headers;
    let fields = vec![
        Field::choice("paper", "Paper size", PAPERS.iter().map(|p| p.0.to_owned()).collect(), paper),
        Field::choice("orientation", "Orientation", strings(&["Portrait", "Landscape"]), if landscape { "Landscape" } else { "Portrait" }),
        Field::number("top", "Top (cm)", cm(&v["marginTop"])).half(),
        Field::number("bottom", "Bottom (cm)", cm(&v["marginBottom"])).half(),
        Field::number("left", "Left (cm)", cm(&v["marginLeft"])).half(),
        Field::number("right", "Right (cm)", cm(&v["marginRight"])).half(),
        Field::number("gutter", "Gutter (cm)", cm(&v["gutter"])).half(),
        Field::check("first", "Different first page", flag(&v["titlePage"])),
        Field::check("oddEven", "Different odd and even", odd_even),
    ];
    Form::new("pageSetup", "Page Setup", fields, &["OK", "Cancel"])
}

const SIDES: [(&str, &str); 7] =
    [("None", "none"), ("Box", "outside"), ("All", "all"), ("Top", "top"), ("Bottom", "bottom"), ("Left", "left"), ("Right", "right")];

fn borders() -> Form {
    let styles = strings(&["Single", "Double", "Dotted", "Dashed", "Thick", "Triple", "Wave"]);
    let mut shades = vec!["No change".to_owned(), "None".to_owned()];
    shades.extend(COLORS[1..].iter().map(|c| c.0.to_owned()));
    let fields = vec![
        Field::choice("kind", "Border", names(&SIDES), "Box"),
        Field::choice("style", "Line", styles, "Single"),
        Field::text("width", "Width (pt)", "0.5"),
        Field::choice("color", "Color", names(&COLORS), "Automatic"),
        Field::choice("shade", "Shading", shades, "No change"),
    ];
    Form::new("borders", "Borders and Shading", fields, &["OK", "Cancel"])
}

/// Check spelling and mark mistakes, or stop. Off while typing: it costs time on every key.
pub(super) fn proof(s: &mut Session, on: bool) {
    s.prefs.check_spelling = on;
    s.view.proofing = on;
}

/// The dictionary the text at the cursor needs and the system does not have.
pub(super) fn missing_dictionary(s: &Session) -> Option<&'static str> {
    wordcraft_engine::proof::missing_dictionary(language_here(s).as_deref())
}

/// The proofing language of the paragraph with the cursor.
fn language_here(s: &Session) -> Option<String> {
    let para = s.doc.para_at(&s.sel.focus)?;
    s.doc.styles.resolve_char_in(para.props.style.as_deref(), None, para.props_at(s.sel.focus.off)).lang.clone()
}

/// The proofing languages offered: the name shown and the tag.
const LANGUAGES: [(&str, &str); 3] = [("Indonesia", "id-ID"), ("English (US)", "en-US"), ("English (UK)", "en-GB")];

fn listed(st: &Style) -> bool {
    st.kind == StyleKind::Table && !st.hidden
}

/// The document's table styles and, for a file that came without them, the built-in ones,
/// in order of name.
fn table_styles(own: &StyleSheet) -> StyleSheet {
    let mut sheet = own.clone();
    let built_in = StyleSheet::builtin();
    for st in built_in.styles.iter().filter(|st| st.kind == StyleKind::Table) {
        if sheet.find(&st.name).is_none() && sheet.get(&st.id).is_none() {
            sheet.upsert(st.clone());
        }
    }
    sheet.styles.sort_by_cached_key(|st| st.name.to_lowercase());
    sheet
}

/// Give the document the built-in table style `name` before a table takes it.
fn add_table_style(s: &mut Session, name: &str) {
    if s.doc.styles.find(name).is_some() {
        return;
    }
    let sheet = table_styles(&s.doc.styles);
    let Some(st) = sheet.find(name) else { return };
    let base = st.based_on.as_deref().filter(|b| s.doc.styles.get(b).is_none()).and_then(|b| sheet.get(b));
    let styles = Arc::make_mut(&mut s.doc.styles);
    if let Some(base) = base {
        styles.upsert(base.clone());
    }
    styles.upsert(st.clone());
}

fn sample(sheet: &StyleSheet, id: &str) -> Sample {
    let parts = sheet.table_style(id).unwrap_or_default().parts;
    let rgb = |c: Rgb| u32::from_be_bytes([0, c.0, c.1, c.2]);
    let line = |b: Option<Border>| b.map(|b| b.color.map_or(0, rgb));
    let borders = parts.borders.unwrap_or_default();
    Sample {
        outer: line(borders.top),
        rows: line(borders.between),
        columns: line(borders.inside_v),
        fill: parts.fill.map(rgb),
        header: parts.header_fill.map(rgb),
        header_ink: match parts.header_chr.color {
            Some(TextColor::Rgb(c)) => Some(rgb(c)),
            _ => None,
        },
        band: parts.band_fill.map(rgb),
        bold_header: parts.header_chr.bold == Some(true),
        bold_first: parts.first_col_chr.bold == Some(true),
        bold_total: parts.total_chr.bold == Some(true),
        total: line(parts.total_border_top),
    }
}

/// Spelling's current finding, or `None` when nothing is left.
pub(super) fn spelling(s: &mut Session) -> Option<Form> {
    proof(s, true);
    let v = s.run("review.spelling", &json!({})).ok()?;
    let word = v["text"].as_str()?;
    let items: Vec<String> = v["suggestions"].as_array()?.iter().filter_map(|i| i.as_str().map(str::to_owned)).collect();
    let first = items.first().cloned().unwrap_or_else(|| word.to_owned());
    let fields = vec![
        Field::note(format!("{}:  {word}", tr("Not in the dictionary"))),
        Field::text("word", "Change to", first),
        Field::list("list", items, None, 6),
    ];
    Some(Form::new("spelling", "Spelling", fields, &["Change", "Ignore All", "Add", "Close"]))
}

/// Carry out a dialog's button as one undo step.
pub(super) fn submit(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    let mark = s.undo_mark();
    let done = apply(s, f, button);
    if done.is_ok() {
        s.merge_undo_since(mark);
    } else {
        s.revert_since(mark);
    }
    done
}

fn apply(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    match f.name {
        "find" => return find(s, f, button),
        "replace" => return replace(s, f, button),
        "tabs" => return super::tabs::submit(s, f, button),
        "bookmark" => return bookmark(s, f, button),
        "autotext" => {
            let at = super::autotext::file().ok_or("HOME")?;
            super::autotext::submit(s, &at, f, button)?;
            return Ok(Next::Close);
        }
        "spelling" => return respell(s, f, button),
        "object" if f.has_button(button, "Original Size") => {
            run(s, "picture.size", &json!({"original": true}))?;
        }
        "watermark" if button == 1 => {
            run(s, "design.watermark", &json!({"remove": true}))?;
        }
        "symbol" if button == 0 => {
            run(s, "insert.symbol", &json!({"char": f.get("char")}))?;
            return Ok(Next::Stay(String::new()));
        }
        _ if button != 0 => return Ok(Next::Close),
        "font" => apply_font(s, f)?,
        "paragraph" => apply_paragraph(s, f)?,
        "pageSetup" => apply_page(s, f)?,
        "borders" => apply_borders(s, f)?,
        "tableProperties" => apply_table(s, f)?,
        "object" => apply_object(s, f)?,
        "goto" => {
            run(s, "edit.goto", &json!({"page": whole(f, "page")?}))?;
        }
        "table" => {
            run(s, "insert.table", &json!({"rows": whole(f, "rows")?, "cols": whole(f, "cols")?}))?;
        }
        "formula" => {
            run(s, "table.formula", &json!({"formula": f.get("formula")}))?;
        }
        "splitCells" => {
            run(s, "table.split", &json!({"rows": whole(f, "rows")?, "columns": whole(f, "cols")?, "mergeFirst": true}))?;
        }
        "columns" => {
            let params = json!({"count": whole(f, "count")?, "space": pt(f.num("space")?), "separator": f.on("line")});
            run(s, "layout.columns", &params)?;
        }
        "newStyle" => {
            run(s, "styles.create", &json!({"name": f.get("name")}))?;
        }
        "pageNumbers" => {
            let position = if f.get("position").starts_with("Top") { "top" } else { "bottom" };
            let mut params = json!({"position": position, "align": f.get("align").to_lowercase()});
            if f.on("total") {
                params["format"] = json!("x of y");
            }
            run(s, "insert.pageNumber", &params)?;
        }
        "pageFormat" => {
            let value = NUMBER_FORMATS.iter().find(|n| n.0 == f.get("format")).map_or("decimal", |n| n.1);
            let start = if f.get("start").trim().is_empty() { Value::Null } else { json!(whole(f, "start")?) };
            run(s, "layout.pageNumberFormat", &json!({"format": value, "start": start}))?;
        }
        "lists" => apply_lists(s, f)?,
        "crop" => apply_crop(s, f)?,
        "watermark" => {
            let text = f.get("text");
            // No text, no watermark.
            if text.trim().is_empty() {
                run(s, "design.watermark", &json!({"remove": true}))?;
                return Ok(Next::Close);
            }
            let color = value_of(&COLORS, &f.get("color"));
            let mut params = json!({"text": text, "diagonal": f.on("diagonal")});
            if color != "auto" {
                params["color"] = json!(color);
            }
            run(s, "design.watermark", &params)?;
        }
        "pageColor" => {
            let color = value_of(&COLORS, &f.get("color"));
            run(s, "design.pageColor", &json!({"color": if color == "auto" { Value::Null } else { json!(color) }}))?;
        }
        "pageBorders" => {
            let apply = if f.get("applyTo") == "This section" { "section" } else { "document" };
            let mut params =
                json!({"kind": f.get("kind").to_lowercase(), "style": f.get("style").to_lowercase(), "width": f.num("width")?, "applyTo": apply});
            let color = value_of(&COLORS, &f.get("color"));
            if color != "auto" {
                params["color"] = json!(color);
            }
            run(s, "design.pageBorders", &params)?;
        }
        "envelopes" => {
            let lines =
                |table: &[(&str, &str)]| table.iter().map(|(id, _)| f.get(id)).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n");
            let (to, from) = (lines(&TO), lines(&FROM));
            let mut params = json!({"size": f.get("paper"), "return": from});
            if !to.is_empty() {
                params["delivery"] = json!(to);
            } else if s.merge.rows.is_empty() {
                return Err(tr("Type the address to send to.").to_owned());
            }
            run(s, "mailings.envelopes", &params)?;
        }
        "labels" => {
            let text = TO.iter().map(|(id, _)| f.get(id)).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n");
            let mut params = json!({"product": value_of(&LABELS, &f.get("paper"))});
            if !text.is_empty() {
                params["text"] = json!(text);
            } else if s.merge.rows.is_empty() {
                return Err(tr("Type the text of the label.").to_owned());
            }
            run(s, "mailings.labels", &params)?;
        }
        "caption" => {
            let params = json!({"label": f.get("paper"), "text": f.get("text"), "position": f.get("position").to_lowercase()});
            run(s, "references.caption", &params)?;
        }
        "figures" => {
            run(s, "references.tableOfFigures", &json!({"label": f.get("paper")}))?;
        }
        "crossRef" => {
            let chosen = f.get("paper");
            let Some((_, to, target)) = targets(s).into_iter().find(|t| t.0 == chosen) else { return Ok(Next::Close) };
            let show = match f.get("show").as_str() {
                "Page number" => "page",
                "Number" => "number",
                "Above or below" => "aboveBelow",
                _ => "text",
            };
            run(s, "insert.crossReference", &json!({"to": to, "target": target, "show": show}))?;
        }
        "tableStyle" => {
            // The options first: a style shows the parts they ask for.
            let looks: serde_json::Map<_, _> =
                ["headerRow", "bandedRows", "firstColumn", "totalRow"].map(|k| (k.to_owned(), json!(f.on(k)))).into_iter().collect();
            run(s, "table.look", &Value::Object(looks))?;
            add_table_style(s, &f.get("paper"));
            run(s, "table.style", &json!({"style": f.get("paper")}))?;
        }
        "citation" | "citeStyle" | "markIndex" | "index" | "bibliography" => super::refs::submit(s, f)?,
        "sortFilter" => super::merge::submit(s, f)?,
        "modifyStyle" => super::modstyle::submit(s, f)?,
        "language" => {
            let lang = value_of(&LANGUAGES, &f.get("format"));
            let scope = if f.on("whole") { "document" } else { "selection" };
            run(s, "review.language", &json!({"lang": lang, "scope": scope, "default": f.on("whole")}))?;
        }
        "password" => {
            if f.get("password") != f.get("again") {
                return Err(tr("The two passwords are not the same.").to_owned());
            }
            run(s, "file.encrypt", &json!({"password": f.get("password")}))?;
        }
        "replyComment" => {
            run(s, "review.reply", &json!({"id": f.tag, "text": f.get("text")}))?;
        }
        "editComment" => {
            run(s, "review.editComment", &json!({"id": f.tag, "text": f.get("text")}))?;
        }
        "date" => {
            run(s, "insert.dateTime", &json!({"format": f.get("format"), "update": f.on("update")}))?;
        }
        "footnote" | "endnote" => {
            let id = if f.name == "footnote" { "references.footnote" } else { "references.endnote" };
            run(s, id, &json!({"text": f.get("text")}))?;
        }
        "comment" => {
            run(s, "review.newComment", &json!({"text": f.get("text")}))?;
        }
        "link" => {
            let mut params = json!({"url": f.get("url")});
            if f.changed("text") {
                params["text"] = json!(f.get("text"));
            }
            run(s, "insert.link", &params)?;
        }
        "properties" => {
            let keys = ["title", "subject", "author", "keywords", "comments"];
            let set: serde_json::Map<_, _> = keys.iter().filter(|k| f.changed(k)).map(|k| ((*k).to_owned(), json!(f.get(k)))).collect();
            run(s, "file.properties", &Value::Object(set))?;
        }
        "autocorrect" => {
            let set: serde_json::Map<_, _> = AUTOCORRECT.iter().map(|(_, k)| ((*k).to_owned(), json!(f.on(k)))).collect();
            run(s, "tools.autocorrect", &Value::Object(set))?;
        }
        _ => {}
    }
    Ok(Next::Close)
}

fn object(s: &mut Session) -> Option<Form> {
    let (_, obj) = selected_or_text_box(s)?;
    let (w, h, float) = obj.frame()?;
    let picture = matches!(obj, InlineObject::Image { .. });
    let points = |v: f32| cm(&json!(v));
    let mut fields = vec![
        Field::number("width", "Width (cm)", points(w)),
        Field::number("height", "Height (cm)", points(h)),
        Field::check("keep", "Keep proportions", picture),
        Field::number("turn", "Rotation (degrees)", f64::from(float.spin().deg)),
        Field::choice("wrap", "Text wrapping", names(&WRAPS), name_of(&WRAPS, wrap_value(float.wrap))),
        Field::choice("place", "Across the page", strings(&["No change", "Left", "Center", "Right"]), "No change"),
    ];
    fields.retain(|f| !matches!(obj, InlineObject::Graphic { .. }) || matches!(f.id, "width" | "height" | "keep"));
    let buttons: &[&str] = if picture { &["OK", "Original Size", "Cancel"] } else { &["OK", "Cancel"] };
    Some(Form::new("object", "Format Object", fields, buttons))
}

fn apply_object(s: &mut Session, f: &Form) -> Reply<()> {
    let length = |id: &str| f.num(id).and_then(|v| if (0.0..=140.0).contains(&v) { Ok(pt(v)) } else { Err("Enter a size up to 140 cm".into()) });
    let (width, height) = (f.changed("width"), f.changed("height"));
    if width || height {
        let mut params = json!({"lockAspect": f.on("keep") && !(width && height)});
        if width {
            params["width"] = json!(length("width")?);
        }
        if height {
            params["height"] = json!(length("height")?);
        }
        run(s, "picture.size", &params)?;
    }
    if f.changed("turn") {
        run(s, "arrange.rotation", &json!({"degrees": f.num("turn")?}))?;
    }
    if f.changed("wrap") {
        run(s, "arrange.wrap", &json!({"wrap": value_of(&WRAPS, &f.get("wrap"))}))?;
    }
    if f.changed("place") {
        run(s, "arrange.align", &json!({"value": f.get("place").to_lowercase()}))?;
    }
    Ok(())
}

fn whole(f: &Form, id: &str) -> Reply<u64> {
    let v = f.num(id)?;
    if (1.0..=1000.0).contains(&v) { Ok(v as u64) } else { Err("Enter a number from 1 to 1000".into()) }
}

fn apply_font(s: &mut Session, f: &Form) -> Reply<()> {
    if f.changed("font") {
        run(s, "format.font", &json!({"name": f.get("font")}))?;
    }
    if f.changed("size") {
        run(s, "format.size", &json!({"size": f.num("size")?}))?;
    }
    if f.changed("color") {
        run(s, "format.color", &json!({"color": value_of(&COLORS, &f.get("color"))}))?;
    }
    if f.changed("spacing") {
        run(s, "format.spacing", &json!({"points": f.num("spacing")?}))?;
    }
    for (_, key, command) in EFFECTS {
        if f.changed(key) {
            run(s, command, &json!({}))?;
        }
    }
    Ok(())
}

fn apply_paragraph(s: &mut Session, f: &Form) -> Reply<()> {
    if f.changed("align") {
        run(s, "para.align", &json!({"value": value_of(&ALIGNS, &f.get("align"))}))?;
    }
    if ["left", "right", "special", "by"].iter().any(|k| f.changed(k)) {
        let by = pt(f.num("by")?.abs());
        let first = match f.get("special").as_str() {
            "First line" => by,
            "Hanging" => -by,
            _ => 0.0,
        };
        run(s, "para.indents", &json!({"left": pt(f.num("left")?), "right": pt(f.num("right")?), "firstLine": first}))?;
    }
    if f.changed("before") || f.changed("after") {
        run(s, "para.spacing", &json!({"before": f.num("before")?, "after": f.num("after")?}))?;
    }
    if f.changed("rule") || f.changed("at") {
        let at = f.num("at")?;
        let params = match f.get("rule").as_str() {
            "At least (pt)" => json!({"atLeast": at}),
            "Exactly (pt)" => json!({"exactly": at}),
            _ => json!({"value": at}),
        };
        run(s, "para.lineSpacing", &params)?;
    }
    let keys = ["keepNext", "keepLines", "pageBreakBefore", "widowControl"];
    let props: serde_json::Map<_, _> = keys.iter().filter(|k| f.changed(k)).map(|k| ((*k).to_owned(), json!(f.on(k)))).collect();
    if !props.is_empty() {
        run(s, "para.set", &json!({"props": props}))?;
    }
    Ok(())
}

fn apply_page(s: &mut Session, f: &Form) -> Reply<()> {
    if f.changed("orientation") {
        run(s, "layout.orientation", &json!({"value": f.get("orientation").to_lowercase()}))?;
    }
    if f.changed("paper")
        && let Some((_, w, h)) = PAPERS.iter().find(|p| p.0 == f.get("paper"))
    {
        let (w, h) = if f.get("orientation") == "Landscape" { (h, w) } else { (w, h) };
        run(s, "layout.size", &json!({"width": w, "height": h}))?;
    }
    if f.changed("orientation") || ["top", "bottom", "left", "right", "gutter"].iter().any(|k| f.changed(k)) {
        let mut params = json!({});
        for key in ["top", "bottom", "left", "right", "gutter"] {
            params[key] = json!(pt(f.num(key)?));
        }
        run(s, "layout.margins", &params)?;
    }
    if f.changed("first") {
        run(s, "layout.differentFirstPage", &json!({}))?;
    }
    if f.changed("oddEven") {
        run(s, "layout.differentOddEven", &json!({}))?;
    }
    Ok(())
}

fn apply_borders(s: &mut Session, f: &Form) -> Reply<()> {
    let color = value_of(&COLORS, &f.get("color")).replace("auto", "000000");
    let params = json!({
        "kind": value_of(&SIDES, &f.get("kind")), "style": f.get("style").to_lowercase(), "width": f.num("width")?, "color": color,
    });
    run(s, "para.borders", &params)?;
    match f.get("shade").as_str() {
        "No change" => {}
        "None" => {
            run(s, "para.shading", &json!({"color": null}))?;
        }
        name => {
            run(s, "para.shading", &json!({"color": value_of(&COLORS, name)}))?;
        }
    }
    Ok(())
}

fn apply_table(s: &mut Session, f: &Form) -> Reply<()> {
    let mut params = serde_json::Map::new();
    if f.changed("align") {
        params.insert("align".into(), json!(f.get("align").to_lowercase()));
    }
    if f.changed("valign") {
        params.insert("valign".into(), json!(f.get("valign").to_lowercase()));
    }
    if f.changed("height") {
        params.insert("rowHeight".into(), if f.get("height").is_empty() { Value::Null } else { json!(pt(f.num("height")?)) });
    }
    if f.changed("width") {
        params.insert("columnWidth".into(), json!(pt(f.num("width")?)));
    }
    if f.changed("header") {
        params.insert("headerRow".into(), json!(f.on("header")));
    }
    if f.changed("split") {
        params.insert("allowBreak".into(), json!(f.on("split")));
    }
    if !params.is_empty() {
        run(s, "table.properties", &Value::Object(params))?;
    }
    Ok(())
}

fn query(f: &Form) -> Reply<Value> {
    // Spaces count here, so read the field as typed.
    let raw = |id: &str| f.fields.iter().find(|x| x.id == id).map(|x| x.text.clone()).unwrap_or_default();
    if raw("text").is_empty() {
        return Err("Type the text to find".into());
    }
    Ok(json!({"text": raw("text"), "with": raw("with"), "matchCase": f.on("case"), "wholeWord": f.on("word")}))
}

fn find(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    if button == 2 {
        return Ok(Next::Close);
    }
    let q = query(f)?;
    let found = run(s, "edit.find", &q)?["count"].as_u64().unwrap_or(0);
    if found == 0 {
        return Err("The text was not found".into());
    }
    run(s, if button == 1 { "edit.findPrevious" } else { "edit.findNext" }, &q)?;
    Ok(Next::Stay(fill(tr("{0} found"), &[&found.to_string()])))
}

fn replace(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    match button {
        0 => find(s, f, 0),
        1 => {
            let v = run(s, "edit.replace", &query(f)?)?;
            let (done, left) = (v["replaced"].as_u64().unwrap_or(0), v["remaining"].as_u64().unwrap_or(0));
            if done == 0 && left == 0 {
                return Err("The text was not found".into());
            }
            Ok(Next::Stay(fill(tr("{0} replaced, {1} left"), &[&done.to_string(), &left.to_string()])))
        }
        2 => {
            let v = run(s, "edit.replaceAll", &query(f)?)?;
            Ok(Next::Stay(fill(tr("{0} replaced"), &[&v["replaced"].as_u64().unwrap_or(0).to_string()])))
        }
        _ => Ok(Next::Close),
    }
}

fn bookmark(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    let name = f.get("name");
    match button {
        0 => run(s, "insert.bookmark", &json!({"name": name}))?,
        1 => run(s, "edit.goto", &json!({"bookmark": name}))?,
        2 => run(s, "insert.deleteBookmark", &json!({"name": name}))?,
        _ => return Ok(Next::Close),
    };
    Ok(Next::Close)
}

fn respell(s: &mut Session, f: &Form, button: usize) -> Reply<Next> {
    match button {
        0 => run(s, "review.applySuggestion", &json!({"text": f.get("word")}))?,
        1 => run(s, "review.ignoreAll", &json!({}))?,
        2 => run(s, "review.addToDictionary", &json!({}))?,
        _ => return Ok(Next::Close),
    };
    Ok(Next::Close)
}

pub(super) fn has_type(path: &Path, types: &[&str]) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| types.iter().any(|t| t.eq_ignore_ascii_case(e)))
}

#[cfg(test)]
mod tests {
    use super::{Next, Session, build, json, selected_or_text_box, submit};
    use crate::desk::form::Form;

    const DIALOGS: [&str; 39] = [
        "font",
        "paragraph",
        "pageSetup",
        "zoom",
        "table",
        "borders",
        "columns",
        "pageNumbers",
        "date",
        "symbol",
        "footnote",
        "endnote",
        "comment",
        "pageFormat",
        "lists",
        "watermark",
        "pageColor",
        "pageBorders",
        "password",
        "openPassword",
        "envelopes",
        "labels",
        "caption",
        "figures",
        "crossRef",
        "modifyStyle",
        "citation",
        "citeStyle",
        "bibliography",
        "markIndex",
        "index",
        "language",
        "link",
        "properties",
        "count",
        "autocorrect",
        "print",
        "keys",
        "about",
    ];

    fn session(text: &str) -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": text})).unwrap();
        s
    }

    fn set(f: &mut Form, id: &str, value: &str) {
        f.field(id).unwrap().text = value.to_owned();
    }

    #[test]
    fn a_list_style_is_given_kept_and_restarted() {
        let mut s = session("satu");
        s.run("text.insert", &json!({"text": "\ndua"})).unwrap();
        let apply = |s: &mut Session, kind: &str, level: &str, start: &str| {
            let mut f = build(s, "lists").unwrap();
            set(&mut f, "kind", kind);
            set(&mut f, "level", level);
            set(&mut f, "start", start);
            submit(s, &f, 0).unwrap();
        };
        let number = |s: &Session| s.doc.para_at(&s.sel.focus).unwrap().props.numbering.filter(|n| n.num != 0);
        apply(&mut s, "a)  b)  c)", "1", "");
        assert_eq!(number(&s).unwrap().level, 0);
        // The same style again keeps the list, and the level and start apply to it.
        let first = number(&s).unwrap();
        apply(&mut s, "a)  b)  c)", "2", "");
        assert_eq!(number(&s).map(|n| (n.num, n.level)), Some((first.num, 1)));
        apply(&mut s, "Unchanged", "2", "5");
        assert_ne!(number(&s).unwrap().num, first.num);
        apply(&mut s, "No list", "1", "");
        assert_eq!(number(&s), None);
    }

    #[test]
    fn page_numbers_take_a_form_and_a_start() {
        let mut s = session("Surat");
        let mut f = build(&mut s, "pageFormat").unwrap();
        set(&mut f, "format", "i, ii, iii");
        set(&mut f, "start", "3");
        submit(&mut s, &f, 0).unwrap();
        let mut again = build(&mut s, "pageFormat").unwrap();
        assert_eq!((again.get("format"), again.get("start")), ("i, ii, iii".into(), "3".into()));
        set(&mut again, "start", "");
        submit(&mut s, &again, 0).unwrap();
        assert!(build(&mut s, "pageFormat").unwrap().get("start").is_empty());
    }

    #[test]
    fn a_crop_trims_the_picture_without_stretching_the_rest() {
        let mut s = session("Foto ");
        // A 1x1 PNG.
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpD4QAAAABJRU5ErkJggg==";
        s.run("insert.picture", &json!({"data": png, "name": "a.png", "width": 100, "height": 50})).unwrap();
        let size = |s: &Session| selected_or_text_box(s).and_then(|(_, o)| o.frame().map(|(w, h, _)| (w, h))).unwrap();
        let before = size(&s);
        let mut f = build(&mut s, "crop").unwrap();
        set(&mut f, "left", "50");
        submit(&mut s, &f, 0).unwrap();
        let after = size(&s);
        assert!((after.0 - before.0 / 2.0).abs() < 0.5 && (after.1 - before.1).abs() < 0.5, "{before:?} {after:?}");
        assert_eq!(build(&mut s, "crop").unwrap().get("left"), "50");
    }

    #[test]
    fn the_page_background_is_set_and_removed() {
        let mut s = session("Surat");
        let mut f = build(&mut s, "watermark").unwrap();
        submit(&mut s, &f, 0).unwrap();
        assert!(s.doc.settings.watermark.is_none(), "a watermark needs text");
        set(&mut f, "text", "RAHASIA");
        submit(&mut s, &f, 0).unwrap();
        assert_eq!(build(&mut s, "watermark").unwrap().get("text"), "RAHASIA");
        submit(&mut s, &f, 1).unwrap();
        assert!(s.doc.settings.watermark.is_none());
        let mut color = build(&mut s, "pageColor").unwrap();
        set(&mut color, "color", "Blue");
        submit(&mut s, &color, 0).unwrap();
        assert_eq!(build(&mut s, "pageColor").unwrap().get("color"), "Blue");
        let borders = build(&mut s, "pageBorders").unwrap();
        submit(&mut s, &borders, 0).unwrap();
        assert!(s.doc.last_section.page_borders.is_some());
    }

    #[test]
    fn a_password_must_be_typed_twice_and_locks_the_saved_file() {
        let mut s = session("Rahasia");
        let mut f = build(&mut s, "password").unwrap();
        set(&mut f, "password", "kunci");
        assert!(submit(&mut s, &f, 0).is_err());
        set(&mut f, "again", "kunci");
        submit(&mut s, &f, 0).unwrap();
        let file = std::env::temp_dir().join(format!("lite-password-{}.docx", std::process::id()));
        let path = file.to_str().unwrap();
        s.run("file.saveAs", &json!({"path": path})).unwrap();
        let mut other = session("");
        let shut = other.run("file.open", &json!({"path": path})).unwrap_err().to_string();
        assert!(wordcraft_engine::io::needs_password(&shut), "{shut}");
        let open = other.run("file.open", &json!({"path": path, "password": "kunci"}));
        std::fs::remove_file(&file).ok();
        open.unwrap();
        other.run("select.all", &json!({})).unwrap();
        assert_eq!(other.selected_text().trim(), "Rahasia");
    }

    #[test]
    fn labels_and_envelopes_are_new_documents_with_the_address() {
        let mut s = session("Surat");
        for name in ["envelopes", "labels"] {
            let mut f = build(&mut s, name).unwrap();
            assert!(submit(&mut s, &f, 0).is_err(), "{name} needs an address");
            set(&mut f, "to1", "Ibu Sari");
            let before = s.documents().len();
            submit(&mut s, &f, 0).unwrap();
            assert_eq!(s.documents().len(), before + 1, "{name}");
            s.run("select.all", &json!({})).unwrap();
            assert!(s.selected_text().contains("Ibu Sari"), "{name}");
        }
    }

    #[test]
    fn a_caption_can_be_referred_to_and_listed() {
        let mut s = session("Lihat ");
        let mut f = build(&mut s, "caption").unwrap();
        set(&mut f, "text", "Balai warga");
        submit(&mut s, &f, 0).unwrap();
        // Back to the text above the caption, to refer to it there.
        s.run("caret.set", &json!({"pos": s.doc.start_of(wordcraft_doc::StoryRef::Body)})).unwrap();
        let cross = build(&mut s, "crossRef").unwrap();
        assert!(cross.get("paper").ends_with("Balai warga"), "{}", cross.get("paper"));
        submit(&mut s, &cross, 0).unwrap();
        let shown: Vec<_> = s
            .doc
            .para_at(&s.sel.focus)
            .unwrap()
            .objects
            .iter()
            .filter_map(|o| match o {
                wordcraft_doc::para::InlineObject::Field { instr, result, .. } => Some((instr.clone(), result.clone())),
                _ => None,
            })
            .collect();
        assert!(matches!(&shown[..], [(instr, result)] if instr.starts_with("REF") && result.contains("Balai warga")), "{shown:?}");
        let figures = build(&mut s, "figures").unwrap();
        submit(&mut s, &figures, 0).unwrap();
    }

    #[test]
    fn a_file_without_the_built_in_table_styles_still_offers_them() {
        let mut s = session("");
        let styles = std::sync::Arc::make_mut(&mut s.doc.styles);
        styles.styles.retain(|st| st.kind != super::StyleKind::Table);
        s.run("insert.table", &json!({"rows": 2, "cols": 2})).unwrap();
        let mut f = build(&mut s, "tableStyle").unwrap();
        f.field("paper").unwrap().choose("Grid Table 4 – Blue");
        submit(&mut s, &f, 0).unwrap();
        assert_eq!(build(&mut s, "tableStyle").unwrap().get("paper"), "Grid Table 4 – Blue");
    }

    #[test]
    fn a_table_takes_a_style_and_its_options() {
        let mut s = session("");
        assert!(build(&mut s, "tableStyle").is_none());
        s.run("insert.table", &json!({"rows": 2, "cols": 2})).unwrap();
        let mut f = build(&mut s, "tableStyle").unwrap();
        f.field("paper").unwrap().choose("Grid Table 1 Light");
        submit(&mut s, &f, 0).unwrap();
        assert_eq!(build(&mut s, "tableStyle").unwrap().get("paper"), "Grid Table 1 Light");
    }

    #[test]
    fn the_language_dialog_tells_spelling_which_dictionary_to_use() {
        let mut s = session("tanggal");
        let mut f = build(&mut s, "language").unwrap();
        set(&mut f, "format", "Indonesia");
        submit(&mut s, &f, 0).unwrap();
        assert_eq!(build(&mut s, "language").unwrap().get("format"), "Indonesia");
    }

    #[test]
    fn every_dialog_opens_and_accepts_its_own_values() {
        for name in DIALOGS {
            let mut s = session("Surat uji");
            let form = build(&mut s, name).unwrap_or_else(|| panic!("no dialog {name}"));
            let mut form = form;
            if let Some(to) = form.field("to1") {
                to.text = "Ibu Sari".to_owned();
            }
            if let Some(entry) = form.field(match name {
                "citation" => "title",
                "markIndex" => "text",
                _ => "",
            }) {
                entry.text = "Gerabah".to_owned();
            }
            submit(&mut s, &form, 0).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }

    #[test]
    fn indonesian_dialogs_are_whole_and_fit() {
        let words = crate::lang::tests::indonesian();
        let mut canvas = crate::desk::canvas::Canvas::new(1, 1);
        let mut s = session("Surat uji");
        let mut forms: Vec<Form> = DIALOGS
            .iter()
            .chain(&["find", "replace", "goto", "tabs", "splitCells", "formula", "bookmark", "newStyle", "autotext"])
            .map(|n| build(&mut s, n).unwrap())
            .collect();
        s.run("insert.table", &json!({"rows": 2, "cols": 2})).unwrap();
        forms.push(build(&mut s, "tableProperties").unwrap());
        forms.push(build(&mut s, "tableStyle").unwrap());
        s.run("insert.shape", &json!({"kind": "star"})).unwrap();
        forms.push(build(&mut s, "object").unwrap());
        s.run("mailings.recipients", &json!({"csv": "Nama\nSari\n"})).unwrap();
        forms.push(build(&mut s, "sortFilter").unwrap());
        for form in &forms {
            for (text, room) in form.words() {
                let shown = words.get(text).unwrap_or_else(|| panic!("{}: not translated: {text}", form.name));
                let w = canvas.width(shown, false);
                assert!(w <= room, "{}: {shown} is {w} wide, room {room}", form.name);
            }
        }
    }

    #[test]
    fn a_new_width_keeps_the_proportions_only_when_asked() {
        for keep in ["true", "false"] {
            let mut s = session("Surat");
            s.run("insert.shape", &json!({"kind": "star", "width": 100, "height": 50})).unwrap();
            let mut f = build(&mut s, "object").unwrap();
            set(&mut f, "width", "7,06");
            if f.get("keep") != keep {
                f.key(crate::desk::form::TAB, None, Default::default());
                f.key(crate::desk::form::TAB, None, Default::default());
                f.key(0x20, Some(' '), Default::default());
            }
            assert_eq!((f.get("keep").as_str(), submit(&mut s, &f, 0)), (keep, Ok(Next::Close)));
            let (w, h) = selected_or_text_box(&s).and_then(|(_, o)| o.frame().map(|(w, h, _)| (w, h))).unwrap();
            assert!(w > 199.0 && (h > 99.0) == (keep == "true"), "{w} x {h}");
        }
    }

    #[test]
    fn page_setup_changes_paper_and_margins_in_one_undo_step() {
        let mut s = session("Surat");
        let mut f = build(&mut s, "pageSetup").unwrap();
        set(&mut f, "paper", "F4 (215 x 330 mm)");
        set(&mut f, "left", "4");
        let before = s.doc.last_section.clone();
        assert_eq!(submit(&mut s, &f, 0), Ok(Next::Close));
        assert!(s.doc.last_section.page_h > 930.0 && s.doc.last_section.margin_left > before.margin_left);
        s.undo();
        assert_eq!(s.doc.last_section, before);
    }

    #[test]
    fn a_bad_number_changes_nothing() {
        let mut s = session("Surat");
        let mut f = build(&mut s, "paragraph").unwrap();
        set(&mut f, "align", "Centered");
        set(&mut f, "before", "banyak");
        let before = s.doc.clone();
        assert!(submit(&mut s, &f, 0).is_err());
        assert!(s.doc.same_content(&before));
    }
}
