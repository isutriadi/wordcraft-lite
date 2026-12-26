//! What a key types under the active X keyboard layout.

use x11rb::protocol::xproto::{GetKeyboardMappingReply, KeyButMask};

/// The Greek capitals and small letters from keysym 0x07c1 and 0x07e1.
const GREEK: &str = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣ\0ΤΥΦΧΨΩ";
/// Cyrillic small letters from keysym 0x06c0, in the keysyms' (KOI8) order.
const CYRILLIC: &str = "юабцдефгхийклмнопярстужвьызшэщчъ";

/// The character a keysym stands for.
pub fn character(sym: u32) -> Option<char> {
    let at = |base: u32| char::from_u32(base);
    match sym {
        0x20..=0x7e | 0xa0..=0xff => at(sym),
        0x0100_0100..=0x0110_ffff => at(sym & 0xff_ffff),
        0x20ac => Some('€'),
        0xffb0..=0xffb9 => at(sym - 0xffb0 + 48),
        0xffaa..=0xffaf => at(sym - 0xff80),
        // Arabic punctuation and letters.
        0x05ac => Some('،'),
        0x05bb => Some('؛'),
        0x05bf => Some('؟'),
        0x05c1..=0x05da | 0x05e0..=0x05f2 => at(sym + 0x60),
        // Hebrew.
        0x0ce0..=0x0cfa => at(sym - 0x0ce0 + 0x05d0),
        // Cyrillic.
        0x06a3 => Some('ё'),
        0x06b3 => Some('Ё'),
        0x06c0..=0x06df => CYRILLIC.chars().nth((sym - 0x06c0) as usize),
        0x06e0..=0x06ff => CYRILLIC.chars().nth((sym - 0x06e0) as usize).and_then(|c| c.to_uppercase().next()),
        // Greek; the final sigma has a keysym of its own.
        0x07f3 => Some('ς'),
        0x07c1..=0x07d9 => GREEK.chars().nth((sym - 0x07c1) as usize).filter(|c| *c != '\0'),
        0x07e1..=0x07f9 => GREEK.chars().nth((sym - 0x07e1) as usize).filter(|c| *c != '\0').and_then(|c| c.to_lowercase().next()),
        _ => None,
    }
}

/// What a keysym types. The Arabic layout's lam-alef keys send one joined shape for two letters.
pub fn text(sym: u32) -> Option<String> {
    let c = character(sym)?;
    let alef = match c {
        '\u{fef5}' | '\u{fef6}' => 'آ',
        '\u{fef7}' | '\u{fef8}' => 'أ',
        '\u{fef9}' | '\u{fefa}' => 'إ',
        '\u{fefb}' | '\u{fefc}' => 'ا',
        _ => return Some(c.to_string()),
    };
    Some(['ل', alef].iter().collect())
}

/// The layout in use, counted from 0.
pub fn group(state: KeyButMask) -> u8 {
    ((u16::from(state) >> 13) & 3) as u8
}

/// Where a layout's two symbols start in one key's list.
fn column(group: u8) -> usize {
    // The first two layouts sit side by side; later ones follow them.
    match group {
        0 => 0,
        g => usize::from(g) * 2,
    }
}

/// The key's symbol, with Shift, Caps Lock and Num Lock applied, and its symbol unshifted
/// in the first layout, which shortcuts and menus go by.
pub fn lookup(map: &GetKeyboardMappingReply, first: u8, detail: u8, state: KeyButMask) -> (u32, u32) {
    let stride = usize::from(map.keysyms_per_keycode);
    let i = usize::from(detail.saturating_sub(first)) * stride;
    let at = |n: usize| map.keysyms.get(i + n).copied().filter(|k| n < stride && *k != 0);
    let start = Some(column(group(state))).filter(|c| at(*c).is_some()).unwrap_or(0);
    let plain = at(start).unwrap_or(0);
    let upper = at(start + 1);
    let shift = state.contains(KeyButMask::SHIFT);
    let keypad = upper.is_some_and(|k| (0xffaa..=0xffb9).contains(&k));
    let shifted = if keypad {
        shift != state.contains(KeyButMask::MOD2)
    } else {
        shift != (state.contains(KeyButMask::LOCK) && character(plain).is_some_and(char::is_alphabetic))
    };
    let folded = upper.unwrap_or_else(|| character(plain).map_or(plain, |c| u32::from(c.to_ascii_uppercase())));
    (if shifted { folded } else { plain }, at(0).unwrap_or(0))
}

/// Whether a layout writes from right to left.
pub fn right_to_left(map: &GetKeyboardMappingReply, group: u8) -> bool {
    let stride = usize::from(map.keysyms_per_keycode).max(1);
    let letters = map
        .keysyms
        .chunks(stride)
        .filter_map(|key| key.get(column(group)))
        .filter_map(|&sym| character(sym))
        .filter(|c| matches!(u32::from(*c), 0x0590..=0x08ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff))
        .count();
    letters > 10
}

#[cfg(test)]
mod tests {
    use super::{GetKeyboardMappingReply, KeyButMask, character, lookup, right_to_left, text};

    /// Keys with `q` in the first layout and an Arabic letter in the second.
    fn map() -> GetKeyboardMappingReply {
        let mut keysyms = Vec::new();
        for i in 0..12 {
            keysyms.extend([u32::from('q'), u32::from('Q'), 0x05c7 + i, 0x05c7 + i]);
        }
        GetKeyboardMappingReply { keysyms_per_keycode: 4, sequence: 0, keysyms }
    }

    #[test]
    fn the_second_layout_types_its_own_letters_and_shortcuts_keep_the_first() {
        let second = KeyButMask::from(1u16 << 13);
        assert_eq!(lookup(&map(), 8, 8, second), (0x05c7, u32::from('q')));
        assert_eq!(lookup(&map(), 8, 8, KeyButMask::SHIFT).0, u32::from('Q'));
        assert!(right_to_left(&map(), 1));
        assert!(!right_to_left(&map(), 0));
    }

    #[test]
    fn older_keysyms_become_their_characters() {
        assert_eq!(character(0x05c7), Some('ا'));
        assert_eq!(character(0x05ea), Some('\u{064a}'));
        assert_eq!(character(0x06c1), Some('а'));
        assert_eq!(character(0x06e1), Some('А'));
        assert_eq!(character(0x07e1), Some('α'));
        assert_eq!(character(0x0ce0), Some('א'));
        assert_eq!(text(0x0100_fefb).as_deref(), Some("لا"));
    }
}
