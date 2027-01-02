//! NC2000 clamshell.
use super::{draw_keys, nc_brand, nc_chassis, nc_glass, nc_speaker, Canvas, Rect};
use wqxemu_core::{KeyDef, MachineModel};
pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef], model: MachineModel) {
    nc_chassis(canvas, model);
    nc_glass(canvas, screen, 0xACBF79, 0xAABD78);
    for i in 0..9 {
        canvas.text_centered_bold(&(i + 1).to_string(), 299 + i * 63, 492, 24, 0x101016);
    }
    canvas.gradient_rounded_rect(Rect::centered(543, 588, 963, 112), 8, 0xE6E5E9, 0xD1D1D4);
    nc_brand(canvas, 314, 604, 52);
    canvas.text_centered("®", 395, 577, 20, 0x202020);
    canvas.text_centered("ON/OFF", 179, 555, 20, 0x1D1D1F);
    nc_speaker(canvas, false);
    canvas.text_centered_bold("文曲星", 658, 854, 48, 0x565457);
    canvas.text_centered_italic("NC2000A", 836, 856, 32, 0x565457);
    for i in 0..25 {
        canvas.circle(563 + i * 18, 892, 2, 0x535353);
    }
    draw_keys(canvas, model, layout);
}
