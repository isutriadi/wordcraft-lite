//! The dialog that changes what a paragraph or character style looks like.

use serde_json::{Map, Value, json};
use wordcraft_doc::props::{Align, CharProps, LineSpacing, ParaProps, TextColor, Underline};
use wordcraft_doc::styles::StyleKind;
use wordcraft_engine::Session;

use super::dialogs::{COLORS, fonts, run, value_of};
use super::form::{Field, Form, number};

const ALIGNS: [(&str, &str); 4] = [("Left", "left"), ("Center", "center"), ("Right", "right"), ("Justified", "justify")];
const SPACINGS: [(&str, f32); 4] = [("Single", 1.0), ("1.15 lines", 1.15), ("1.5 lines", 1.5), ("Double", 2.0)];
const CM: f32 = 72.0 / 2.54;

/// The dialog for the style called `name`, filled with what the style gives now.
pub(super) fn form(s: &Session, name: &str) -> Option<Form> {
    let sheet = &s.doc.styles;
    let st = sheet.find(name).filter(|st| matches!(st.kind, StyleKind::Paragraph | StyleKind::Character))?;
    let paragraph = st.kind == StyleKind::Paragraph;
    let chr = if paragraph {
        sheet.resolve_char_in(Some(&st.id), None, &CharProps::default())
    } else {
        sheet.resolve_char_in(None, None, &CharProps { style: Some(st.id.clone()), ..CharProps::default() })
    };
    let color = match chr.color {
        TextColor::Rgb(c) => format!("{:02X}{:02X}{:02X}", c.0, c.1, c.2),
        TextColor::Auto => "auto".into(),
    };
    let color = COLORS.iter().find(|c| c.1.eq_ignore_ascii_case(&color)).map_or("", |c| c.0);
    let strings = |t: &[&str]| t.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    let mut fields = vec![
        Field::choice("font", "Font", fonts(), &chr.font),
        Field::text("size", "Size", number(f64::from(chr.size))),
        Field::choice("color", "Color", COLORS.iter().map(|c| c.0.to_owned()).collect(), color),
        Field::check("bold", "Bold", chr.bold),
        Field::check("italic", "Italic", chr.italic),
        Field::check("underline", "Underline", chr.underline != Underline::None),
    ];
    if paragraph {
        let para = sheet.resolve_para(&ParaProps { style: Some(st.id.clone()), ..ParaProps::default() });
        let align = match para.align {
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "justify",
            _ => "left",
        };
        let align = ALIGNS.iter().find(|a| a.1 == align).map_or("", |a| a.0);
        let spacing = match para.line_spacing {
            LineSpacing::Multiple(m) => SPACINGS.iter().find(|l| (l.1 - m).abs() < 0.001).map_or("", |l| l.0),
            _ => "",
        };
        let next = st.next.as_deref().and_then(|n| sheet.get(n)).map_or(st.name.as_str(), |n| n.name.as_str());
        let mut styles: Vec<String> = sheet.styles.iter().filter(|x| x.kind == StyleKind::Paragraph && !x.hidden).map(|x| x.name.clone()).collect();
        styles.sort_by_cached_key(|n| n.to_lowercase());
        let mut following = Field::choice("paper", "Next style", styles, next);
        following.list.words = false;
        fields.extend([
            Field::choice("align", "Alignment", strings(&ALIGNS.map(|a| a.0)), align),
            Field::choice("format", "Line spacing", strings(&SPACINGS.map(|l| l.0)), spacing),
            Field::number("before", "Before (pt)", f64::from(para.space_before)),
            Field::number("after", "After (pt)", f64::from(para.space_after)),
            Field::number("by", "First line (cm)", f64::from(para.indent_first / CM)),
            following,
        ]);
    }
    let mut form = Form::new("modifyStyle", "Modify Style", fields, &["OK", "Cancel"]);
    form.subject = st.name.clone();
    form.message = st.name.clone();
    Some(form)
}

/// Change the style in the parts the user changed, and nothing else.
pub(super) fn submit(s: &mut Session, f: &Form) -> Result<(), String> {
    let (mut chr, mut para) = (Map::new(), Map::new());
    let mut all = Map::new();
    if f.changed("font") {
        chr.insert("font".into(), json!(f.get("font")));
    }
    if f.changed("size") {
        chr.insert("size".into(), json!(f.num("size")?));
    }
    if f.changed("color") {
        chr.insert("color".into(), json!(value_of(&COLORS, &f.get("color"))));
    }
    for key in ["bold", "italic"] {
        if f.changed(key) {
            chr.insert(key.into(), json!(f.on(key)));
        }
    }
    if f.changed("underline") {
        chr.insert("underline".into(), json!(if f.on("underline") { Underline::Single } else { Underline::None }));
    }
    if f.changed("align") {
        para.insert("align".into(), json!(value_of(&ALIGNS, &f.get("align"))));
    }
    if f.changed("format")
        && let Some(l) = SPACINGS.iter().find(|l| l.0 == f.get("format"))
    {
        para.insert("lineSpacing".into(), json!(LineSpacing::Multiple(l.1)));
    }
    for (field, key) in [("before", "spaceBefore"), ("after", "spaceAfter")] {
        if f.changed(field) {
            para.insert(key.into(), json!(f.num(field)?));
        }
    }
    if f.changed("by") {
        para.insert("indentFirst".into(), json!(f.num("by")? * f64::from(CM)));
    }
    if f.changed("paper")
        && let Some(next) = s.doc.styles.find(&f.get("paper"))
    {
        all.insert("next".into(), json!(next.id));
    }
    for (key, part) in [("chr", chr), ("para", para)] {
        if !part.is_empty() {
            all.insert(key.into(), Value::Object(part));
        }
    }
    if !all.is_empty() {
        all.insert("style".into(), json!(f.subject));
        run(s, "styles.modify", &Value::Object(all))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_engine::doc::Document;

    #[test]
    fn a_changed_style_restyles_its_text_and_keeps_the_rest() {
        let mut s = Session::new(Document::new());
        s.run("text.insert", &json!({"text": "Judul"})).unwrap();
        s.run("styles.apply", &json!({"style": "Heading 1"})).unwrap();
        let before = s.doc.styles.resolve_char_in(Some("Heading1"), None, &CharProps::default());
        let mut f = form(&s, "Heading 1").unwrap();
        f.field("size").unwrap().set("20".into());
        f.field("align").unwrap().choose("Center");
        f.field("format").unwrap().choose("Double");
        submit(&mut s, &f).unwrap();
        let after = s.doc.styles.resolve_char_in(Some("Heading1"), None, &CharProps::default());
        assert_eq!((after.size, after.font, after.bold), (20.0, before.font, before.bold));
        let again = form(&s, "Heading 1").unwrap();
        assert_eq!((again.get("align"), again.get("format")), ("Center".into(), "Double".into()));
    }

    #[test]
    fn a_dialog_left_alone_changes_nothing() {
        let mut s = Session::new(Document::new());
        let f = form(&s, "Normal").unwrap();
        submit(&mut s, &f).unwrap();
        assert!(!s.can_undo());
    }
}
