//! Original 16 x 16 indexed drawings. One row is one u64, leftmost pixel first.
//! Zero is transparent. Merge horizontal runs, without creating separate textures.
use eframe::egui::{self, Color32, Pos2, Rect, pos2, vec2};

const INK: [Color32; 16] = [
    Color32::TRANSPARENT,
    Color32::from_rgb(36, 52, 78),
    Color32::WHITE,
    Color32::from_rgb(60, 108, 181),
    Color32::from_rgb(186, 216, 246),
    Color32::from_rgb(149, 87, 17),
    Color32::from_rgb(255, 201, 68),
    Color32::from_rgb(255, 239, 164),
    Color32::from_rgb(33, 126, 76),
    Color32::from_rgb(189, 53, 42),
    Color32::from_rgb(120, 130, 146),
    Color32::from_rgb(214, 224, 230),
    Color32::from_rgb(109, 72, 145),
    Color32::from_rgb(38, 124, 142),
    Color32::from_rgb(86, 89, 91),
    Color32::BLACK,
];

pub type Icon = [u64; 16];
pub const NEW: Icon = [
    0x0011111111100000,
    0x0012222221410000,
    0x0012222221441000,
    0x0012222221111100,
    0x0012222222222100,
    0x0012333333222100,
    0x0012222222222100,
    0x0012333333322100,
    0x0012222222222100,
    0x0012333333222100,
    0x0012222222222100,
    0x0012333322222100,
    0x0012222222222100,
    0x0012222222222100,
    0x0011111111111100,
    0,
];
pub const OPEN: Icon = [
    0,
    0,
    0x0555555000000000,
    0x0577775555555500,
    0x0576666666666500,
    0x0572222222222500,
    0x0572444444442500,
    0x0572555555555555,
    0x0572577777777775,
    0x0575766666666650,
    0x0575766666666650,
    0x0557666666666500,
    0x0557666666666500,
    0x0555555555555000,
    0,
    0,
];
pub const SAVE: Icon = [
    0,
    0x0111111111111100,
    0x0131bbbb1b133310,
    0x0131bbbb1b133310,
    0x0131bbbbbb133310,
    0x0131111111133310,
    0x0133333333333310,
    0x0131111111111310,
    0x0131222222221310,
    0x01312aaaaaa21310,
    0x0131222222221310,
    0x01312aaaaaa21310,
    0x0131222222221310,
    0x0131222222221310,
    0x0111111111111110,
    0,
];
pub const CUT: Icon = [
    0x0010000000000100,
    0x001a00000000a100,
    0x0001a000000a1000,
    0x00001a0000a10000,
    0x000001a00a100000,
    0x0000001aa1000000,
    0x0000000110000000,
    0x0000001aa1000000,
    0x0000033003300000,
    0x0033330000333300,
    0x0330033003300330,
    0x0330033003300330,
    0x0330033003300330,
    0x0033330000333300,
    0,
    0,
];
pub const COPY: Icon = [
    0,
    0x0111111100000000,
    0x0122222110000000,
    0x0123332210000000,
    0x0122222210000000,
    0x0123311111111000,
    0x0122212222221100,
    0x0123312222221110,
    0x0122212333332210,
    0x0111112222222210,
    0x0000012333333210,
    0x0000012222222210,
    0x0000012333322210,
    0x0000012222222210,
    0x0000011111111110,
    0,
];
pub const PASTE: Icon = [
    0x0000011110000000,
    0x055511bb11555000,
    0x0561bbbbbb165000,
    0x0561111111165000,
    0x0566666666665000,
    0x0566611111111100,
    0x0566612222222110,
    0x0566612333332210,
    0x0566612222222210,
    0x0566612333333210,
    0x0566612222222210,
    0x0566612333322210,
    0x0555512222222210,
    0x0000012222222210,
    0x0000011111111110,
    0,
];
pub const UNDO: Icon = [
    0,
    0,
    0x0000030000000000,
    0x0000330000000000,
    0x0003330333330000,
    0x0033333333333300,
    0x0333333330033300,
    0x0033330000003300,
    0x0003330000003300,
    0x0000330000003300,
    0x0000030000033000,
    0x0000000000330000,
    0x0000000003300000,
    0,
    0,
    0,
];
pub const TABLE: Icon = [
    0,
    0,
    0x0111111111111110,
    0x0133333333333310,
    0x0144444444444410,
    0x0111111111111110,
    0x0122212222122210,
    0x0122212222122210,
    0x0111111111111110,
    0x0122212222122210,
    0x0122212222122210,
    0x0111111111111110,
    0x0122212222122210,
    0x0122212222122210,
    0x0111111111111110,
    0,
];
pub const COUNT: Icon = [
    0,
    0x0000110000000000,
    0x0001111000000000,
    0x0011001100000000,
    0x0011001100000000,
    0x0111111110000000,
    0x0110000110000000,
    0x0110000110000088,
    0x0000000000000880,
    0x0000000000008800,
    0x0000008800088000,
    0x0000000880880000,
    0x0000000088800000,
    0x0000000008000000,
    0,
    0,
];

pub fn tool(ui: &mut egui::Ui, pixels: &Icon, name: &str, mirror: bool) -> bool {
    let response = ui.add(egui::Button::new("").min_size(vec2(24.0, 22.0)).frame_when_inactive(false));

    draw(ui, pixels, response.rect, mirror);
    response.accessible_name(name).on_hover_text(name).clicked()
}

pub fn draw(ui: &egui::Ui, pixels: &Icon, rect: Rect, mirror: bool) {
    let Pos2 { x, y } = rect.center();
    let origin = pos2(x.round() - 8.0, y.round() - 8.0);
    runs(pixels, mirror, |color, left, row, width| {
        let rect = Rect::from_min_size(origin + vec2(left as f32, row as f32), vec2(width as f32, 1.0));
        ui.painter().rect_filled(rect, 0, INK[color]);
    });
}

// Chunky slab serif B and underlined U for the direct formatting tools.
pub const BOLD: Icon = [
    0,
    0,
    0x00fffffffff00000,
    0x00ffffffffff0000,
    0x0000fff000fff000,
    0x0000fff000fff000,
    0x0000ffffffff0000,
    0x0000fffffff00000,
    0x0000fff000fff000,
    0x0000fff0000fff00,
    0x0000fff0000fff00,
    0x0000fff000fff000,
    0x00ffffffffff0000,
    0x00fffffffff00000,
    0,
    0,
];
pub const UNDERLINE: Icon = [
    0,
    0x00fffff00fffff00,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000ff0000ff0000,
    0x0000fff00fff0000,
    0x00000ffffff00000,
    0x000000ffff000000,
    0,
    0x00ffffffffffff00,
    0,
    0,
];

// Original magnifying glass for Find, packed in the same four-bit palette.
pub const FIND: Icon = [
    0,
    0x0000111110000000,
    0x0001444441000000,
    0x0014224444100000,
    0x0014244444100000,
    0x0014444444100000,
    0x0014444444100000,
    0x0001444441100000,
    0x0000111111510000,
    0x0000000001561000,
    0x0000000000156100,
    0x0000000000015610,
    0x0000000000001510,
    0x0000000000000100,
    0,
    0,
];

pub fn rgb(index: usize) -> u32 {
    let [r, g, b, _] = INK[index].to_array();
    u32::from_be_bytes([0, r, g, b])
}

pub fn runs(pixels: &Icon, mirror: bool, mut visit: impl FnMut(usize, usize, usize, usize)) {
    for (row, bits) in pixels.iter().enumerate() {
        let index = |col: usize| ((bits >> (4 * if mirror { col } else { 15 - col })) & 15) as usize;
        let mut left = 0;
        while left < 16 {
            let color = index(left);
            let mut right = left + 1;
            while right < 16 && index(right) == color {
                right += 1;
            }
            if color != 0 {
                visit(color, left, row, right - left);
            }
            left = right;
        }
    }
}
