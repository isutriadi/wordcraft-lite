//! Rich Text Format (`.rtf`) import and export via `craft-rtf`.

use wordcraft_doc::Document;

use crate::{from_shared, rtf_tabs, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    let marked = rtf_tabs::mark_file(bytes);
    let shared = craft_rtf::doc::import(marked.as_ref().map_or(bytes, |m| m.0.as_slice()))?;
    let mut doc = from_shared(shared)?;
    if let Some(every) = rtf_tabs::default_stops(bytes) {
        doc.settings.default_tab = every;
    }
    if let Some((_, lists)) = marked {
        rtf_tabs::unmark_doc(&mut doc, &lists);
    }
    Ok(doc)
}

pub fn parse(bytes: &[u8]) -> Result<crate::model::Flow, String> {
    let shared = craft_rtf::doc::import(bytes)?;
    Ok(craft_flow::from_doc(&shared))
}

pub fn export(doc: &Document) -> Result<String, String> {
    let rtf = match rtf_tabs::mark(doc) {
        Some((marked, words)) => rtf_tabs::unmark(&craft_rtf::doc::export(&to_shared(&marked)?), &words),
        None => craft_rtf::doc::export(&to_shared(doc)?),
    };
    Ok(rtf_tabs::with_default_stops(rtf, doc.settings.default_tab))
}
