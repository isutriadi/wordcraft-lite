//! Menus and toolbars as data. An action is an engine command with JSON parameters, or `ui:` and a window action.
use crate::icons::{self, Icon};

pub(super) struct Item {
    pub label: &'static str,
    pub keys: &'static str,
    pub act: &'static str,
    /// The menu this item opens, for an item without an action.
    pub items: &'static [Item],
}

const fn item(label: &'static str, keys: &'static str, act: &'static str) -> Item {
    Item { label, keys, act, items: &[] }
}

const fn sub(label: &'static str, items: &'static [Item]) -> Item {
    Item { label, keys: "", act: "", items }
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
            item("&New...", "", "ui:pane:new"),
            item("&Open...", "Ctrl+O", "ui:open"),
            item("&Close", "Ctrl+W", "ui:close"),
            LINE,
            item("&Save", "Ctrl+S", "ui:save"),
            item("Save &As...", "F12", "ui:saveAs"),
            item("Pass&word...", "", "ui:password"),
            item("&Export PDF...", "", "ui:pdf"),
            item("&Recover Documents...", "", "ui:recover"),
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
            item("Clip&board...", "", "ui:pane:clipboard"),
            LINE,
            sub("Cle&ar", &[item("&Formatting", "", "format.clear"), item("&Contents", "Del", "text.delete")]),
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
            item("T&ask Pane", "Ctrl+F1", "ui:pane"),
            item("&Comments", "", "ui:pane:comments"),
            item("Doc&ument Map", "", "ui:pane:map"),
            sub(
                "&Toolbars",
                &[item("&Standard", "", "ui:standardBar"), item("&Formatting", "", "ui:formattingBar"), item("&Drawing", "", "ui:drawing")],
            ),
            item("&Ruler", "", "ui:ruler"),
            LINE,
            sub(
                "&Header and Footer",
                &[
                    item("&Header", "", "insert.editHeader"),
                    item("&Footer", "", "insert.editFooter"),
                    item("&Close Header and Footer", "", "insert.closeHeader"),
                ],
            ),
            item("Mar&kup", "", "review.markup"),
            item("Formatting &Marks", "Ctrl+Shift+8", "view.marks"),
            item("Fi&eld Codes", "Alt+F9", "view.fieldCodes"),
            LINE,
            item("Page &Width", "", "ui:fitWidth"),
            item("&Zoom...", "", "ui:zoom"),
        ],
    },
    Menu {
        title: "&Insert",
        items: &[
            sub(
                "&Break",
                &[
                    item("&Page", "Ctrl+Enter", "text.pageBreak"),
                    item("&Column", "", "text.columnBreak"),
                    LINE,
                    item("Section, &Next Page", "", r#"layout.break {"kind":"nextPage"}"#),
                    item("Section, Same Pa&ge", "", r#"layout.break {"kind":"continuous"}"#),
                    item("Section, &Even Page", "", r#"layout.break {"kind":"evenPage"}"#),
                    item("Section, &Odd Page", "", r#"layout.break {"kind":"oddPage"}"#),
                ],
            ),
            item("Page N&umbers...", "", "ui:pageNumbers"),
            item("Page Number Form&at...", "", "ui:pageFormat"),
            item("Date and &Time...", "", "ui:date"),
            item("&Symbol...", "", "ui:symbol"),
            item("Aut&oText...", "Alt+F3", "ui:autotext"),
            item("Co&mment...", "", "ui:comment"),
            LINE,
            sub(
                "Refere&nce",
                &[
                    item("&Footnote...", "", "ui:footnote"),
                    item("&Endnote...", "", "ui:endnote"),
                    item("&Table of Contents", "", "references.toc"),
                    LINE,
                    item("&Caption...", "", "ui:caption"),
                    item("Cross-&reference...", "", "ui:crossRef"),
                    item("Table of Fi&gures...", "", "ui:figures"),
                    LINE,
                    item("Citati&on...", "", "ui:citation"),
                    item("&Bibliography...", "", "ui:bibliography"),
                    item("Citation St&yle...", "", "ui:citeStyle"),
                    LINE,
                    item("Mar&k Index Entry...", "", "ui:markIndex"),
                    item("Inde&x...", "", "ui:index"),
                    item("&Update Lists", "", "references.updateFigures"),
                ],
            ),
            LINE,
            sub("&Picture", &[item("&From File...", "", "ui:picture"), item("&Shape...", "", "ui:shapeList")]),
            item("Te&xt Box", "", "ui:draw:textBox"),
            item("Fi&le...", "", "ui:insertFile"),
            item("E&quation", "Alt+=", "insert.equation"),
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
            item("B&ullets and Numbering...", "", "ui:lists"),
            item("Borders and S&hading...", "", "ui:borders"),
            sub(
                "Bac&kground",
                &[
                    item("Printed &Watermark...", "", "ui:watermark"),
                    item("Page &Color...", "", "ui:pageColor"),
                    item("Page &Borders...", "", "ui:pageBorders"),
                ],
            ),
            LINE,
            item("&Columns...", "", "ui:columns"),
            item("&Tabs...", "", "ui:tabs"),
            item("&Drop Cap", "", "insert.dropCap"),
            sub("Text D&irection", &[item("&Left to Right", "", "para.ltr"), item("&Right to Left", "", "para.rtl")]),
            sub(
                "Change Cas&e",
                &[
                    item("&Sentence case.", "", r#"format.changeCase {"mode":"sentence"}"#),
                    item("&lowercase", "", r#"format.changeCase {"mode":"lower"}"#),
                    item("&UPPERCASE", "", r#"format.changeCase {"mode":"upper"}"#),
                    item("&Title Case", "", r#"format.changeCase {"mode":"title"}"#),
                    item("t&OGGLE cASE", "", r#"format.changeCase {"mode":"toggle"}"#),
                ],
            ),
            LINE,
            item("&Styles and Formatting...", "", "ui:pane:styles"),
            item("Modify St&yle...", "", "ui:modifyStyle"),
            item("C&opy Formatting", "Ctrl+Shift+C", "edit.copyFormat"),
            item("Paste Fo&rmatting", "", "edit.pasteFormat"),
            LINE,
            item("Ob&ject...", "", "ui:object"),
        ],
    },
    Menu {
        title: "&Tools",
        items: &[
            item("Check &Spelling", "F7", "ui:spelling"),
            item("La&nguage...", "", "ui:language"),
            item("&Word Count...", "", "ui:count"),
            LINE,
            item("&Track Changes", "Ctrl+Shift+E", "review.trackChanges"),
            sub(
                "&Changes",
                &[
                    item("&Next Change", "", "review.nextChange"),
                    item("&Previous Change", "", "review.previousChange"),
                    LINE,
                    item("A&ccept Change", "", "review.accept"),
                    item("&Reject Change", "", "review.reject"),
                    LINE,
                    item("&Accept All", "", "review.acceptAll"),
                    item("Reject A&ll", "", "review.rejectAll"),
                ],
            ),
            LINE,
            sub(
                "&Letters and Mailings",
                &[item("&Mail Merge...", "", "ui:pane:merge"), item("&Envelopes...", "", "ui:envelopes"), item("&Labels...", "", "ui:labels")],
            ),
            item("&AutoCorrect...", "", "ui:autocorrect"),
            item("&Update Fields", "F9", "references.updateFields"),
        ],
    },
    Menu {
        title: "T&able",
        items: &[
            sub(
                "&Insert",
                &[
                    item("&Table...", "", "ui:table"),
                    LINE,
                    item("Column to the &Left", "", "table.insertColumnLeft"),
                    item("Column to the &Right", "", "table.insertColumnRight"),
                    LINE,
                    item("Row &Above", "", "table.insertRowAbove"),
                    item("Row &Below", "", "table.insertRowBelow"),
                ],
            ),
            sub(
                "&Delete",
                &[
                    item("&Table", "", "table.deleteTable"),
                    item("&Column", "", "table.deleteColumn"),
                    item("&Row", "", "table.deleteRow"),
                    item("C&ell", "", "table.deleteCells"),
                ],
            ),
            sub(
                "Sele&ct",
                &[
                    item("&Table", "", "table.selectTable"),
                    item("&Column", "", "table.selectColumn"),
                    item("&Row", "", "table.selectRow"),
                    item("C&ell", "", "table.selectCell"),
                ],
            ),
            LINE,
            item("Table St&yle...", "", "ui:tableStyle"),
            sub(
                "Cell Alig&nment",
                &[
                    item("Top &Left", "", r#"table.cellAlign {"value":"topLeft"}"#),
                    item("Top C&enter", "", r#"table.cellAlign {"value":"topCenter"}"#),
                    item("Top &Right", "", r#"table.cellAlign {"value":"topRight"}"#),
                    item("Middle Le&ft", "", r#"table.cellAlign {"value":"centerLeft"}"#),
                    item("&Middle Center", "", r#"table.cellAlign {"value":"center"}"#),
                    item("Middle R&ight", "", r#"table.cellAlign {"value":"centerRight"}"#),
                    item("&Bottom Left", "", r#"table.cellAlign {"value":"bottomLeft"}"#),
                    item("Bottom &Center", "", r#"table.cellAlign {"value":"bottomCenter"}"#),
                    item("Bottom Ri&ght", "", r#"table.cellAlign {"value":"bottomRight"}"#),
                ],
            ),
            item("&Merge Cells", "", "table.merge"),
            item("S&plit Cells...", "", "ui:splitCells"),
            item("Split Ta&ble", "", "table.splitTable"),
            LINE,
            sub(
                "&AutoFit",
                &[
                    item("Fit to &Contents", "", r#"table.autofit {"mode":"contents"}"#),
                    item("Fit to &Window", "", r#"table.autofit {"mode":"window"}"#),
                    item("Fi&xed Width", "", r#"table.autofit {"mode":"fixed"}"#),
                    LINE,
                    item("Even &Rows", "", "table.distributeRows"),
                    item("Even Colu&mns", "", "table.distributeColumns"),
                ],
            ),
            item("&Heading Row Repeats", "", "table.repeatHeader"),
            LINE,
            sub(
                "Con&vert",
                &[
                    item("Te&xt to Table", "", r#"table.fromText {"separator":"tab"}"#),
                    item("Ta&ble to Text", "", r#"table.toText {"separator":"tab"}"#),
                ],
            ),
            sub("&Sort", &[item("&Ascending", "", "table.sort"), item("&Descending", "", r#"table.sort {"descending":true}"#)]),
            item("F&ormula...", "", "ui:formula"),
            LINE,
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
    item("B&ullets and Numbering...", "", "ui:lists"),
];

/// The same inside a table.
pub(super) const TABLE_CONTEXT: &[Item] = &[
    item("Cu&t", "Ctrl+X", "edit.cut"),
    item("&Copy", "Ctrl+C", "edit.copy"),
    item("&Paste", "Ctrl+V", "ui:paste"),
    LINE,
    item("Insert Row &Above", "", "table.insertRowAbove"),
    item("Insert Row &Below", "", "table.insertRowBelow"),
    item("Insert Column to the &Left", "", "table.insertColumnLeft"),
    item("Insert Column to the &Right", "", "table.insertColumnRight"),
    item("&Delete Rows", "", "table.deleteRow"),
    item("Delete Colu&mns", "", "table.deleteColumn"),
    LINE,
    item("M&erge Cells", "", "table.merge"),
    item("Table St&yle...", "", "ui:tableStyle"),
    item("Borders and S&hading...", "", "ui:borders"),
    item("Table Pr&operties...", "", "ui:tableProperties"),
    LINE,
    item("&Font...", "Ctrl+D", "ui:font"),
    item("Pa&ragraph...", "", "ui:paragraph"),
];

/// The same for a picture, shape or text box.
pub(super) const OBJECT_CONTEXT: &[Item] = &[
    item("Cu&t", "Ctrl+X", "edit.cut"),
    item("&Copy", "Ctrl+C", "edit.copy"),
    item("&Paste", "Ctrl+V", "ui:paste"),
    item("Cle&ar", "Del", "text.delete"),
    LINE,
    item("&Rotate", "", "arrange.rotate"),
    item("Cro&p...", "", "ui:crop"),
    item("Bring in &Front of Text", "", "arrange.bringForward"),
    item("Send &Behind Text", "", "arrange.sendBackward"),
    item("&Group", "", "arrange.group"),
    item("&Ungroup", "", "arrange.ungroup"),
    item("Ob&ject...", "", "ui:object"),
];

/// The panes, under the title of the one that shows.
pub(super) const TASK_MENU: &[Item] = &[
    item("&New Document", "", "ui:pane:new"),
    item("&Styles and Formatting", "", "ui:pane:styles"),
    item("&Clipboard", "", "ui:pane:clipboard"),
    item("C&omments", "", "ui:pane:comments"),
    item("Doc&ument Map", "", "ui:pane:map"),
    item("&Mail Merge", "", "ui:pane:merge"),
];

/// The menu of a comment in the task pane.
pub(super) const COMMENT_CONTEXT: &[Item] = &[
    item("&Reply...", "", "ui:pane:reply"),
    item("&Edit...", "", "ui:pane:edit"),
    item("Mark &Done or Reopen", "", "ui:pane:done"),
    LINE,
    item("De&lete", "", "ui:pane:deleteComment"),
];

/// The menu of a style in the task pane.
pub(super) const STYLE_CONTEXT: &[Item] = &[
    item("&Apply", "", "ui:pane:apply"),
    item("Mod&ify...", "", "ui:pane:modifyStyle"),
    item("Update to &Match the Text", "", "ui:pane:match"),
    LINE,
    item("&Delete", "", "ui:pane:deleteStyle"),
];

/// The menu of a copied text there.
pub(super) const CLIP_CONTEXT: &[Item] = &[item("&Paste", "", "ui:pane:apply"), item("&Delete", "", "ui:pane:drop")];

/// The same inside an equation, under what can be done to the structure at the caret.
/// The menu of a tab stop on the ruler.
pub(super) const STOP_CONTEXT: &[Item] = &[
    item("&Left Tab", "", "ui:stop:left"),
    item("&Center Tab", "", "ui:stop:center"),
    item("&Right Tab", "", "ui:stop:right"),
    item("&Decimal Tab", "", "ui:stop:decimal"),
    item("&Bar Tab", "", "ui:stop:bar"),
    LINE,
    sub(
        "L&eader",
        &[
            item("&None", "", "ui:stop:none"),
            item("&1  ..........", "", "ui:stop:dot"),
            item("&2  ----------", "", "ui:stop:hyphen"),
            item("&3  __________", "", "ui:stop:underscore"),
            item("&4  ··········", "", "ui:stop:middleDot"),
        ],
    ),
    LINE,
    item("Re&move Tab Stop", "", "ui:stop:remove"),
    item("&Tabs...", "", "ui:stop:dialog"),
];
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

/// The drawing on the toolbar button that does the same, and whether it is mirrored.
pub(super) fn icon(act: &str) -> Option<(&'static Icon, bool)> {
    match act {
        "ui:count" => return Some((&icons::COUNT, false)),
        "ui:pane:new" => return Some((&icons::NEW, false)),
        _ => {}
    }
    BARS.iter().copied().flatten().find_map(|tool| match tool {
        Tool::Button { icon, mirror, act: a, .. } if *a == act => Some((*icon, *mirror)),
        _ => None,
    })
}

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
    use super::{
        BARS, CLIP_CONTEXT, COMMENT_CONTEXT, CONTEXT, EQUATION_CONTEXT, MENUS, OBJECT_CONTEXT, STOP_CONTEXT, STYLE_CONTEXT, TABLE_CONTEXT, TASK_MENU,
        Tool, access, parse,
    };
    use crate::lang::tests::indonesian;

    /// A menu and the menus under it.
    fn menus(items: &[super::Item]) -> Vec<&[super::Item]> {
        std::iter::once(items).chain(items.iter().flat_map(|i| menus(i.items))).filter(|m| !m.is_empty()).collect()
    }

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
        let labels = |items: &[super::Item]| {
            for items in menus(items) {
                unique(items.iter().filter(|i| !i.label.is_empty()).map(|i| word(i.label)).collect());
            }
        };
        unique(MENUS.iter().map(|m| word(m.title)).collect());
        MENUS.iter().for_each(|m| labels(m.items));
        labels(CONTEXT);
        labels(OBJECT_CONTEXT);
        labels(TABLE_CONTEXT);
        labels(EQUATION_CONTEXT);
        labels(STOP_CONTEXT);
        labels(TASK_MENU);
        labels(STYLE_CONTEXT);
        labels(CLIP_CONTEXT);
        labels(COMMENT_CONTEXT);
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
        for items in MENUS.iter().flat_map(|m| menus(m.items)).chain(menus(STOP_CONTEXT)) {
            for (i, item) in items.iter().enumerate().filter(|(_, i)| !i.label.is_empty()) {
                known(item.act);
                assert_eq!(item.act.is_empty(), !item.items.is_empty(), "{} does nothing", item.label);
                let key = item.label.split_once('&').and_then(|(_, r)| r.chars().next()).unwrap_or_else(|| panic!("no key: {}", item.label));
                assert_eq!(access(items.iter().map(|i| i.label), key), Some(i), "{}", item.label);
            }
        }
        for tool in BARS.iter().copied().flatten() {
            if let Tool::Button { act, .. } = tool {
                known(act);
            }
        }
    }
}
