//! Classic command strip for the direct X11 editor. No background animation.
use crate::direct::draft::Mark;
use crate::icons::{self, Icon};

const MENUS: [(&str, &str); 5] = [("File", "nosq"), ("Edit", "zyxcvaf"), ("View", "r-+"), ("Format", "bu"), ("Tools", "g")];
const TOOLS: [(char, &Icon); 12] = [
    ('n', &icons::NEW),
    ('o', &icons::OPEN),
    ('s', &icons::SAVE),
    ('x', &icons::CUT),
    ('c', &icons::COPY),
    ('v', &icons::PASTE),
    ('z', &icons::UNDO),
    ('y', &icons::UNDO),
    ('b', &icons::BOLD),
    ('u', &icons::UNDERLINE),
    ('f', &icons::FIND),
    ('g', &icons::COUNT),
];

const MENU_WIDTH: i16 = 70;
const MENU_HEIGHT: i16 = 22;
const ROW: i16 = 21;
const TOOL_Y: i16 = 25;
const SIZE: i16 = 26;

fn name(cmd: char) -> &'static str {
    match cmd {
        'n' => "New",
        'o' => "Open...",
        's' => "Save As...",
        'q' => "Close",
        'z' => "Undo",
        'y' => "Redo",
        'x' => "Cut",
        'c' => "Copy",
        'v' => "Paste",
        'a' => "Select All",
        'f' => "Find...",
        'r' => "Ruler",
        '-' => "Smaller Text",
        '+' => "Larger Text",
        'b' => "Bold",
        'u' => "Underline",
        'g' => "Word Count",
        _ => "",
    }
}

fn tool_x(index: usize) -> i16 {
    9 + 28 * index as i16 + 7 * [3, 6, 8, 10].iter().filter(|&&start| start <= index).count() as i16
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Focus {
    Menu(usize, usize),
    Tool(usize),
}

fn command(menu: usize, item: usize) -> char {
    char::from(MENUS[menu].1.as_bytes()[item])
}

fn prev(i: usize, len: usize) -> usize {
    (i + len - 1) % len
}

impl Focus {
    pub(crate) fn key(&mut self, key: u32) -> Option<char> {
        match self {
            Self::Menu(menu, item) => {
                let len = MENUS[*menu].1.len();
                match key {
                    0xff51 => *self = Self::Menu(prev(*menu, MENUS.len()), 0),
                    0xff53 => *self = Self::Menu((*menu + 1) % MENUS.len(), 0),
                    0xff52 => *item = prev(*item, len),
                    0xff54 => *item = (*item + 1) % len,
                    0xff0d | 0xff8d | 0x20 => return Some(command(*menu, *item)),
                    _ => {}
                }
            }
            Self::Tool(i) => match key {
                0xff51 | 0xff52 => *i = prev(*i, TOOLS.len()),
                0xff53 | 0xff54 => *i = (*i + 1) % TOOLS.len(),
                0xff0d | 0xff8d | 0x20 => return Some(TOOLS[*i].0),
                _ => {}
            },
        }
        None
    }

    pub(crate) fn hint(self) -> String {
        let cmd = match self {
            Self::Tool(i) => TOOLS[i].0,
            Self::Menu(menu, item) => command(menu, item),
        };
        format!("{}   Ctrl+{}    Arrows: move    Enter: choose    Esc: return", name(cmd), cmd.to_ascii_uppercase())
    }
}

use super::{BLACK, BLUE, FACE, LEFT, Result, SHADOW, Screen, WHITE};
use x11rb::protocol::xproto::{ChangeGCAux, ConnectionExt, Rectangle};

impl Screen {
    fn popup(&self, menu: usize) -> (i16, i16) {
        let width = (self.cell * 21 + 16).min(self.width - 4);
        ((menu as i16 * MENU_WIDTH + 3).min(self.width - width - 3), width)
    }

    pub(crate) fn hit(&self, focus: &mut Option<Focus>, x: i16, y: i16) -> Option<char> {
        let old = focus.take();
        if (0..MENU_HEIGHT).contains(&y) && (3..3 + MENU_WIDTH * MENUS.len() as i16).contains(&x) {
            let menu = ((x - 3) / MENU_WIDTH) as usize;
            if !matches!(old, Some(Focus::Menu(i, _)) if i == menu) {
                *focus = Some(Focus::Menu(menu, 0));
            }
        } else if let Some(Focus::Menu(menu, _)) = old {
            let (left, width) = self.popup(menu);
            if (left..left + width).contains(&x) && y >= MENU_HEIGHT + 2 {
                let item = ((y - MENU_HEIGHT - 2) / ROW) as usize;
                return MENUS[menu].1.as_bytes().get(item).copied().map(char::from);
            }
        } else if (TOOL_Y..TOOL_Y + SIZE).contains(&y) {
            return TOOLS.iter().enumerate().find(|(i, _)| (tool_x(*i)..tool_x(*i) + SIZE).contains(&x)).map(|(_, tool)| tool.0);
        }
        None
    }

    fn bevel(&self, x: i16, y: i16, w: i16, h: i16, down: bool) -> Result<()> {
        let (light, dark) = if down { (BLUE, WHITE) } else { (WHITE, SHADOW) };
        self.fill(x, y, w, h, dark)?;
        self.fill(x, y, w - 1, h - 1, light)?;
        self.fill(x + 1, y + 1, w - 2, h - 2, if down { 0xc0daef } else { FACE })
    }

    fn checked(&self, command: char) -> bool {
        match command {
            'b' => self.emphasis.has(Mark::BOLD),
            'u' => self.emphasis.has(Mark::UNDERLINE),
            _ => false,
        }
    }

    pub(super) fn strip(&self, focus: Option<Focus>, hide_ruler: bool) -> Result<()> {
        for (i, (title, _)) in MENUS.iter().enumerate() {
            let x = 3 + MENU_WIDTH * i as i16;
            let (fg, bg) = if matches!(focus, Some(Focus::Menu(menu, _)) if menu == i) { (WHITE, BLUE) } else { (BLACK, FACE) };
            self.fill(x, 1, MENU_WIDTH, 20, bg)?;
            self.text(x + 5, 1, title.as_bytes(), fg, bg)?;
        }
        self.fill(0, MENU_HEIGHT, self.width, 1, SHADOW)?;
        self.fill(0, MENU_HEIGHT + 1, self.width, 1, WHITE)?;
        // Each request draws all spans of one ink across the entire toolbar.
        let mut inks: [Vec<Rectangle>; 16] = Default::default();
        for (i, (cmd, icon)) in TOOLS.iter().enumerate() {
            let x = tool_x(i);
            if matches!(i, 3 | 6 | 8 | 10) {
                self.fill(x - 5, TOOL_Y + 2, 1, 22, SHADOW)?;
                self.fill(x - 4, TOOL_Y + 2, 1, 22, WHITE)?;
            }
            let active = focus == Some(Focus::Tool(i)) || self.checked(*cmd);
            self.bevel(x, TOOL_Y, SIZE, SIZE, active)?;
            let inset = if active { 6 } else { 5 };
            if focus == Some(Focus::Tool(i)) {
                self.fill(x + 2, TOOL_Y + SIZE - 3, SIZE - 4, 2, BLUE)?;
            }
            icons::runs(icon, *cmd == 'y', |color, left, row, width| {
                inks[color].push(Rectangle { x: x + inset + left as i16, y: TOOL_Y + inset + row as i16, width: width as u16, height: 1 });
            });
        }
        for (index, spans) in inks.iter().enumerate().filter(|(_, spans)| !spans.is_empty()) {
            self.conn.change_gc(self.gc, &ChangeGCAux::new().foreground(self.pixel(icons::rgb(index))))?;
            self.conn.poly_fill_rectangle(self.win, self.gc, spans)?;
        }
        if self.width >= 390 + 26 * self.cell {
            self.text(390, 28, format!("F10 Menu   F6 Tools   {}px", self.cell).as_bytes(), BLACK, FACE)?;
        }
        self.fill(0, 53, self.width, 1, SHADOW)?;
        if !hide_ruler {
            self.ruler()?;
        }
        Ok(())
    }

    fn ruler(&self) -> Result<()> {
        self.fill(LEFT, 56, self.cols() as i16 * self.cell, 21, WHITE)?;
        let mut ticks = Vec::with_capacity(self.cols());
        for i in 0..self.cols() {
            let x = LEFT + i as i16 * self.cell;
            if i % 10 == 0 && i + 3 <= self.cols() {
                self.text(x, 55, i.to_string().as_bytes(), BLACK, WHITE)?;
            }
            ticks.push(Rectangle { x, y: 73, width: 1, height: if i % 5 == 0 { 4 } else { 2 } });
        }
        self.conn.change_gc(self.gc, &ChangeGCAux::new().foreground(self.pixel(SHADOW)))?;
        self.conn.poly_fill_rectangle(self.win, self.gc, &ticks)?;
        Ok(())
    }

    pub(super) fn dropdown(&self, menu: usize, selected: usize, hide_ruler: bool) -> Result<()> {
        let (x, w) = self.popup(menu);
        let items = MENUS[menu].1;
        self.bevel(x, MENU_HEIGHT, w, items.len() as i16 * ROW + 4, false)?;
        for (i, cmd) in items.chars().enumerate() {
            let y = MENU_HEIGHT + 2 + i as i16 * ROW;
            let (fg, bg) = if i == selected { (WHITE, BLUE) } else { (BLACK, FACE) };
            self.fill(x + 2, y, w - 4, ROW, bg)?;
            let checked = self.checked(cmd) || (cmd == 'r' && !hide_ruler);
            let label = format!("{}{}", if checked { "* " } else { "" }, name(cmd));
            self.text(x + 6, y, label.as_bytes(), fg, bg)?;
            if w >= 19 * self.cell + 10 {
                self.text(x + w - self.cell * 6 - 6, y, format!("Ctrl+{}", cmd.to_ascii_uppercase()).as_bytes(), fg, bg)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Focus;

    #[test]
    fn keyboard_selects_commands_in_both_bars() {
        let mut focus = Focus::Menu(0, 0);
        focus.key(0xff51);
        assert_eq!(focus.key(0xff0d), Some('g'));
        focus.key(0xff53);
        focus.key(0xff52);
        assert_eq!(focus.key(0xff0d), Some('q'));
        let mut focus = Focus::Tool(0);
        focus.key(0xff51);
        assert_eq!(focus.key(0xff0d), Some('g'));
    }
}
