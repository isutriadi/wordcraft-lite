//! Tab stops of RTF files. `craft-rtf` neither reads nor writes them, so they travel through it as short marks in the
//! text: private-use characters around the number of a list of stops. The marks never leave this module.

use std::rc::Rc;
use std::sync::Arc;

use craft_rtf::{Token, Tokens};
use wordcraft_doc::props::{TabAlign, TabLeader, TabStop};
use wordcraft_doc::{Block, CharProps, Document, Paragraph};

const OPEN: char = '\u{F5A1}';
const CLOSE: char = '\u{F5A2}';
/// Most stops kept for a paragraph, as `para.tabs` does.
const MAX_STOPS: usize = 64;
/// Tables nested deeper than this keep no stops.
const MAX_DEPTH: usize = 16;

/// Every paragraph of the document: the body, its tables, and headers, notes, comments and text boxes.
fn each(doc: &mut Document, change: &mut dyn FnMut(&mut Paragraph)) {
    fn blocks(all: &mut [Arc<Block>], depth: usize, change: &mut dyn FnMut(&mut Paragraph)) {
        for block in all {
            match Arc::make_mut(block) {
                Block::Para(p) => change(p),
                Block::Table(t) if depth < MAX_DEPTH => {
                    t.rows.iter_mut().flat_map(|r| r.cells.iter_mut()).for_each(|c| blocks(&mut c.blocks, depth + 1, change));
                }
                Block::Table(_) => {}
            }
        }
    }
    blocks(&mut doc.body, 0, change);
    for part in doc.parts.values_mut() {
        blocks(&mut part.blocks, 0, change);
    }
}

// ---- Writing ----

fn twips(pt: f32) -> i32 {
    (pt * 20.0).round() as i32
}

/// The control words of a paragraph's stops.
fn words(stops: &[TabStop]) -> String {
    let mut out = String::new();
    for t in stops {
        out.push_str(match t.leader {
            TabLeader::None => "",
            TabLeader::Dot => "\\tldot",
            TabLeader::MiddleDot => "\\tlmdot",
            TabLeader::Hyphen => "\\tlhyph",
            TabLeader::Underscore => "\\tlul",
        });
        let (kind, at) = match t.align {
            TabAlign::Left => ("", "\\tx"),
            TabAlign::Center => ("\\tqc", "\\tx"),
            TabAlign::Right => ("\\tqr", "\\tx"),
            TabAlign::Decimal => ("\\tqdec", "\\tx"),
            TabAlign::Bar => ("", "\\tb"),
            TabAlign::Clear => continue,
        };
        out.push_str(&format!("{kind}{at}{}", twips(t.pos)));
    }
    out
}

/// A copy of `doc` with a mark in each paragraph that has stops, and the control words the marks stand for. `None`
/// when no paragraph has any.
pub(crate) fn mark(doc: &Document) -> Option<(Document, Vec<String>)> {
    let styles = doc.styles.clone();
    let (mut marked, mut all) = (doc.clone(), Vec::new());
    each(&mut marked, &mut |p| {
        let words = words(&styles.resolve_para(&p.props).tabs);
        if !words.is_empty() && p.insert_text(0, &format!("{OPEN}{}{CLOSE}", all.len()), &CharProps::default()).is_ok() {
            all.push(words);
        }
    });
    (!all.is_empty()).then_some((marked, all))
}

/// Where a paragraph's formatting starts in the text written so far. The number of a list item has a `\pard` of its own.
fn formatting(out: &str) -> Option<usize> {
    out.rmatch_indices("\\pard").map(|(i, _)| i).find(|i| !out[..*i].ends_with("\\listtext")).map(|i| i + "\\pard".len())
}

/// Turn the marks in the written file into control words after their paragraph's `\pard`.
pub(crate) fn unmark(rtf: &str, all: &[String]) -> String {
    let (open, close) = (craft_rtf::esc(&OPEN.to_string()), craft_rtf::esc(&CLOSE.to_string()));
    let mut out = String::with_capacity(rtf.len() + all.iter().map(String::len).sum::<usize>());
    let mut rest = rtf;
    while let Some((before, after)) = rest.split_once(open.as_str()) {
        out.push_str(before);
        let Some((number, tail)) = after.split_once(close.as_str()) else {
            rest = after;
            break;
        };
        if let (Some(words), Some(at)) = (number.parse::<usize>().ok().and_then(|i| all.get(i)), formatting(&out)) {
            out.insert_str(at, words);
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// Name the spacing of the default stops in the file's header, unless it is RTF's own.
pub(crate) fn with_default_stops(rtf: String, every: f32) -> String {
    if twips(every) == 720 { rtf } else { rtf.replacen("\\deff0", &format!("\\deff0\\deftab{}", twips(every)), 1) }
}

// ---- Reading ----

/// The spacing of the default stops, in points, when the file names one. It comes before the text.
pub(crate) fn default_stops(bytes: &[u8]) -> Option<f32> {
    Tokens::new(bytes).take_while(|t| !matches!(t, Token::Word { name: "pard" | "par", .. })).find_map(|t| match t {
        Token::Word { name: "deftab", param: Some(every) } if (20..=31680).contains(&every) => Some(every as f32 / 20.0),
        _ => None,
    })
}

/// Groups whose text is not the document's.
const SKIPPED: [&str; 12] =
    ["fonttbl", "colortbl", "stylesheet", "info", "pict", "object", "fldinst", "listtext", "pntext", "bkmkstart", "bkmkend", "shpinst"];

#[derive(Clone, Default)]
struct State {
    stops: Rc<Vec<TabStop>>,
    align: TabAlign,
    leader: TabLeader,
    skipped: bool,
}

/// The file with a mark at the end of each paragraph that has stops, and the lists the marks stand for. `None` when it
/// sets no stops.
pub(crate) fn mark_file(bytes: &[u8]) -> Option<(Vec<u8>, Vec<Rc<Vec<TabStop>>>)> {
    if !bytes.windows(3).any(|w| w == b"\\tx" || w == b"\\tb") {
        return None;
    }
    let (mut st, mut stack) = (State::default(), Vec::new());
    let mut lists: Vec<Rc<Vec<TabStop>>> = Vec::new();
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / 8);
    let (mut copied, mut text) = (0, false);
    let mut tokens = Tokens::new(bytes);
    loop {
        let at = tokens.offset();
        let Some(token) = tokens.next() else { break };
        // Whether a paragraph ends here. Only `\par` ends one that may be empty.
        let ends = match token {
            Token::Open => {
                stack.push(st.clone());
                false
            }
            Token::Close => stack.len() == 1 && text,
            Token::Star => {
                st.skipped = true;
                false
            }
            Token::Word { name, param } => {
                word(&mut st, name, param);
                name == "par" || (text && matches!(name, "cell" | "nestcell" | "sect"))
            }
            Token::Symbol(b'\n' | b'\r') => true,
            Token::Text(_) | Token::Hex(_) | Token::Symbol(_) => {
                text |= !st.skipped;
                false
            }
            Token::Bin(_) => false,
        };
        if ends && !st.skipped {
            text = false;
            if !st.stops.is_empty() {
                if lists.last().is_none_or(|l| !Rc::ptr_eq(l, &st.stops)) {
                    lists.push(st.stops.clone());
                }
                out.extend_from_slice(&bytes[copied..at]);
                let mark = format!("{{\\plain\\uc0\\u{} {}\\u{} }}", OPEN as u32 as u16 as i16, lists.len() - 1, CLOSE as u32 as u16 as i16);
                out.extend_from_slice(mark.as_bytes());
                copied = at;
            }
        }
        if token == Token::Close {
            st = stack.pop().unwrap_or_default();
        }
    }
    out.extend_from_slice(&bytes[copied..]);
    (!lists.is_empty()).then_some((out, lists))
}

fn word(st: &mut State, name: &str, param: Option<i32>) {
    match name {
        "pard" => (st.stops, st.align, st.leader) = Default::default(),
        "tqc" => st.align = TabAlign::Center,
        "tqr" => st.align = TabAlign::Right,
        "tqdec" => st.align = TabAlign::Decimal,
        "tldot" => st.leader = TabLeader::Dot,
        "tlmdot" => st.leader = TabLeader::MiddleDot,
        "tlhyph" => st.leader = TabLeader::Hyphen,
        "tlul" | "tlth" => st.leader = TabLeader::Underscore,
        "tx" | "tb" => {
            let align = if name == "tb" { TabAlign::Bar } else { st.align };
            let stop = TabStop { pos: param.unwrap_or(0) as f32 / 20.0, align, leader: st.leader };
            (st.align, st.leader) = Default::default();
            if st.stops.len() < MAX_STOPS && stop.pos.abs() <= 1584.0 {
                let stops = Rc::make_mut(&mut st.stops);
                stops.retain(|t| t.pos != stop.pos);
                stops.push(stop);
                stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
            }
        }
        _ if SKIPPED.contains(&name) => st.skipped = true,
        _ => {}
    }
}

/// Take the marks out of the document that was read, and give their paragraphs the stops.
pub(crate) fn unmark_doc(doc: &mut Document, lists: &[Rc<Vec<TabStop>>]) {
    each(doc, &mut |p| {
        while let Some(from) = p.text.find(OPEN) {
            let Some(len) = p.text[from..].find(CLOSE) else { return };
            let number = p.text[from + OPEN.len_utf8()..from + len].parse::<usize>();
            if let Some(stops) = number.ok().and_then(|i| lists.get(i)) {
                p.props.tabs = Some(stops.to_vec());
            }
            if p.delete(from, from + len + CLOSE.len_utf8()).is_err() {
                return;
            }
        }
    });
}
