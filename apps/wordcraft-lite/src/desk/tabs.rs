//! Tab stops: the Tabs dialog, and the marks on the ruler.
use serde_json::{Value, json};
use wordcraft_doc::props::{TAB_POS_EPS, TabAlign, TabLeader, TabStop};
use wordcraft_engine::Session;

use super::canvas::{Canvas, INK, R};
use super::chrome::Popup;
use super::dialogs::{self, Next, cm, pt, run};
use super::form::{Field, Form, number};
use super::menu::STOP_CONTEXT;
use super::{App, Drag};
use crate::Result;
use crate::lang::{fill, tr};

/// The kinds of stop, in the order the box beside the ruler offers them.
const KINDS: [(&str, TabAlign); 5] =
    [("Left", TabAlign::Left), ("Center", TabAlign::Center), ("Right", TabAlign::Right), ("Decimal", TabAlign::Decimal), ("Bar", TabAlign::Bar)];
/// The leaders, each shown as a sample of what fills the gap.
const LEADERS: [(&str, TabLeader); 5] = [
    ("None", TabLeader::None),
    ("..........", TabLeader::Dot),
    ("----------", TabLeader::Hyphen),
    ("__________", TabLeader::Underscore),
    ("··········", TabLeader::MiddleDot),
];
pub(super) const BUTTONS: [&str; 4] = ["Set", "Delete", "Clear All", "OK"];
/// Farthest stop the engine keeps, in centimetres.
const FARTHEST: f64 = 55.0;
/// How far above or below the ruler a mark is let go to take it away.
const OUT: i32 = 10;

fn name_of<T: PartialEq>(table: &[(&'static str, T)], value: &T) -> &'static str {
    table.iter().find(|t| t.1 == *value).map_or("", |t| t.0)
}

fn value_of<T: Copy + Default>(table: &[(&'static str, T)], name: &str) -> T {
    table.iter().find(|t| t.0 == name).map(|t| t.1).unwrap_or_default()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < TAB_POS_EPS
}

/// The stops of the paragraph with the cursor, its style's included.
fn stops(s: &Session) -> Vec<TabStop> {
    let para = s.doc.para_at(&s.sel.focus).map(|p| s.doc.styles.resolve_para(&p.props));
    para.map(|p| p.tabs.iter().copied().filter(|t| t.align != TabAlign::Clear && t.pos.is_finite()).collect()).unwrap_or_default()
}

fn centimetres(pos: f32) -> String {
    number(cm(&json!(pos)))
}

fn line(stop: &TabStop) -> String {
    let mut text = format!("{} cm   {}", centimetres(stop.pos), tr(name_of(&KINDS, &stop.align)));
    if let Some(c) = stop.leader.char() {
        text.extend([' ', ' ', ' ', c, c, c, c, c]);
    }
    text
}

// ---- The dialog ----

pub(super) fn build(s: &Session) -> Form {
    let fields = vec![
        Field::text("pos", "Position (cm)", ""),
        Field::list("stops", Vec::new(), None, 6),
        Field::choice("align", "Alignment", KINDS.iter().map(|k| k.0.to_owned()).collect(), "Left").half(),
        Field::choice("leader", "Leader", LEADERS.iter().map(|k| k.0.to_owned()).collect(), "None").half(),
        Field::number("default", "Default tab stops (cm)", cm(&json!(s.doc.settings.default_tab))),
    ];
    let mut form = Form::new("tabs", "Tabs", fields, &BUTTONS);
    list(s, &mut form, stops(s).first().map(|t| t.pos));
    form
}

/// List the paragraph's stops and choose the one at `at`.
pub(super) fn list(s: &Session, form: &mut Form, at: Option<f32>) {
    let stops = stops(s);
    if let Some(f) = form.field("stops") {
        f.list.items = stops.iter().map(line).collect();
        f.list.sel = at.and_then(|at| stops.iter().position(|t| near(t.pos, at)));
        f.list.reveal();
    }
    picked(s, form);
}

/// Show the chosen stop in the other fields.
pub(super) fn picked(s: &Session, form: &mut Form) {
    let stop = chosen(s, form);
    if let Some(f) = form.field("pos") {
        f.set(stop.map(|t| centimetres(t.pos)).unwrap_or_default());
    }
    let Some(stop) = stop else { return };
    for (id, name) in [("align", name_of(&KINDS, &stop.align)), ("leader", name_of(&LEADERS, &stop.leader))] {
        if let Some(f) = form.field(id) {
            f.choose(name);
        }
    }
}

fn chosen(s: &Session, form: &mut Form) -> Option<TabStop> {
    let i = form.field("stops")?.list.sel?;
    stops(s).get(i).copied()
}

/// The stop the fields describe.
fn described(f: &Form) -> dialogs::Reply<TabStop> {
    let at = f.num("pos")?;
    if !(0.0..=FARTHEST).contains(&at) {
        return Err(tr("Enter a position from 0 to 55 cm").into());
    }
    Ok(TabStop { pos: pt(at) as f32, align: value_of(&KINDS, &f.get("align")), leader: value_of(&LEADERS, &f.get("leader")) })
}

/// Carry out a button. The list is brought up to date afterwards by [`after`].
pub(super) fn submit(s: &mut Session, f: &Form, button: usize) -> dialogs::Reply<Next> {
    match BUTTONS.get(button) {
        Some(&"Set") => {
            run(s, "para.tabs", &json!({"set": [described(f)?]}))?;
            Ok(Next::Stay(fill(tr("Tab stop set at {0} cm"), &[&f.get("pos")])))
        }
        Some(&"Delete") => {
            let at = described(f)?.pos;
            let Some(stop) = stops(s).into_iter().find(|t| near(t.pos, at)) else { return Err(tr("There is no tab stop there").into()) };
            run(s, "para.tabs", &json!({"clear": [stop.pos]}))?;
            Ok(Next::Stay(fill(tr("Tab stop at {0} cm removed"), &[&centimetres(stop.pos)])))
        }
        Some(&"Clear All") => {
            run(s, "para.tabs", &json!({"clearAll": true}))?;
            Ok(Next::Stay("Tab stops cleared".into()))
        }
        _ => {
            // A position typed but not set yet counts too.
            if !f.get("pos").is_empty() {
                let stop = described(f)?;
                if !stops(s).iter().any(|t| near(t.pos, stop.pos) && (t.align, t.leader) == (stop.align, stop.leader)) {
                    run(s, "para.tabs", &json!({"set": [stop]}))?;
                }
            }
            if f.changed("default") {
                let every = f.num("default")?;
                if !(0.1..=FARTHEST).contains(&every) {
                    return Err(tr("Enter default tab stops from 0.1 to 55 cm").into());
                }
                run(s, "para.tabs", &json!({"default": pt(every)}))?;
            }
            Ok(Next::Close)
        }
    }
}

/// Bring the list up to date after a button that keeps the dialog open.
pub(super) fn after(s: &Session, f: &mut Form, button: usize) {
    let at = if button == 0 { described(f).ok().map(|t| t.pos) } else { None };
    list(s, f, at);
}

// ---- The ruler ----

/// A stop held by the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Held {
    /// Where it was, unless it is new.
    from: Option<f32>,
    stop: TabStop,
    /// Letting go here takes it away.
    out: bool,
}

impl Held {
    /// The stops as they are if the pointer lets go now.
    pub fn among(self, stops: impl Iterator<Item = TabStop>) -> Vec<TabStop> {
        let mut all: Vec<_> = stops.filter(|t| self.from.is_none_or(|from| !near(t.pos, from))).collect();
        if !self.out {
            all.retain(|t| !near(t.pos, self.stop.pos));
            all.push(self.stop);
        }
        all
    }
}

/// The mark of a stop: a stem with a foot on the side the text goes to.
pub(super) fn draw_mark(c: &mut Canvas, x: i32, y: i32, align: TabAlign) {
    c.fill(R::new(x, y, 2, 7), INK);
    let foot = match align {
        TabAlign::Left => (x, 7),
        TabAlign::Right => (x - 5, 7),
        TabAlign::Center | TabAlign::Decimal => (x - 4, 10),
        TabAlign::Bar | TabAlign::Clear => return,
    };
    c.fill(R::new(foot.0, y + 5, foot.1, 2), INK);
    if align == TabAlign::Decimal {
        c.fill(R::new(x + 4, y + 1, 2, 2), INK);
    }
}

impl App {
    /// The box at the left of the ruler with the kind of the next stop.
    pub(super) fn kind_rect(&self) -> R {
        let r = self.ruler_rect();
        if r.empty() { r } else { R::new(1, r.y + 1, 18, 17) }
    }

    /// Choose the next kind of stop, or the one before.
    pub(super) fn turn_kind(&mut self, back: bool) {
        let at = KINDS.iter().position(|k| k.1 == self.kind).unwrap_or(0);
        let (name, kind) = KINDS[(at + if back { KINDS.len() - 1 } else { 1 }) % KINDS.len()];
        self.kind = kind;
        self.say(&fill(tr("New tab stops: {0}"), &[tr(name)]));
        let r = self.kind_rect();
        self.mark(r);
    }

    /// The stop marked near a point of the ruler.
    pub(super) fn stop_at(&self, x: i32) -> Option<TabStop> {
        self.ruler.tabs.iter().min_by_key(|t| (x - t.0).abs()).filter(|t| (x - t.0).abs() <= 6).map(|t| t.1)
    }

    /// Open the dialog at the stop at `pos`.
    pub(super) fn open_stops(&mut self, pos: f32) {
        let mut form = build(&self.s);
        list(&self.s, &mut form, Some(pos));
        self.show(form);
    }

    /// The menu that changes one stop.
    pub(super) fn stop_menu(&mut self, pos: f32) {
        self.stop = pos;
        let entries = self.entries(STOP_CONTEXT);
        let at = self.ruler.tabs.iter().find(|t| near(t.1.pos, pos)).map_or(0, |t| t.0);
        self.show_menu(None, entries, at, self.ruler_rect().bottom());
    }

    pub(super) fn is_stop_menu(&self) -> bool {
        matches!(&self.popup, Some(Popup::Menu { levels, .. }) if levels.iter().any(|l| l.has("ui:stop:dialog")))
    }

    fn open_stop(&self) -> Option<TabStop> {
        stops(&self.s).into_iter().find(|t| near(t.pos, self.stop))
    }

    /// Whether the stop whose menu is open has this kind or leader.
    pub(super) fn stop_is(&self, to: &str) -> bool {
        self.open_stop().is_some_and(|t| json!(t.align) == to || json!(t.leader) == to)
    }

    /// Carry out an entry of a stop's menu.
    pub(super) fn change_stop(&mut self, to: &str) -> Result<()> {
        let Some(stop) = self.open_stop() else { return Ok(()) };
        if to == "dialog" {
            self.open_stops(stop.pos);
            return Ok(());
        }
        let params = restyle(stop, to);
        self.command("para.tabs", &params)
    }

    /// Take hold of the stop at a point of the ruler, or of a new one.
    pub(super) fn press_stop(&mut self, x: i32, found: Option<TabStop>) -> Result<()> {
        let new = TabStop { pos: self.snap(x), align: self.kind, leader: TabLeader::None };
        self.drag = Some(Drag::Stop(Held { from: found.map(|t| t.pos), stop: found.unwrap_or(new), out: false }));
        self.tell_stop();
        Ok(())
    }

    pub(super) fn drag_stop(&mut self, held: Held, x: i32, y: i32) {
        // A shaky click leaves a stop where it is.
        if held.from == Some(held.stop.pos) && !held.out && (x - self.click.1).abs() < 3 && (y - self.click.2).abs() < 3 {
            return;
        }
        let r = self.ruler_rect();
        let now = Held {
            stop: TabStop { pos: self.snap(x.clamp(self.ruler.text.0, self.ruler.text.1)), ..held.stop },
            out: y < r.y - OUT || y >= r.bottom() + OUT,
            ..held
        };
        if now != held {
            self.drag = Some(Drag::Stop(now));
            self.touched = true;
            self.tell_stop();
        }
    }

    fn tell_stop(&mut self) {
        let Some(Drag::Stop(held)) = self.drag else { return };
        if held.out {
            self.say("Let go to remove the tab stop");
        } else {
            self.say(&fill(tr("Tab stop: {0} cm"), &[&centimetres(held.stop.pos)]));
        }
    }

    pub(super) fn drop_stop(&mut self, held: Held) -> Result<()> {
        self.notice.clear();
        if let Some(params) = change(held) {
            return self.command("para.tabs", &params);
        }
        // A click without a drag opens the menu that changes the stop.
        if let (Some(from), false) = (held.from, held.out) {
            self.stop_menu(from);
        }
        Ok(())
    }
}

/// The `para.tabs` parameters for an entry of a stop's menu: a kind, a leader or `remove`.
fn restyle(stop: TabStop, to: &str) -> Value {
    let mut next = json!(stop);
    match to {
        "remove" => return json!({"clear": [stop.pos]}),
        _ if KINDS.iter().any(|k| json!(k.1) == to) => next["align"] = json!(to),
        _ => next["leader"] = json!(to),
    }
    json!({"set": [next]})
}

/// The `para.tabs` parameters for a stop let go, if that changes anything.
fn change(held: Held) -> Option<Value> {
    match (held.from, held.out) {
        (None, true) => None,
        (Some(from), true) => Some(json!({"clear": [from]})),
        (None, false) => Some(json!({"set": [held.stop]})),
        (Some(from), false) if near(from, held.stop.pos) => None,
        (Some(from), false) => Some(json!({"clear": [from], "set": [held.stop]})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": "Nama\t: Indra"})).unwrap();
        s
    }

    fn fill_in(f: &mut Form, values: &[(&str, &str)]) {
        for (id, value) in values {
            f.field(id).unwrap().text = (*value).to_owned();
        }
    }

    /// Press a button the way the window does.
    fn press(s: &mut Session, f: &mut Form, button: &str) -> Next {
        let button = BUTTONS.iter().position(|b| *b == button).unwrap();
        let next = dialogs::submit(s, f, button).unwrap();
        after(s, f, button);
        next
    }

    fn shown(s: &Session) -> Vec<(String, TabAlign, TabLeader)> {
        stops(s).iter().map(|t| (centimetres(t.pos), t.align, t.leader)).collect()
    }

    #[test]
    fn the_dialog_sets_lists_changes_and_deletes_stops() {
        let mut s = session();
        let mut f = build(&s);
        fill_in(&mut f, &[("pos", "3")]);
        press(&mut s, &mut f, "Set");
        fill_in(&mut f, &[("pos", "12,5"), ("align", "Decimal"), ("leader", "..........")]);
        press(&mut s, &mut f, "Set");
        let decimal = ("12.5".to_owned(), TabAlign::Decimal, TabLeader::Dot);
        assert_eq!(shown(&s), [("3".to_owned(), TabAlign::Left, TabLeader::None), decimal.clone()]);
        // Choosing the first stop fills the fields with it, and Delete takes only that one.
        f.field("stops").unwrap().list.sel = Some(0);
        picked(&s, &mut f);
        assert_eq!((f.get("pos"), f.get("align"), f.get("leader")), ("3".into(), "Left".into(), "None".into()));
        press(&mut s, &mut f, "Delete");
        assert_eq!(shown(&s), [decimal]);
        assert_eq!(f.field("stops").unwrap().list.items.len(), 1);
        press(&mut s, &mut f, "Clear All");
        assert!(shown(&s).is_empty() && f.field("stops").unwrap().list.items.is_empty());
    }

    #[test]
    fn ok_keeps_a_typed_position_and_the_default_spacing() {
        let mut s = session();
        let mut f = build(&s);
        fill_in(&mut f, &[("pos", "4"), ("default", "2")]);
        assert_eq!(press(&mut s, &mut f, "OK"), Next::Close);
        assert_eq!(shown(&s), [("4".to_owned(), TabAlign::Left, TabLeader::None)]);
        assert_eq!(centimetres(s.doc.settings.default_tab), "2");
        // Opened again and left alone, it changes nothing.
        let (before, mut f) = (s.doc.clone(), build(&s));
        press(&mut s, &mut f, "OK");
        assert!(s.doc.same_content(&before));
    }

    #[test]
    fn a_stop_dragged_on_the_ruler_moves_once_and_keeps_its_kind() {
        let mut s = session();
        s.run("para.tabs", &json!({"set": [{"pos": 100, "align": "right", "leader": "dot"}]})).unwrap();
        let old = stops(&s)[0];
        let held = Held { from: Some(old.pos), stop: old, out: false };
        assert_eq!(change(held), None);
        s.run("para.tabs", &change(Held { stop: TabStop { pos: 150.0, ..old }, ..held }).unwrap()).unwrap();
        assert_eq!(stops(&s), [TabStop { pos: 150.0, ..old }]);
        s.undo();
        assert_eq!(stops(&s), [old]);
        s.run("para.tabs", &change(Held { out: true, ..held }).unwrap()).unwrap();
        assert!(stops(&s).is_empty());
    }

    #[test]
    fn the_menu_of_a_stop_changes_its_kind_leader_or_removes_it() {
        let mut s = session();
        s.run("para.tabs", &json!({"set": [{"pos": 100}, {"pos": 200, "leader": "hyphen"}]})).unwrap();
        for to in ["decimal", "dot"] {
            let params = restyle(stops(&s)[0], to);
            s.run("para.tabs", &params).unwrap();
        }
        let first = TabStop { pos: 100.0, align: TabAlign::Decimal, leader: TabLeader::Dot };
        let second = TabStop { pos: 200.0, align: TabAlign::Left, leader: TabLeader::Hyphen };
        assert_eq!(stops(&s), [first, second]);
        s.run("para.tabs", &restyle(first, "remove")).unwrap();
        assert_eq!(stops(&s), [second]);
    }
}
