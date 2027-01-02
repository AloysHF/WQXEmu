//! NC1020 clamshell.
use super::{draw_keys, nc_brand, nc_chassis, nc_glass, nc_speaker, Canvas, Rect};
use wqxemu_core::{KeyDef, MachineModel};
pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    nc_chassis(canvas, MachineModel::Nc1020);
    canvas.gradient_rounded_rect(Rect::centered(543, 294, 932, 408), 14, 0xB5B4B3, 0xA7A6A6);
    for x in 79usize..1007 {
        let curve = 24 - x.abs_diff(543).pow(2) / 9200;
        for y in 490..490 + curve {
            canvas.set_pixel(x, y, 0xA7A6A6);
        }
    }
    nc_glass(
        canvas,
        Rect {
            width: 790,
            ..screen
        },
        0x96AE78,
        0x91A875,
    );
    for i in 0..9 {
        canvas.text_centered_bold(&(i + 1).to_string(), 285 + i * 58, 476, 24, 0x191919);
    }
    canvas.text_centered_italic("NC1020", 181, 81, 32, 0x151518);
    nc_brand(canvas, 197, 601, 68);
    canvas.text_centered("®", 300, 579, 20, 0x202020);
    canvas.circle(967, 559, 46, 0xAAAAAA);
    canvas.text_arc("ON/OFF", 967, 559, 46.0, 16, 0x151515, false);
    nc_speaker(canvas, true);
    draw_keys(canvas, MachineModel::Nc1020, layout);
}
