//! The program's icon, which taskbars read from the window itself.
use eframe::egui::IconData;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode};
use x11rb::wrapper::ConnectionExt as _;

use super::Result;

// Little-endian ARGB, the format the Ruztpi desktop ships for its own icons.
const SMALL: &[u8; 16 * 16 * 4] = include_bytes!("../assets/ruztpi-wordcraft-16.argb");
const LARGE: &[u8; 32 * 32 * 4] = include_bytes!("../assets/ruztpi-wordcraft-32.argb");

pub fn set(conn: &impl Connection, win: u32) -> Result<()> {
    let mut data = Vec::new();
    for (side, image) in [(16, &SMALL[..]), (32, &LARGE[..])] {
        data.extend([side, side]);
        data.extend(image.as_chunks().0.iter().map(|p| u32::from_le_bytes(*p)));
    }
    let atom = conn.intern_atom(false, b"_NET_WM_ICON")?.reply()?.atom;
    conn.change_property32(PropMode::REPLACE, win, atom, AtomEnum::CARDINAL, &data)?;
    Ok(())
}

/// The same icon for the classic mode's window.
pub fn classic() -> IconData {
    let rgba = LARGE.as_chunks().0.iter().flat_map(|[b, g, r, a]| [*r, *g, *b, *a]).collect();
    IconData { rgba, width: 32, height: 32 }
}
