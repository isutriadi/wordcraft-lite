//! The dialog that sorts and filters the recipients of a mail merge.

use serde_json::{Value, json};
use wordcraft_engine::Session;

use super::dialogs::{Reply, run, value_of};
use super::form::{Field, Form};
use crate::lang::tr;

const OPS: [(&str, &str); 6] = [
    ("Equals", "equal"),
    ("Does not equal", "notEqual"),
    ("Contains", "contains"),
    ("Does not contain", "notContains"),
    ("Is blank", "blank"),
    ("Is not blank", "notBlank"),
];

pub(super) fn form(s: &mut Session) -> Option<Form> {
    let now = run(s, "mailings.editRecipients", &json!({})).ok()?;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let none = tr("(None)").to_owned();
    let mut columns = vec![none.clone()];
    columns.extend(now["headers"].as_array().into_iter().flatten().map(text));
    let column = |id, label, at: &Value| {
        let at = text(at);
        let mut f = Field::choice(id, label, columns.clone(), if at.is_empty() { &none } else { &at });
        f.list.words = false;
        f
    };
    let (sort, rule) = (&now["sort"][0], &now["rules"][0]);
    let op = OPS.iter().find(|o| rule["op"] == o.1).map_or("Equals", |o| o.0);
    let fields = vec![
        column("sort", "Sort by", &sort["field"]),
        Field::check("descending", "Descending", sort["descending"] == true),
        column("field", "Filter field", &rule["field"]),
        Field::choice("op", "Comparison", OPS.iter().map(|o| o.0.to_owned()).collect(), op),
        Field::text("value", "Value", text(&rule["value"])),
    ];
    Some(Form::new("sortFilter", "Sort and Filter", fields, &["OK", "Cancel"]))
}

pub(super) fn submit(s: &mut Session, f: &Form) -> Reply<()> {
    // The first entry of either list stands for no column at all.
    let column = |id: &str| f.fields.iter().find(|x| x.id == id).filter(|x| x.list.sel.is_some_and(|i| i > 0)).map(|x| x.text.clone());
    let rules: Vec<Value> =
        column("field").map(|c| json!({"field": c, "op": value_of(&OPS, &f.get("op")), "value": f.get("value")})).into_iter().collect();
    let sort: Vec<Value> = column("sort").map(|c| json!({"field": c, "descending": f.get("descending") == "true"})).into_iter().collect();
    run(s, "mailings.filterRecipients", &json!({"rules": rules, "sort": sort}))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Session, form, json, submit};

    #[test]
    fn recipients_are_sorted_and_filtered_and_the_dialog_remembers() {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("mailings.recipients", &json!({"csv": "Nama,Kota\nSari,Palu\nBudi,Palu\nAni,Makassar\n"})).unwrap();
        let mut f = form(&mut s).unwrap();
        for (id, i) in [("sort", 1), ("field", 2)] {
            let field = f.field(id).unwrap();
            field.list.sel = Some(i);
            field.text = field.list.items[i].clone();
        }
        f.field("value").unwrap().set("Palu".into());
        submit(&mut s, &f).unwrap();
        assert_eq!(s.merge.rows.len(), 2);
        let again = form(&mut s).unwrap();
        assert_eq!((again.get("sort"), again.get("field"), again.get("value")), ("Nama".into(), "Kota".into(), "Palu".into()));
        assert_eq!(s.run("mailings.editRecipients", &json!({})).unwrap()["records"], 2);
    }
}
