//! Menus and toolbars as data. An action is an engine command with JSON parameters, or `ui:` and a window action.
use crate::icons::{self, Icon};

pub(super) struct Item {
    pub label: &'static str,
    pub keys: &'static str,
    pub act: &'static str,
}

const fn item(label: &'static str, keys: &'static str, act: &'static str) -> Item {
    Item { label, keys, act }
}

/// A line between groups.
const LINE: Item = item("", "", "");

pub(super) struct Menu {
    pub title: &'static str,
    pub items: &'static [Item],
}

pub(super) const MENUS: [Menu; 9] = [
    Menu {
        title: "&File",
        items: &[
            item("&New", "Ctrl+N", "ui:new"),
            item("&Open...", "Ctrl+O", "ui:open"),
            item("&Close", "Ctrl+W", "ui:close"),
            LINE,
            item("&Save", "Ctrl+S", "ui:save"),
            item("Save &As...", "F12", "ui:saveAs"),
            item("&Export PDF...", "", "ui:pdf"),
            LINE,
            item("Page Set&up...", "", "ui:pageSetup"),
            item("&Print...", "Ctrl+P", "ui:print"),
            LINE,
            item("Propert&ies...", "", "ui:properties"),
            LINE,
            item("E&xit", "Alt+F4", "ui:exit"),
        ],
    },
    Menu {
        title: "&Edit",
        items: &[
            item("&Undo", "Ctrl+Z", "edit.undo"),
            item("&Redo", "Ctrl+Y", "edit.redo"),
            LINE,
            item("Cu&t", "Ctrl+X", "edit.cut"),
            item("&Copy", "Ctrl+C", "edit.copy"),
            item("&Paste", "Ctrl+V", "ui:paste"),
            item("Paste as Te&xt", "Ctrl+Shift+V", "ui:pasteText"),
            item("Cle&ar", "Del", "text.delete"),
            item("Select A&ll", "Ctrl+A", "select.all"),
            LINE,
            item("&Find...", "Ctrl+F", "ui:find"),
            item("R&eplace...", "Ctrl+H", "ui:replace"),
            item("&Go To...", "F5", "ui:goto"),
        ],
    },
    Menu {
        title: "&View",
        items: &[
            item("&Draft", "", "view.draft"),
            item("&Page Layout", "", "view.printLayout"),
            item("&Outline", "", "view.outline"),
            LINE,
            item("&Ruler", "", "ui:ruler"),
            item("Dra&wing Toolbar", "", "ui:drawing"),
            item("&Header", "", "insert.editHeader"),
            item("&Footer", "", "insert.editFooter"),
            item("&Close Header and Footer", "", "insert.closeHeader"),
            LINE,
            item("Formatting &Marks", "Ctrl+Shift+8", "view.marks"),
            item("Fi&eld Codes", "Alt+F9", "view.fieldCodes"),
            LINE,
            item("Fi&t Page Width", "", "ui:fitWidth"),
            item("&Zoom...", "", "ui:zoom"),
        ],
    },
    Menu {
        title: "&Insert",
        items: &[
            item("Page &Break", "Ctrl+Enter", "text.pageBreak"),
            item("&Section Break", "", r#"layout.break {"kind":"nextPage"}"#),
            item("&Column Break", "", "text.columnBreak"),
            item("Page N&umbers...", "", "ui:pageNumbers"),
            item("Date and &Time...", "", "ui:date"),
            item("S&ymbol...", "", "ui:symbol"),
            item("E&quation", "Alt+=", "insert.equation"),
            LINE,
            item("Foot&note...", "", "ui:footnote"),
            item("&Endnote...", "", "ui:endnote"),
            item("Co&mment...", "", "ui:comment"),
            item("Table &of Contents", "", "references.toc"),
            LINE,
            item("&Picture...", "", "ui:picture"),
            item("S&hape...", "", "ui:shapeList"),
            item("Te&xt Box", "", "ui:draw:textBox"),
            item("Fi&le...", "", "ui:insertFile"),
            LINE,
            item("Boo&kmark...", "", "ui:bookmark"),
            item("Hyperl&ink...", "Ctrl+K", "ui:link"),
        ],
    },
    Menu {
        title: "F&ormat",
        items: &[
            item("&Font...", "Ctrl+D", "ui:font"),
            item("&Paragraph...", "", "ui:paragraph"),
            item("&Bullets", "", "para.bullets"),
            item("&Numbering", "", "para.numbering"),
            item("Borders and S&hading...", "", "ui:borders"),
            LINE,
            item("&Columns...", "", "ui:columns"),
            item("&Tabs...", "", "ui:tabs"),
            item("&Drop Cap", "", "insert.dropCap"),
            item("Change Cas&e", "Shift+F3", "format.changeCase"),
            LINE,
            item("Ob&ject...", "", "ui:object"),
            item("&Style...", "", "ui:style"),
            item("C&opy Formatting", "Ctrl+Shift+C", "edit.copyFormat"),
            item("Paste Fo&rmatting", "", "edit.pasteFormat"),
            item("Cle&ar Formatting", "", "format.clear"),
        ],
    },
    Menu {
        title: "&Tools",
        items: &[
            item("&Word Count...", "", "ui:count"),
            item("Check &Spelling", "", "ui:spelling"),
            item("&AutoCorrect...", "", "ui:autocorrect"),
            LINE,
            item("&Track Changes", "Ctrl+Shift+E", "review.trackChanges"),
            item("&Next Change", "", "review.nextChange"),
            item("A&ccept Change", "", "review.accept"),
            item("&Reject Change", "", "review.reject"),
            LINE,
            item("&Update Fields", "F9", "references.updateFields"),
        ],
    },
    Menu {
        title: "T&able",
        items: &[
            item("&Insert Table...", "", "ui:table"),
            LINE,
            item("Insert Row &Above", "", "table.insertRowAbove"),
            item("Insert Row &Below", "", "table.insertRowBelow"),
            item("Insert Column &Left", "", "table.insertColumnLeft"),
            item("Insert Column Ri&ght", "", "table.insertColumnRight"),
            item("&Delete Row", "", "table.deleteRow"),
            item("Delete &Column", "", "table.deleteColumn"),
            item("Delete Tabl&e", "", "table.deleteTable"),
            LINE,
            item("Select Ro&w", "", "table.selectRow"),
            item("Select Col&umn", "", "table.selectColumn"),
            item("Selec&t Table", "", "table.selectTable"),
            item("&Merge Cells", "", "table.merge"),
            item("S&plit Cells...", "", "ui:splitCells"),
            LINE,
            item("&Sort Ascending", "", "table.sort"),
            item("&Heading Row Repeats", "", "table.repeatHeader"),
            item("Table P&roperties...", "", "ui:tableProperties"),
        ],
    },
    // Filled with the open documents when shown.
    Menu { title: "&Window", items: &[] },
    Menu { title: "&Help", items: &[item("&Keyboard Shortcuts...", "F1", "ui:keys"), item("&About Ruztpi WordCraft...", "", "ui:about")] },
];

/// Shown by the right mouse button and Shift+F10.
pub(super) const CONTEXT: &[Item] = &[
    item("Cu&t", "Ctrl+X", "edit.cut"),
    item("&Copy", "Ctrl+C", "edit.copy"),
    item("&Paste", "Ctrl+V", "ui:paste"),
    LINE,
    item("&Font...", "Ctrl+D", "ui:font"),
    item("Pa&ragraph...", "", "ui:paragraph"),
    item("&Bullets", "", "para.bullets"),
    item("&Numbering", "", "para.numbering"),
];

/// The same for a picture, shape or text box.
pub(super) const OBJECT_CONTEXT: &[Item] = &[
    item("Cu&t", "Ctrl+X", "edit.cut"),
    item("&Copy", "Ctrl+C", "edit.copy"),
    item("&Paste", "Ctrl+V", "ui:paste"),
    item("Cle&ar", "Del", "text.delete"),
    LINE,
    item("&Rotate", "", "arrange.rotate"),
    item("Ob&ject...", "", "ui:object"),
];

/// The same inside an equation, under what can be done to the structure at the caret.
pub(super) const EQUATION_CONTEXT: &[Item] = &[
    item("&Paste", "Ctrl+V", "ui:paste"),
    LINE,
    item("On Its &Own Line", "", "equation.display"),
    item("&Number", "", "equation.number"),
    item("&Built Up", "", r#"equation.convert {"to":"professional"}"#),
    item("On One &Line", "", r#"equation.convert {"to":"linear"}"#),
    LINE,
    item("L&eave Equation", "Esc", "equation.exit"),
];

pub(super) enum Tool {
    Button {
        icon: &'static Icon,
        mirror: bool,
        tip: &'static str,
        act: &'static str,
    },
    /// A drop-down list: `ui:` action and width.
    Combo {
        tip: &'static str,
        act: &'static str,
        w: i32,
    },
    /// A gallery, with an equation in linear form as its face.
    Sample {
        text: &'static str,
        tip: &'static str,
        act: &'static str,
    },
    Gap,
}

impl Tool {
    pub fn tip(&self) -> Option<&'static str> {
        match self {
            Self::Button { tip, .. } | Self::Combo { tip, .. } | Self::Sample { tip, .. } => Some(tip),
            Self::Gap => None,
        }
    }

    pub fn act(&self) -> Option<&'static str> {
        match self {
            Self::Button { act, .. } | Self::Combo { act, .. } | Self::Sample { act, .. } => Some(act),
            Self::Gap => None,
        }
    }
}

const fn sample(text: &'static str, tip: &'static str, act: &'static str) -> Tool {
    Tool::Sample { text, tip, act }
}

const fn tool(icon: &'static Icon, tip: &'static str, act: &'static str) -> Tool {
    Tool::Button { icon, mirror: false, tip, act }
}

const fn flipped(icon: &'static Icon, tip: &'static str, act: &'static str) -> Tool {
    Tool::Button { icon, mirror: true, tip, act }
}

const fn combo(tip: &'static str, act: &'static str, w: i32) -> Tool {
    Tool::Combo { tip, act, w }
}

/// The toolbars under the page, one of which can show.
pub(super) const DRAWING: usize = 2;
pub(super) const EQUATION: usize = 3;

pub(super) const BARS: [&[Tool]; 4] = [
    &[
        tool(&icons::NEW, "New (Ctrl+N)", "ui:new"),
        tool(&icons::OPEN, "Open (Ctrl+O)", "ui:open"),
        tool(&icons::SAVE, "Save (Ctrl+S)", "ui:save"),
        Tool::Gap,
        tool(&icons::PRINT, "Print (Ctrl+P)", "ui:print"),
        tool(&icons::SPELL, "Check spelling", "ui:spelling"),
        Tool::Gap,
        tool(&icons::CUT, "Cut (Ctrl+X)", "edit.cut"),
        tool(&icons::COPY, "Copy (Ctrl+C)", "edit.copy"),
        tool(&icons::PASTE, "Paste (Ctrl+V)", "ui:paste"),
        tool(&icons::BRUSH, "Copy formatting, then paste it (Ctrl+Shift+C)", "edit.formatPainter"),
        Tool::Gap,
        tool(&icons::UNDO, "Undo (Ctrl+Z)", "edit.undo"),
        flipped(&icons::UNDO, "Redo (Ctrl+Y)", "edit.redo"),
        Tool::Gap,
        tool(&icons::LINK, "Hyperlink (Ctrl+K)", "ui:link"),
        tool(&icons::TABLE, "Insert table", "ui:table"),
        tool(&icons::COLUMNS, "Columns", "ui:columns"),
        tool(&icons::PICTURE, "Insert picture", "ui:picture"),
        tool(&icons::DRAWING, "Show or hide the Drawing toolbar", "ui:drawing"),
        Tool::Gap,
        tool(&icons::FIND, "Find (Ctrl+F)", "ui:find"),
        tool(&icons::MARKS, "Show or hide formatting marks (Ctrl+Shift+8)", "view.marks"),
        combo("Zoom", "ui:zoomList", 72),
    ],
    &[
        combo("Style", "ui:styleList", 112),
        combo("Font", "ui:fontList", 150),
        combo("Font size", "ui:sizeList", 50),
        Tool::Gap,
        tool(&icons::BOLD, "Bold (Ctrl+B)", "format.bold"),
        tool(&icons::ITALIC, "Italic (Ctrl+I)", "format.italic"),
        tool(&icons::UNDERLINE, "Underline (Ctrl+U)", "format.underline"),
        Tool::Gap,
        tool(&icons::LEFT, "Align left (Ctrl+L)", "para.alignLeft"),
        tool(&icons::CENTER, "Center (Ctrl+E)", "para.alignCenter"),
        flipped(&icons::LEFT, "Align right (Ctrl+R)", "para.alignRight"),
        tool(&icons::JUSTIFY, "Justify (Ctrl+J)", "para.justify"),
        Tool::Gap,
        tool(&icons::NUMBERS, "Numbering", "para.numbering"),
        tool(&icons::BULLETS, "Bullets", "para.bullets"),
        flipped(&icons::INDENT, "Decrease indent", "para.outdent"),
        tool(&icons::INDENT, "Increase indent (Ctrl+M)", "para.indent"),
        Tool::Gap,
        tool(&icons::HIGHLIGHT, "Highlight", "ui:highlightList"),
        tool(&icons::COLOR, "Font color", "ui:colorList"),
    ],
    &[
        combo("More shapes", "ui:shapeList", 130),
        Tool::Gap,
        tool(&icons::LINE, "Line", "ui:draw:line"),
        tool(&icons::ARROW, "Arrow", "ui:draw:lineArrow"),
        tool(&icons::RECTANGLE, "Rectangle", "ui:draw:rectangle"),
        tool(&icons::OVAL, "Oval", "ui:draw:ellipse"),
        tool(&icons::TEXT_BOX, "Text Box", "ui:draw:textBox"),
        Tool::Gap,
        tool(&icons::BUCKET, "Fill color", "ui:fillList"),
        tool(&icons::PEN, "Line color", "ui:lineList"),
        tool(&icons::WEIGHTS, "Line width", "ui:weightList"),
        Tool::Gap,
        tool(&icons::ROTATE, "Rotate right", "arrange.rotate"),
        tool(&icons::SIZE, "Size and position", "ui:object"),
    ],
    &[
        combo("Ready-made formulas", "ui:math:formulas", 130),
        Tool::Gap,
        sample("x/y", "Fractions", "ui:math:fraction"),
        sample("x^2", "Subscripts and Superscripts", "ui:math:script"),
        sample("√x", "Radicals", "ui:math:radical"),
        sample("∫", "Integrals", "ui:math:integral"),
        sample("∑", "Sums and other large operators", "ui:math:largeOperator"),
        sample("(x)", "Brackets", "ui:math:bracket"),
        sample("sin", "Functions", "ui:math:function"),
        sample("x\u{20d7}", "Accents", "ui:math:accent"),
        sample("lim", "Limits and logarithms", "ui:math:limitLog"),
        sample("≜", "Common Operators", "ui:math:operator"),
        sample("[⋱]", "Matrices", "ui:math:matrix"),
        Tool::Gap,
        sample("±", "Basic Math", "ui:math:Basic Math"),
        sample("α", "Greek Letters", "ui:math:Greek Letters"),
        sample("ℝ", "Letter-Like Symbols", "ui:math:Letter-Like Symbols"),
        sample("⊕", "Operators", "ui:math:Operators"),
        sample("→", "Arrows", "ui:math:Arrows"),
        sample("≰", "Negated Relations", "ui:math:Negated Relations"),
        sample("𝒜", "Scripts", "ui:math:Scripts"),
        sample("∠", "Geometry", "ui:math:Geometry"),
    ],
];

/// Command and parameters of an engine action.
pub(super) fn parse(act: &str) -> (&str, serde_json::Value) {
    let (id, json) = act.split_once(' ').unwrap_or((act, "{}"));
    (id, serde_json::from_str(json).unwrap_or_else(|_| serde_json::json!({})))
}

/// Position of the item whose access key is `key`.
pub(super) fn access<'a>(mut labels: impl Iterator<Item = &'a str>, key: char) -> Option<usize> {
    labels.position(|l| l.split_once('&').and_then(|(_, rest)| rest.chars().next()).is_some_and(|c| c.eq_ignore_ascii_case(&key)))
}

#[cfg(test)]
mod tests {
    use super::{BARS, CONTEXT, EQUATION_CONTEXT, MENUS, OBJECT_CONTEXT, Tool, access, parse};
    use crate::lang::tests::indonesian;

    #[test]
    fn indonesian_menus_are_whole_and_their_access_keys_unique() {
        let words = indonesian();
        let word = |text: &str| words.get(text).unwrap_or_else(|| panic!("not translated: {text}")).as_str();
        let unique = |labels: Vec<&str>| {
            for (i, label) in labels.iter().enumerate() {
                let key = label.split_once('&').and_then(|(_, r)| r.chars().next()).unwrap_or_else(|| panic!("no key: {label}"));
                assert_eq!(access(labels.iter().copied(), key), Some(i), "{label}");
            }
        };
        let labels = |items: &[super::Item]| unique(items.iter().filter(|i| !i.label.is_empty()).map(|i| word(i.label)).collect());
        unique(MENUS.iter().map(|m| word(m.title)).collect());
        MENUS.iter().for_each(|m| labels(m.items));
        labels(CONTEXT);
        labels(OBJECT_CONTEXT);
        labels(EQUATION_CONTEXT);
        for tool in BARS.iter().copied().flatten() {
            tool.tip().map(word);
        }
    }

    #[test]
    fn every_action_exists_and_access_keys_are_unique() {
        let session = wordcraft_engine::Session::new(wordcraft_doc::Document::new());
        let known = |act: &str| {
            if !act.is_empty() && !act.starts_with("ui:") {
                assert!(session.registry.get(parse(act).0).is_some(), "{act}");
            }
        };
        for menu in &MENUS {
            for (i, item) in menu.items.iter().enumerate().filter(|(_, i)| !i.label.is_empty()) {
                known(item.act);
                let key = item.label.split_once('&').and_then(|(_, r)| r.chars().next()).unwrap_or_else(|| panic!("no key: {}", item.label));
                assert_eq!(access(menu.items.iter().map(|i| i.label), key), Some(i), "{}", item.label);
            }
        }
        for tool in BARS.iter().copied().flatten() {
            if let Tool::Button { act, .. } = tool {
                known(act);
            }
        }
    }
}
