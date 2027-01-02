//! Code-drawn device skins for all supported models.
//!
//! Each model's shell drawing lives in its own module so changes to one
//! device skin cannot affect another. Shared rendering infrastructure
//! (Canvas, key drawing, text) stays here.

use image::{imageops::FilterType, ImageBuffer, Rgb};
use wqxemu_core::{KeyDef, MachineModel};

use super::{key_region, Rect, SOURCE_HEIGHT, SOURCE_WIDTH};

mod font;

mod cc100;
mod cc180;

/// A hinge cylinder with a reflected band and a dark joint.
fn barrel(canvas: &mut Canvas, rect: Rect, radius: usize, edge: u32, light: u32) {
    canvas.rounded_rect(rect, radius, mix(edge, 0, 1, 2));
    for row in 2..rect.height - 2 {
        let dy = radius.saturating_sub(row.min(rect.height - 1 - row));
        let dx = radius - (radius * radius - dy * dy).isqrt();
        let t = row as f32 / rect.height as f32;
        let highlight = ((1.0 - (t - 0.32).abs() * 2.0).max(0.0).powf(1.45) + 0.11).min(1.0);
        let weight = (highlight * 255.0) as u32;
        let color = mix(light, edge, weight, 255 - weight);
        for col in dx + 2..rect.width - dx - 2 {
            let side = (col.min(rect.width - 1 - col) - dx).min(9) as u32;
            canvas.set_pixel(
                rect.x + col,
                rect.y + row,
                mix(color, edge, side + 4, 9 - side),
            );
        }
    }
}

mod cc300;
mod cc360;
mod cc800;
mod cc880;
mod gp;
mod gp150;
mod gp160;
mod nc1020;
mod nc2000;
mod nc2600c;
mod nc3000;
mod nc360;
mod pc1000;
mod pc1000a;
mod pc1010;
mod pc110;
mod pc120;
mod pc1300;
mod pc200;
mod pc220;
mod pc2300;
mod pc260;
mod pc270;
mod pc500;
mod pc505;
mod pc506;
mod pc530;
mod pc560;
mod pc700;
mod pc_keypad;
mod tc1000;
mod tc800;
mod tc806;
mod tc808;

pub(super) const WINDOW_BACKGROUND: u32 = 0xF0F0F0;
pub(super) const WHITE: u32 = 0xFFFFFF;
pub(super) const BLACK: u32 = 0x000000;

pub(super) const SZ_SMALL: u8 = 10;
pub(super) const SZ_TAG: u8 = 12;
pub(super) const SZ_TEXT: u8 = 14;
pub(super) const SZ_KEY: u8 = 16;
pub(super) const SZ_INFO: u8 = 20;
pub(super) const SZ_NUM: u8 = 24;
pub(super) const SZ_LOGO: u8 = 28;

#[derive(Clone, Copy)]
pub(super) enum ButtonShape {
    Rect(usize),
    Capsule,
    Circle,
}

#[derive(Clone, Copy)]
pub(super) struct ButtonStyle {
    pub(super) face: u32,
    pub(super) border: u32,
    pub(super) text: u32,
    pub(super) shape: ButtonShape,
}

pub(super) fn render(
    model: MachineModel,
    width: usize,
    height: usize,
    screen: Rect,
    layout: &[KeyDef],
) -> Vec<u32> {
    let mut canvas = Canvas::new();
    draw_device(&mut canvas, model, screen, layout);
    canvas.resize(width, height)
}

pub(super) fn cc880_key_region(def: &KeyDef) -> Option<Rect> {
    cc880::key_region(def)
}

pub(super) fn nc2600c_key_region(def: &KeyDef) -> Option<Rect> {
    nc2600c::key_region(def)
}

pub(super) fn tc1000_key_region(model: MachineModel, def: &KeyDef) -> Option<Rect> {
    tc1000::key_region(model, def)
}

pub(super) fn tc808_key_region(def: &KeyDef) -> Option<Rect> {
    tc808::key_region(def)
}

pub(super) fn tc800_key_region(def: &KeyDef) -> Option<Rect> {
    tc800::key_region(def)
}

pub(super) fn tc806_key_region(def: &KeyDef) -> Option<Rect> {
    tc806::key_region(def)
}

pub(super) fn cc100_key_region(def: &KeyDef) -> Option<Rect> {
    cc100::key_region(def)
}

pub(super) fn cc180_key_region(def: &KeyDef) -> Option<Rect> {
    cc180::key_region(def)
}

pub(super) fn cc300_key_region(def: &KeyDef) -> Option<Rect> {
    cc300::key_region(def)
}

pub(super) fn cc360_key_region(def: &KeyDef) -> Option<Rect> {
    cc360::key_region(def)
}

pub(super) fn nc360_key_region(def: &KeyDef) -> Option<Rect> {
    nc360::key_region(def)
}

pub(super) fn pc1000a_key_region(def: &KeyDef) -> Option<Rect> {
    pc1000a::key_region(def)
}

pub(super) fn pc110_key_region(def: &KeyDef) -> Option<Rect> {
    pc110::key_region(def)
}

pub(super) fn pc120_key_region(def: &KeyDef) -> Option<Rect> {
    pc120::key_region(def)
}

pub(super) fn pc200_key_region(def: &KeyDef) -> Option<Rect> {
    pc200::key_region(def)
}

pub(super) fn pc220_key_region(def: &KeyDef) -> Option<Rect> {
    pc220::key_region(def)
}

pub(super) fn pc260_key_region(def: &KeyDef) -> Option<Rect> {
    pc260::key_region(def)
}

pub(super) fn pc270_key_region(def: &KeyDef) -> Option<Rect> {
    pc270::key_region(def)
}

pub(super) fn pc500_key_region(def: &KeyDef) -> Option<Rect> {
    pc500::key_region(def)
}

pub(super) fn pc530_key_region(def: &KeyDef) -> Option<Rect> {
    pc530::key_region(def)
}

pub(super) fn pc560_key_region(def: &KeyDef) -> Option<Rect> {
    pc560::key_region(def)
}

pub(super) fn pc700_key_region(def: &KeyDef) -> Option<Rect> {
    pc700::key_region(def)
}

pub(super) fn gp150_key_region(def: &KeyDef) -> Option<Rect> {
    gp150::key_region(def)
}

pub(super) fn gp160_key_region(def: &KeyDef) -> Option<Rect> {
    gp160::key_region(def)
}

pub(super) fn pc505_key_region(def: &KeyDef) -> Option<Rect> {
    pc505::key_region(def)
}

pub(super) fn pc506_key_region(def: &KeyDef) -> Option<Rect> {
    pc506::key_region(def)
}

pub(super) fn pc1010_key_region(def: &KeyDef) -> Option<Rect> {
    pc1010::key_region(def)
}

pub(super) fn pc1300_key_region(def: &KeyDef) -> Option<Rect> {
    pc1300::key_region(def)
}

pub(super) fn pc2300_key_region(def: &KeyDef) -> Option<Rect> {
    pc2300::key_region(def)
}

/// Device bounding box in the 1086x1448 source coordinate space.
///
/// This is the drawn outer shell measured from the code skin. It is the crop
/// used for the shell comparison canvas; its aspect ratio must stay close to
/// the normalised reference photo's box (enforced by a test in `lib.rs`) so a
/// comparison maps device to device without stretching.
pub(super) fn device_rect(model: MachineModel) -> Rect {
    match model {
        MachineModel::Cc100 => Rect {
            x: 0,
            y: 383,
            width: 1086,
            height: 682,
        },
        MachineModel::Cc180 => Rect {
            x: 29,
            y: 5,
            width: 1025,
            height: 1429,
        },
        MachineModel::Cc300 => Rect {
            x: 3,
            y: 35,
            width: 1080,
            height: 1374,
        },
        MachineModel::Cc360 => Rect {
            x: 8,
            y: 9,
            width: 1074,
            height: 1434,
        },
        MachineModel::Cc800 => Rect {
            x: 21,
            y: 30,
            width: 1044,
            height: 1353,
        },
        MachineModel::Cc880 => Rect {
            x: 0,
            y: 40,
            width: 1086,
            height: 1367,
        },
        MachineModel::Gp150 => Rect {
            x: 62,
            y: 3,
            width: 961,
            height: 1443,
        },
        MachineModel::Gp160 => Rect {
            x: 63,
            y: 3,
            width: 959,
            height: 1443,
        },
        MachineModel::Nc1020 => Rect {
            x: 14,
            y: 21,
            width: 1058,
            height: 1369,
        },
        MachineModel::Nc2000 => Rect {
            x: 41,
            y: 16,
            width: 1004,
            height: 1349,
        },
        MachineModel::Nc2600c => Rect {
            x: 3,
            y: 6,
            width: 1080,
            height: 1440,
        },
        MachineModel::Nc3000 => Rect {
            x: 35,
            y: 16,
            width: 1016,
            height: 1365,
        },
        MachineModel::Nc360 => Rect {
            x: 2,
            y: 45,
            width: 1083,
            height: 1350,
        },
        MachineModel::Pc1000 => Rect {
            x: 24,
            y: 10,
            width: 1039,
            height: 1387,
        },
        MachineModel::Pc1000a => Rect {
            x: 3,
            y: 25,
            width: 1078,
            height: 1391,
        },
        MachineModel::Pc1010 => Rect {
            x: 3,
            y: 20,
            width: 1080,
            height: 1406,
        },
        MachineModel::Pc110 => Rect {
            x: 4,
            y: 376,
            width: 1078,
            height: 699,
        },
        MachineModel::Pc120 => Rect {
            x: 4,
            y: 22,
            width: 1080,
            height: 1407,
        },
        MachineModel::Pc1300 => Rect {
            x: 1,
            y: 18,
            width: 1084,
            height: 1411,
        },
        MachineModel::Pc200 => Rect {
            x: 3,
            y: 23,
            width: 1081,
            height: 1405,
        },
        MachineModel::Pc220 => Rect {
            x: 3,
            y: 23,
            width: 1081,
            height: 1397,
        },
        MachineModel::Pc2300 => Rect {
            x: 3,
            y: 21,
            width: 1079,
            height: 1406,
        },
        MachineModel::Pc260 => Rect {
            x: 4,
            y: 24,
            width: 1079,
            height: 1396,
        },
        MachineModel::Pc270 => Rect {
            x: 4,
            y: 24,
            width: 1080,
            height: 1405,
        },
        MachineModel::Pc500 => Rect {
            x: 2,
            y: 24,
            width: 1083,
            height: 1405,
        },
        MachineModel::Pc505 => Rect {
            x: 2,
            y: 22,
            width: 1082,
            height: 1405,
        },
        MachineModel::Pc506 => Rect {
            x: 2,
            y: 21,
            width: 1082,
            height: 1406,
        },
        MachineModel::Pc530 => Rect {
            x: 4,
            y: 34,
            width: 1075,
            height: 1380,
        },
        MachineModel::Pc560 => Rect {
            x: 7,
            y: 23,
            width: 1059,
            height: 1385,
        },
        MachineModel::Pc700 => Rect {
            x: 4,
            y: 26,
            width: 1076,
            height: 1390,
        },
        MachineModel::Tc1000 => Rect {
            x: 40,
            y: 0,
            width: 1006,
            height: 1447,
        },
        MachineModel::Tc1000s => Rect {
            x: 39,
            y: 0,
            width: 1008,
            height: 1447,
        },
        MachineModel::Tc800 => Rect {
            x: 19,
            y: 0,
            width: 1050,
            height: 1447,
        },
        MachineModel::Tc806 => Rect {
            x: 39,
            y: 1,
            width: 1007,
            height: 1446,
        },
        MachineModel::Tc808 => Rect {
            x: 47,
            y: 0,
            width: 992,
            height: 1433,
        },
    }
}

fn draw_device(canvas: &mut Canvas, model: MachineModel, screen: Rect, layout: &[KeyDef]) {
    match model {
        MachineModel::Nc1020 => nc1020::draw(canvas, screen, layout),
        MachineModel::Nc2000 => nc2000::draw(canvas, screen, layout, MachineModel::Nc2000),
        MachineModel::Nc2600c => nc2600c::draw(canvas, screen, layout),
        MachineModel::Nc3000 => nc3000::draw(canvas, screen, layout, "NC3000"),
        MachineModel::Tc1000 => tc1000::draw(canvas, screen, layout, tc1000::Variant::Tc1000),
        MachineModel::Tc1000s => tc1000::draw(canvas, screen, layout, tc1000::Variant::Tc1000s),
        MachineModel::Tc808 => tc808::draw(canvas, screen, layout),
        MachineModel::Tc800 => tc800::draw(canvas, screen, layout),
        MachineModel::Tc806 => tc806::draw(canvas, screen, layout),
        MachineModel::Pc1000 => pc1000::draw(canvas, screen, layout),
        MachineModel::Cc800 => cc800::draw(canvas, screen, layout),
        MachineModel::Cc880 => cc880::draw(canvas, screen, layout),
        MachineModel::Cc100 => cc100::draw(canvas, screen, layout),
        MachineModel::Cc180 => cc180::draw(canvas, screen, layout),
        MachineModel::Cc300 => cc300::draw(canvas, screen, layout),
        MachineModel::Cc360 => cc360::draw(canvas, screen, layout),
        MachineModel::Nc360 => nc360::draw(canvas, screen, layout),
        MachineModel::Pc1000a => pc1000a::draw(canvas, screen, layout),
        MachineModel::Pc110 => pc110::draw(canvas, screen, layout),
        MachineModel::Pc120 => pc120::draw(canvas, screen, layout),
        MachineModel::Pc200 => pc200::draw(canvas, screen, layout),
        MachineModel::Pc220 => pc220::draw(canvas, screen, layout),
        MachineModel::Pc260 => pc260::draw(canvas, screen, layout),
        MachineModel::Pc270 => pc270::draw(canvas, screen, layout),
        MachineModel::Pc500 => pc500::draw(canvas, screen, layout),
        MachineModel::Pc530 => pc530::draw(canvas, screen, layout),
        MachineModel::Pc560 => pc560::draw(canvas, screen, layout),
        MachineModel::Pc700 => pc700::draw(canvas, screen, layout),
        MachineModel::Gp150 => gp150::draw(canvas, screen, layout),
        MachineModel::Gp160 => gp160::draw(canvas, screen, layout),
        MachineModel::Pc505 => pc505::draw(canvas, screen, layout),
        MachineModel::Pc506 => pc506::draw(canvas, screen, layout),
        MachineModel::Pc1010 => pc1010::draw(canvas, screen, layout),
        MachineModel::Pc1300 => pc1300::draw(canvas, screen, layout),
        MachineModel::Pc2300 => pc2300::draw(canvas, screen, layout),
    }
}

fn draw_keys(canvas: &mut Canvas, model: MachineModel, layout: &[KeyDef]) {
    for def in layout {
        if model == MachineModel::Nc3000 && def.label == "NET" {
            continue;
        }
        // PC1000 draws the oval power button directly in its skin module.
        if model == MachineModel::Pc1000 && (def.drow, def.dcol) == (1, 8) {
            continue;
        }
        if let Some(region) = key_region(model, def) {
            draw_key(canvas, model, region, def);
        }
    }
}

fn draw_key(canvas: &mut Canvas, model: MachineModel, region: Rect, def: &KeyDef) {
    if model == MachineModel::Cc800 {
        // CC800 draws its keyboard (keycaps, legends and captions) in its own
        // module from measured geometry.
        cc800::draw_key(canvas, region, def);
        return;
    }
    if model == MachineModel::Cc880 {
        // CC880 draws its keyboard (keycaps, legends and captions) in its own
        // module from measured geometry.
        cc880::draw_key(canvas, region, def);
        return;
    }
    if matches!(
        model,
        MachineModel::Nc1020 | MachineModel::Nc2000 | MachineModel::Nc3000
    ) && def.drow >= 2
    {
        nc_key(canvas, region, model, def);
        return;
    }
    let style = key_style(model, def);
    let (inset, radius) = if model == MachineModel::Pc1000 {
        draw_pc1000_button(canvas, region, style)
    } else {
        draw_styled_button(canvas, region, style)
    };

    if let Some(number) = numeric_legend(def) {
        draw_numeric_key(canvas, model, region, (inset, radius), def, number, style);
    } else if let Some(direction) = arrow_direction(def.label) {
        draw_arrow_key(canvas, model, region, def, direction);
    } else {
        draw_labeled_key(canvas, model, region, def, style);
    }

    draw_key_captions(canvas, model, region, def);
}

/// Draw a split-color numeric key: the legend letter on the dark left
/// half and the digit on a colored segment covering the right ~40% of
/// the face. The segment's left edge is flat so the split stays vertical
/// and its right edge follows the key's rounded corner.
fn draw_key_text(
    canvas: &mut Canvas,
    model: MachineModel,
    text: &str,
    center_x: usize,
    center_y: usize,
    size: u8,
    color: u32,
) {
    if model == MachineModel::Pc1000 {
        canvas.text_centered_bold(text, center_x, center_y, size, color);
    } else {
        canvas.text_centered(text, center_x, center_y, size, color);
    }
}

fn draw_numeric_key(
    canvas: &mut Canvas,
    model: MachineModel,
    region: Rect,
    (inset, radius): (Rect, usize),
    def: &KeyDef,
    number: &str,
    style: ButtonStyle,
) {
    let seg_color = segment_color(model);
    // PC1000's cyan number tabs are narrower and sit ~8px inside the right
    // edge of the keycap, matching the reference photo.
    let (seg_width, right_margin) = if model == MachineModel::Pc1000 {
        (inset.width * 40 / 100, 6)
    } else {
        (inset.width * 40 / 100, 0)
    };
    let segment = Rect {
        x: inset.x + inset.width - seg_width - right_margin,
        y: inset.y + 1,
        width: seg_width - if right_margin == 0 { 1 } else { 0 },
        height: inset.height - 2,
    };
    let top = mix(seg_color, WHITE, 5, 1);
    let bottom = mix(seg_color, BLACK, 8, 1);
    canvas.gradient_rounded_rect(segment, radius.saturating_sub(2).max(2), top, bottom);
    canvas.gradient_rounded_rect(
        Rect {
            x: segment.x,
            y: segment.y,
            width: 3,
            height: segment.height,
        },
        0,
        top,
        bottom,
    );
    if def.drow != 5 {
        let letter = def.label.split('/').next().unwrap_or(def.label);
        draw_key_text(
            canvas,
            model,
            letter,
            region.x + region.width * 25 / 100,
            region.y + region.height / 2,
            SZ_LOGO,
            style.text,
        );
    }
    if def.drow == 5 && def.dcol == 4 {
        let symbol = if model == MachineModel::Nc3000 {
            "零点"
        } else {
            "符号"
        };
        draw_key_text(
            canvas,
            model,
            symbol,
            region.x + 24,
            region.y + region.height / 2,
            SZ_TAG,
            style.text,
        );
    }
    if def.drow == 5 && def.dcol == 5 {
        // Dot key shows "·" on the left and "•" on the segment.
        draw_key_text(
            canvas,
            model,
            "·",
            region.x + region.width * 25 / 100,
            region.y + region.height / 2,
            SZ_NUM,
            style.text,
        );
    }
    draw_key_text(
        canvas,
        model,
        number,
        segment.x + segment.width / 2 + 1,
        region.y + region.height / 2,
        SZ_LOGO,
        segment_text_color(model),
    );
}

/// Draw a cursor or page arrow key together with the small function mark
/// printed beside the arrowhead on the device silk-screen.
fn draw_arrow_key(
    canvas: &mut Canvas,
    model: MachineModel,
    region: Rect,
    def: &KeyDef,
    direction: (isize, isize),
) {
    let color = arrow_color(model, def.label);
    let mark = match def.label {
        "PGUP" => "税",
        "UP" => "-",
        "PGDN" => "M-",
        "RT" => "M+",
        "DN" if model != MachineModel::Nc1020 => "+",
        _ => "",
    };
    // Mark text uses a separate color: dark on light bodies, light on dark keys.
    let mark_color = match (def.label, model) {
        ("PGUP", MachineModel::Pc1000 | MachineModel::Nc3000) => 0xF0F0F0,
        ("PGUP", _) => 0x2A2E32,
        _ => sublabel_color(model),
    };
    // PGUP/PGDN are page-style keys and use double arrowheads;
    // the cursor keys (UP/DN/LT/RT) use a single arrowhead.
    let double = matches!(def.label, "PGUP" | "PGDN");
    let center_x = region.x + region.width / 2 - if mark.is_empty() { 0 } else { 6 };
    let center_y = region.y + region.height / 2;
    let tri_size = if model == MachineModel::Pc1000 {
        if double {
            6
        } else {
            8
        }
    } else if double {
        10
    } else {
        12
    };
    let sep = if model == MachineModel::Pc1000 {
        tri_size + 1
    } else {
        10
    };
    if double {
        let (dx, dy) = direction;
        canvas.triangle(
            (center_x as i32 - dx as i32 * sep as i32).max(0) as usize,
            (center_y as i32 - dy as i32 * sep as i32).max(0) as usize,
            tri_size,
            direction,
            color,
        );
        canvas.triangle(
            (center_x as i32 + dx as i32 * sep as i32).max(0) as usize,
            (center_y as i32 + dy as i32 * sep as i32).max(0) as usize,
            tri_size,
            direction,
            color,
        );
    } else {
        canvas.triangle(center_x, center_y, tri_size, direction, color);
    }
    if !mark.is_empty() {
        let size = if mark == "税" { SZ_TAG } else { SZ_SMALL };
        draw_key_text(
            canvas,
            model,
            mark,
            region.x + region.width / 2 + 16,
            region.y + region.height / 2 + 8,
            size,
            mark_color,
        );
    }
}

/// Draw the face label of a standard key. Two-function keys also get a
/// secondary sublabel at the lower-right, laid out differently for Latin
/// and CJK legends to match the device silk-screen.
fn draw_labeled_key(
    canvas: &mut Canvas,
    model: MachineModel,
    region: Rect,
    def: &KeyDef,
    style: ButtonStyle,
) {
    let label = display_label(model, def);
    let sublabel = key_sublabel(model, def);
    let has_sub = sublabel.is_some();
    let is_cjk = label.chars().any(|ch| ch as u32 > 0x7F);
    let size = if matches!(def.label, "ON" | "PWR") {
        SZ_TEXT
    } else if has_sub && !is_cjk {
        SZ_LOGO
    } else if def.drow == 0 {
        // Hotkey row (英汉/名片/...): larger face text to match the reference.
        SZ_INFO
    } else {
        SZ_KEY
    };
    match (has_sub, is_cjk) {
        // Latin two-function key: primary letter on the left, vertically
        // centered; secondary label at the lower-right.
        (true, false) => {
            draw_key_text(
                canvas,
                model,
                label,
                region.x + region.width * 30 / 100,
                region.y + region.height / 2,
                size,
                style.text,
            );
            draw_sublabel(canvas, model, sublabel, region, SZ_INFO);
        }
        // CJK two-function key: centered main label with a lower-right
        // subscript, matching the device silk-screen.
        (true, true) => {
            draw_key_text(
                canvas,
                model,
                label,
                region.x + region.width / 2,
                region.y + region.height * 40 / 100,
                size,
                style.text,
            );
            draw_sublabel(canvas, model, sublabel, region, SZ_KEY);
        }
        _ => {
            draw_key_text(
                canvas,
                model,
                label,
                region.x + region.width / 2,
                region.y + region.height / 2,
                size,
                style.text,
            );
        }
    }
    if def.label == "ENT" {
        let tail = "MR";
        draw_key_text(
            canvas,
            model,
            tail,
            region.x + region.width * 70 / 100,
            region.y + region.height * 70 / 100,
            SZ_INFO,
            sublabel_color(model),
        );
    }
}

fn draw_sublabel(
    canvas: &mut Canvas,
    model: MachineModel,
    sublabel: Option<(&'static str, u32)>,
    region: Rect,
    size: u8,
) {
    if let Some((sub, color)) = sublabel {
        draw_key_text(
            canvas,
            model,
            sub,
            region.x + region.width * 70 / 100,
            region.y + region.height * 72 / 100,
            size,
            color,
        );
    }
}

/// Small colored captions printed on the shell beside a key: the category
/// labels above the hotkeys, the F-key captions, and the scientific
/// superscripts above the keyboard rows.
fn draw_key_captions(canvas: &mut Canvas, model: MachineModel, region: Rect, def: &KeyDef) {
    if let Some((category, color)) = category_label(model, def) {
        let (size, offset) = match model {
            MachineModel::Nc3000 => (16, 13),
            MachineModel::Pc1000 => (22, 24),
            _ => (SZ_INFO, 16),
        };
        draw_key_text(
            canvas,
            model,
            category,
            region.x + region.width / 2,
            region.y - offset,
            size,
            color,
        );
    }
    if let Some(caption) = f_key_caption(model, def) {
        match model {
            MachineModel::Nc1020 => {
                // White pill button to the LEFT of the blue F key.
                let pill_captions = ["同反义", "变化", "解析", "例句"];
                canvas.text_centered(
                    &format!("F{}", def.dcol - 1),
                    836,
                    [143, 201, 259, 316][(def.dcol - 2) as usize],
                    16,
                    0x182018,
                );
                let pill = pill_captions[(def.dcol - 2) as usize];
                draw_aux_button(
                    canvas,
                    Rect::centered(885, [143, 201, 259, 316][(def.dcol - 2) as usize], 70, 31),
                    0xFAFAF8,
                    0x3A3E42,
                    pill,
                    SZ_TAG,
                );
                // Label text ("F1 插入") above the blue button, shifted right.
                let label = format!("F{} {}", def.dcol - 1, caption);
                canvas.text_centered(
                    &label,
                    region.x + region.width / 2 + 8,
                    region.y - 16,
                    SZ_INFO,
                    0x3A3E42,
                );
            }
            MachineModel::Nc2000 | MachineModel::Nc2600c => {
                canvas.text_centered(
                    &format!("F{} {caption}", def.dcol - 1),
                    region.x + region.width / 2,
                    region.y - 16,
                    SZ_INFO,
                    0x2A3C78,
                );
            }
            MachineModel::Pc1000 => {
                draw_key_text(
                    canvas,
                    model,
                    &format!("F{}", def.dcol - 1),
                    region.x + region.width / 2,
                    region.y - 16,
                    SZ_INFO,
                    0x1A3298,
                );
            }
            MachineModel::Cc800
            | MachineModel::Cc880
            | MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360
            | MachineModel::Pc1000a
            | MachineModel::Pc110
            | MachineModel::Pc120
            | MachineModel::Pc200
            | MachineModel::Pc220
            | MachineModel::Pc260
            | MachineModel::Pc270
            | MachineModel::Pc500
            | MachineModel::Pc530
            | MachineModel::Pc560
            | MachineModel::Pc700
            | MachineModel::Gp150
            | MachineModel::Gp160
            | MachineModel::Pc505
            | MachineModel::Pc506
            | MachineModel::Pc1010
            | MachineModel::Pc1300
            | MachineModel::Pc2300 => {
                canvas.text_centered(
                    caption,
                    region.x + region.width / 2,
                    region.y - 18,
                    SZ_INFO,
                    0x3A3E42,
                );
            }
        }
    }
    if model == MachineModel::Pc1000 && def.drow == 2 && def.dcol == 9 {
        // Small blue house icon above the P key on the reference photo.
        let x = region.x + region.width / 2;
        let y = region.y - 8;
        canvas.line(x, y - 10, x - 9, y - 2, 3, 0x1A3298);
        canvas.line(x - 9, y - 2, x + 9, y - 2, 3, 0x1A3298);
        canvas.line(x + 9, y - 2, x, y - 10, 3, 0x1A3298);
        canvas.line(x - 6, y - 2, x - 6, y + 7, 3, 0x1A3298);
        canvas.line(x + 6, y - 2, x + 6, y + 7, 3, 0x1A3298);
        canvas.line(x - 6, y + 7, x + 6, y + 7, 3, 0x1A3298);
        return;
    }
    if model == MachineModel::Pc1000 && def.drow == 4 && def.dcol == 2 {
        // Degree / minute / second symbols (° ′ ″) above the C key, drawn as
        // a small ring and slanted prime strokes to match the reference.
        let color = 0x1A3298;
        canvas.ring(314, 1154, 4, 2, color);
        canvas.line(328, 1150, 325, 1157, 3, color);
        canvas.line(336, 1150, 333, 1157, 3, color);
        canvas.line(341, 1150, 338, 1157, 3, color);
        return;
    }
    if let Some((superscript, color)) = key_superscript(model, def) {
        draw_key_text(
            canvas,
            model,
            superscript,
            region.x + region.width / 2,
            region.y - 8,
            SZ_INFO,
            color,
        );
    }
}

/// PC1000 keycaps have a softer top-to-bottom gradient than the shared
/// button renderer: a dark rounded outline, a subtle grey cast shadow and a
/// gently lit face that matches the photograph.
fn draw_pc1000_button(canvas: &mut Canvas, region: Rect, style: ButtonStyle) -> (Rect, usize) {
    let radius = match style.shape {
        ButtonShape::Rect(radius) => radius,
        ButtonShape::Capsule | ButtonShape::Circle => region.height / 2,
    };
    let shadow = Rect {
        x: region.x + 2,
        y: region.y + 3,
        ..region
    };
    canvas.rounded_rect(shadow, radius, mix(style.border, 0xAAAAAA, 1, 1));
    canvas.rounded_rect(region, radius, style.border);
    let inset = Rect {
        x: region.x + 4,
        y: region.y + 4,
        width: region.width - 8,
        height: region.height - 9,
    };
    let inner_radius = radius.saturating_sub(2).max(2);
    canvas.gradient_rounded_rect(
        inset,
        inner_radius,
        mix(style.face, WHITE, 12, 1),
        mix(style.face, BLACK, 9, 1),
    );
    canvas.rounded_rect(
        Rect {
            x: inset.x + 4,
            y: inset.y + 2,
            width: inset.width - 8,
            height: 2,
        },
        1,
        mix(style.face, WHITE, 4, 1),
    );
    (inset, inner_radius)
}

pub(super) fn draw_styled_button(
    canvas: &mut Canvas,
    region: Rect,
    style: ButtonStyle,
) -> (Rect, usize) {
    let radius = match style.shape {
        ButtonShape::Rect(radius) => radius,
        ButtonShape::Capsule | ButtonShape::Circle => region.height / 2,
    };
    let shadow = Rect {
        x: region.x + 3,
        y: region.y + 4,
        ..region
    };
    canvas.rounded_rect(shadow, radius, mix(style.border, 0xAAAAAA, 1, 1));
    canvas.rounded_rect(region, radius, style.border);
    let inset = Rect {
        x: region.x + 3,
        y: region.y + 3,
        width: region.width - 6,
        height: region.height - 7,
    };
    let inner_radius = radius.saturating_sub(2).max(2);
    canvas.gradient_rounded_rect(
        inset,
        inner_radius,
        mix(style.face, WHITE, 5, 1),
        mix(style.face, BLACK, 9, 1),
    );
    // Specular highlight: a thin line across the button face. For round
    // buttons it sits at the vertical center (matching the device silk);
    // for rectangular keys it stays near the top edge.
    let spec_y = match style.shape {
        ButtonShape::Circle => inset.y + inset.height / 2,
        _ => inset.y + 2,
    };
    canvas.rounded_rect(
        Rect {
            x: inset.x + 4,
            y: spec_y,
            width: inset.width - 8,
            height: 2,
        },
        1,
        mix(style.face, WHITE, 7, 1),
    );
    (inset, inner_radius)
}

/// Draw a raised keycap with explicit gradient stops and return its inset
/// face rectangle. Newer skins use this directly so each model can pick its
/// own face colors without going through the shared legacy style table.
pub(super) fn draw_gradient_button(
    canvas: &mut Canvas,
    region: Rect,
    radius: usize,
    border: u32,
    top: u32,
    bottom: u32,
) -> Rect {
    let shadow = Rect {
        x: region.x + 2,
        y: region.y + 4,
        ..region
    };
    canvas.rounded_rect(shadow, radius, mix(border, WHITE, 2, 1));
    canvas.rounded_rect(region, radius, border);
    let inset = Rect {
        x: region.x + 3,
        y: region.y + 3,
        width: region.width.saturating_sub(6),
        height: region.height.saturating_sub(7),
    };
    let inner_radius = radius.saturating_sub(2).max(2);
    canvas.gradient_rounded_rect(inset, inner_radius, top, bottom);
    canvas.rounded_rect(
        Rect {
            x: inset.x + 4,
            y: inset.y + 2,
            width: inset.width.saturating_sub(8),
            height: 2,
        },
        1,
        mix(top, WHITE, 7, 1),
    );
    inset
}

pub(super) fn draw_aux_button(
    canvas: &mut Canvas,
    region: Rect,
    face: u32,
    text: u32,
    label: &str,
    size: u8,
) {
    draw_styled_button(
        canvas,
        region,
        ButtonStyle {
            face,
            border: mix(face, BLACK, 2, 1),
            text,
            shape: ButtonShape::Rect(8),
        },
    );
    canvas.text_centered(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        text,
    );
}

/// The three NC clamshells use recessed LCDs and segmented hinges.
fn nc_glass(canvas: &mut Canvas, screen: Rect, top: u32, bottom: u32) {
    canvas.gradient_rounded_rect(screen, 7, top, bottom);
    for dy in 0..screen.height {
        for dx in 0..screen.width {
            let depth = (dy * 2)
                .min(dx * 3)
                .min((screen.width - 1 - dx) * 5)
                .min((screen.height - 1 - dy) * 10);
            if depth < 35 {
                let x = screen.x + dx;
                let y = screen.y + dy;
                let weight = if depth == 0 {
                    170
                } else {
                    (35 - depth).pow(2) as u32 / 13
                };
                let bg = canvas.pixels[y * SOURCE_WIDTH + x];
                canvas.set_pixel(x, y, mix(0x121816, bg, weight, 255 - weight));
            }
        }
    }
}

fn nc_chassis(canvas: &mut Canvas, model: MachineModel) {
    let blue = model == MachineModel::Nc1020;
    let large = model == MachineModel::Nc3000;
    let (rim, face, deck, hinge, drum) = match model {
        MachineModel::Nc1020 => (0x076BD1, 0xF4F3F4, 0xF2F0EF, 707, 0x0C71D4),
        MachineModel::Nc2000 => (0x9CA6D5, 0xBBC0E5, 0xEBEBEB, 686, 0x8F9BDB),
        _ => (0xA7A5A5, 0xDAD9D9, 0xDADADA, 682, 0xBF825F),
    };
    let edge = if large {
        57
    } else if blue {
        39
    } else {
        43
    };
    let base = if blue {
        1390
    } else if large {
        1380
    } else {
        1365
    };
    let border = if large { 16 } else { 17 };
    for x in 14usize..1072 {
        let d = x.abs_diff(543);
        let rise = d * d / if large { 10200 } else { 17800 };
        let top = if blue { 23 + rise } else { 18 + rise };
        if x >= edge && x < 1086 - edge {
            for y in top..hinge - 22 {
                let dist = (y - top)
                    .min(x - edge)
                    .min(1085 - edge - x)
                    .min(hinge - 23 - y);
                let color = if dist < border {
                    match dist {
                        0..=2 => mix(rim, 0, 3, 1),
                        3..=6 => mix(rim, WHITE, 3, 1),
                        14.. => mix(rim, 0x181818, 1, 1),
                        _ => rim,
                    }
                } else {
                    mix(face, mix(face, 0, 30, 1), 700 - y as u32, y as u32)
                };
                canvas.set_pixel(x, y, color);
            }
        }
    }
    let w = if blue {
        1054
    } else if large {
        1014
    } else {
        1000
    };
    let start = hinge + 28;
    let h = base - start;
    canvas.rounded_rect(Rect::centered(543, start + h / 2, w, h), 42, 0x989697);
    canvas.gradient_rounded_rect(
        Rect::centered(543, start + h / 2 - 3, w - 6, h - 8),
        38,
        deck,
        mix(deck, 0, 36, 1),
    );
    let y = hinge;
    if !large {
        canvas.rounded_rect(
            Rect::centered(543, hinge - 21, 946, 12),
            4,
            if blue { WHITE } else { 0xCBCBD3 },
        );
    }
    barrel(
        canvas,
        Rect::centered(543, y, 1086 - 2 * edge, 22),
        6,
        if large { 0x383434 } else { rim },
        if blue { 0x0D69C8 } else { 0xE7E6E6 },
    );
    for x in [edge + 46, 1040 - edge] {
        barrel(canvas, Rect::centered(x, y, 92, 59), 13, 0x969494, 0xFFFFFF);
    }
    for x in [edge + 148, 938 - edge] {
        barrel(
            canvas,
            Rect::centered(x, y, 115, 61),
            17,
            mix(drum, 0, 1, 1),
            mix(drum, WHITE, 2, 1),
        );
    }
    if large {
        for (x, w) in [(420, 330), (787, 88)] {
            barrel(canvas, Rect::centered(x, y, w, 58), 4, 0x79777A, 0xFFFFFF);
        }
    } else {
        barrel(
            canvas,
            Rect::centered(330, y, 146, 36),
            4,
            0x77777A,
            0xFFFFFF,
        );
    }
    barrel(
        canvas,
        Rect::centered(543, 46, 66, 32),
        5,
        0x474549,
        if large { 0x555457 } else { WHITE },
    );
    canvas.rounded_rect(Rect::centered(542, base - 36, 86, 24), 2, 0x434141);
    canvas.rounded_rect(
        Rect::centered(542, base - 34, 74, 17),
        1,
        if blue {
            0x075086
        } else if large {
            0x141414
        } else {
            0xB3B2B2
        },
    );
}

fn nc_speaker(canvas: &mut Canvas, blue: bool) {
    let (y, h) = if blue { (820, 169) } else { (814, 176) };
    canvas.rounded_rect(
        Rect::centered(543, y, if blue { 996 } else { 974 }, h),
        7,
        0x938F8F,
    );
    canvas.gradient_rounded_rect(
        Rect::centered(543, y, if blue { 990 } else { 968 }, h - 7),
        6,
        if blue { 0xD2D2D5 } else { 0xE6E5E5 },
        if blue { 0xD0CFD2 } else { 0xE1E0E0 },
    );
    let start = if blue { 752 } else { 740 };
    for row in 0..=if blue { 9 } else { 10 } {
        for col in 0..=19 {
            let x = if blue { 119 + col * 15 } else { 120 + col * 15 };
            let y = if blue {
                start + row * 146 / 10
            } else {
                start + row * 15
            };
            canvas.circle(x, y + 1, 6, WHITE);
            canvas.circle(x, y, 4, 0x15151A);
        }
    }
    if blue {
        canvas.text_centered("w w w . g g v . c o m . c n", 838, 870, 20, 0x242221);
    } else {
        canvas.text_centered("www.ggv.com.cn", 879, 764, 28, 0x434343);
    }
    for (x, label) in [(107, "发音"), (205, "报时")] {
        draw_aux_button(
            canvas,
            Rect::centered(x, if blue { 951 } else { 946 }, 72, 40),
            0xF88A2B,
            0x271006,
            label,
            22,
        );
    }
    canvas.text_centered_bold("RESET", 303, 939, 16, 0x272727);
    canvas.circle(303, 965, 9, 0x25203D);
    canvas.circle(304, 966, 6, 0x3267A1);
}

fn nc_brand(canvas: &mut Canvas, x: usize, y: usize, size: u8) {
    canvas.text_centered_bold("文曲星", x, y, size, 0x565457);
    let logo = x + size as usize * 2 + 52;
    canvas.rounded_rect(Rect::centered(logo, y + 12, 130, 34), 16, 0x161821);
    canvas.text_centered("真人发音", logo, y + 12, 20, WHITE);
}

fn key_style(model: MachineModel, def: &KeyDef) -> ButtonStyle {
    let base = match model {
        MachineModel::Nc1020 => ButtonStyle {
            face: 0xDCD8D0,
            border: 0x8E8878,
            text: 0x2A2418,
            shape: ButtonShape::Rect(8),
        },
        MachineModel::Nc2000 | MachineModel::Nc2600c => ButtonStyle {
            face: 0xF8F8F8,
            border: 0x2A2E32,
            text: 0x1B1D1F,
            shape: ButtonShape::Rect(3),
        },
        MachineModel::Pc1000 => ButtonStyle {
            face: 0x4A505B,
            border: 0x101215,
            text: 0xF2F4F6,
            shape: ButtonShape::Rect(15),
        },
        MachineModel::Cc800
        | MachineModel::Cc880
        | MachineModel::Nc3000
        | MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360
        | MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => ButtonStyle {
            face: 0x4A4E54,
            border: 0x14161A,
            text: 0xF2F4F6,
            shape: ButtonShape::Rect(13),
        },
    };
    match (model, def.drow, def.dcol) {
        (MachineModel::Nc1020, 0, _) => ButtonStyle {
            face: 0xB0A8C2,
            border: 0x5A5470,
            text: 0x2E2A3A,
            shape: ButtonShape::Rect(8),
        },
        (MachineModel::Nc1020, 1, 2..=5) => ButtonStyle {
            face: 0xA8D0E4,
            border: 0x4E7896,
            text: 0x1E4E78,
            shape: ButtonShape::Rect(8),
        },
        (MachineModel::Nc1020, 1, 8) => ButtonStyle {
            face: 0xA8D0E4,
            border: 0x4E7896,
            text: 0x1E4E78,
            shape: ButtonShape::Circle,
        },
        (MachineModel::Nc1020, 3, 9) => ButtonStyle {
            face: 0xF89040,
            border: 0xA85410,
            text: 0x502800,
            shape: ButtonShape::Rect(8),
        },
        (MachineModel::Nc1020, 5, 0) => ButtonStyle {
            face: 0xE8E0D0,
            border: 0x8E8878,
            text: 0xC0202C,
            shape: ButtonShape::Rect(8),
        },
        (MachineModel::Pc1000, 0, 0..=5) => ButtonStyle {
            face: 0x7A6D86,
            border: 0x1A161E,
            text: 0xF5F2F8,
            shape: ButtonShape::Rect(13),
        },
        (MachineModel::Pc1000, 0, 6) => ButtonStyle {
            face: 0xFCC040,
            border: 0x8E6208,
            text: 0xFFFFFF,
            shape: ButtonShape::Rect(13),
        },
        (MachineModel::Pc1000, 1, 2..=5) => ButtonStyle {
            face: 0x4A505B,
            border: 0x101215,
            text: 0xF2F4F6,
            shape: ButtonShape::Rect(13),
        },
        (MachineModel::Pc1000, 1, 8) => ButtonStyle {
            face: 0xF6E0D6,
            border: 0x1A1C1E,
            text: 0x2F5FA8,
            shape: ButtonShape::Capsule,
        },
        (MachineModel::Pc1000, 3, 9) => ButtonStyle {
            face: 0xFDB930,
            border: 0x8E6208,
            text: 0xFFFFFF,
            shape: ButtonShape::Rect(13),
        },
        (MachineModel::Pc1000, 5, 0) => ButtonStyle {
            face: 0x4A505B,
            border: 0x101215,
            text: 0xE884B4,
            shape: ButtonShape::Rect(13),
        },
        (MachineModel::Nc2000 | MachineModel::Nc2600c, 0, _) => ButtonStyle {
            face: 0xB3C975,
            border: 0x2A2E32,
            text: 0x171717,
            shape: ButtonShape::Rect(3),
        },
        (MachineModel::Nc2000 | MachineModel::Nc2600c, 1, 2..=5)
        | (MachineModel::Nc2000 | MachineModel::Nc2600c, 1, 8) => ButtonStyle {
            face: 0xF0F0F0,
            border: 0x2A2E32,
            text: 0x2A3C78,
            shape: ButtonShape::Rect(3),
        },
        (MachineModel::Nc2000 | MachineModel::Nc2600c, 3, 9) => ButtonStyle {
            face: 0x5FC0C8,
            border: 0x2A2E32,
            text: 0x0F3540,
            shape: ButtonShape::Rect(3),
        },
        (MachineModel::Nc2000 | MachineModel::Nc2600c, 5, 0) => ButtonStyle {
            face: 0xF0F0F0,
            border: 0x2A2E32,
            text: 0xE06010,
            shape: ButtonShape::Rect(3),
        },
        (MachineModel::Nc3000, 1, 2..=5) => ButtonStyle {
            face: 0xBEC1C3,
            border: 0x4E5256,
            text: 0x3A3E42,
            shape: ButtonShape::Circle,
        },
        (MachineModel::Nc3000, 1, 8) => ButtonStyle {
            face: 0xC2C4C6,
            border: 0x4E5256,
            text: 0x8E9296,
            shape: ButtonShape::Circle,
        },
        (MachineModel::Nc3000, 3, 9) => ButtonStyle {
            face: 0xE0A2C2,
            border: 0x9E4E6E,
            text: 0x7E2450,
            shape: ButtonShape::Rect(13),
        },
        _ => base,
    }
}

fn numeric_legend(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (2, 4..=6) => Some(["7", "8", "9"][(def.dcol - 4) as usize]),
        (3, 4..=6) => Some(["4", "5", "6"][(def.dcol - 4) as usize]),
        (4, 4..=6) => Some(["1", "2", "3"][(def.dcol - 4) as usize]),
        (5, 4) => Some("0"),
        (5, 5) => Some("•"),
        _ => None,
    }
}

fn segment_color(model: MachineModel) -> u32 {
    match model {
        MachineModel::Nc1020 => 0x1A5ECC,
        MachineModel::Pc1000 => 0x6FD1CF,
        MachineModel::Nc2000 | MachineModel::Nc2600c => 0x4048C8,
        MachineModel::Cc800
        | MachineModel::Cc880
        | MachineModel::Nc3000
        | MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360 => 0x7AC8CE,
        MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => 0x7AC8CE,
    }
}

fn segment_text_color(model: MachineModel) -> u32 {
    match model {
        MachineModel::Pc1000 | MachineModel::Nc3000 => 0x1A1A1A,
        _ => 0xFFFFFF,
    }
}

fn arrow_color(model: MachineModel, _label: &str) -> u32 {
    match model {
        MachineModel::Nc1020 => 0xC4202C,
        MachineModel::Nc2000 | MachineModel::Nc2600c => 0xF08228,
        _ => 0xE884B4,
    }
}

fn arrow_direction(label: &str) -> Option<(isize, isize)> {
    match label {
        "LT" => Some((-1, 0)),
        "RT" => Some((1, 0)),
        "UP" | "PGUP" => Some((0, -1)),
        "DN" | "PGDN" => Some((0, 1)),
        _ => None,
    }
}

/// The label printed on a key face, using the real device silk-screen text.
fn display_label(model: MachineModel, def: &KeyDef) -> &'static str {
    if def.drow == 0 {
        return match (model, def.dcol) {
            (MachineModel::Nc1020, 0) => "英汉",
            (MachineModel::Nc1020, 1) => "名片",
            (MachineModel::Nc1020, 2) => "计算",
            (MachineModel::Nc1020, 3) => "行程",
            (MachineModel::Nc1020, 4) => "测验",
            (MachineModel::Nc1020, 5) => "时间",
            (MachineModel::Nc1020, 6) => "网络",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 0) => "英汉",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 1) => "名片",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 2) => "计算",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 3) => "行程",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 4) => "测验",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 5) => "时间",
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 6) => "网络",
            (MachineModel::Pc1000, 0) => "英汉",
            (MachineModel::Pc1000, 1) => "名片",
            (MachineModel::Pc1000, 2) => "计算",
            (MachineModel::Pc1000, 3) => "提醒",
            (MachineModel::Pc1000, 4) => "资料",
            (MachineModel::Pc1000, 5) => "时间",
            (MachineModel::Pc1000, 6) => "网络",
            (MachineModel::Nc3000, 0) => "PDA",
            (MachineModel::Nc3000, 1) => "计算",
            (MachineModel::Nc3000, 2) => "时间",
            (MachineModel::Nc3000, 3) => "英汉",
            (MachineModel::Nc3000, 4) => "AHD",
            (MachineModel::Nc3000, 5) => "剑桥",
            _ => def.label,
        };
    }
    match (model, def.drow, def.dcol) {
        (MachineModel::Nc1020, 1, _) | (MachineModel::Nc2000 | MachineModel::Nc2600c, 1, 8) => "",
        (MachineModel::Pc1000, 1, 8) => "",
        (MachineModel::Nc2000 | MachineModel::Nc2600c, 1, 2..=5) => "",
        (MachineModel::Nc3000, 1, 8) => "",
        (MachineModel::Nc3000, 1, 2..=5) => match def.dcol {
            2 => "F1",
            3 => "F2",
            4 => "F3",
            _ => "F4",
        },
        (MachineModel::Pc1000, 1, 2) => "插入",
        (MachineModel::Pc1000, 1, 3) => "删除",
        (MachineModel::Pc1000, 1, 4) => "查找",
        (MachineModel::Pc1000, 1, 5) => "修改",
        (MachineModel::Pc1000, 3, 9) => "",
        (_, 1, 2..=5) => match def.dcol {
            2 => "F1",
            3 => "F2",
            4 => "F3",
            _ => "F4",
        },
        (_, 3, 9) => "输入",
        (_, 5, 0) => match model {
            MachineModel::Nc2000 | MachineModel::Nc2600c => "变焦",
            MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360 => "帮助",
            MachineModel::Pc1000a | MachineModel::Pc110 | MachineModel::Pc120 => "帮助",
            _ => "求助",
        },
        (_, 5, 1) => match model {
            MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360 => "中英度",
            MachineModel::Pc1000a | MachineModel::Pc110 | MachineModel::Pc120 => "中英度",
            _ => "中英数",
        },
        (_, 5, 2) => "输入法",
        (_, 5, 3) => match model {
            MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360 => "删除",
            MachineModel::Pc1000a | MachineModel::Pc110 | MachineModel::Pc120 => "删除",
            _ => "跳出",
        },
        (_, 5, 6) => "空格",
        _ => def.label,
    }
}

/// The colored caption printed on the shell above a hotkey.
fn category_label(model: MachineModel, def: &KeyDef) -> Option<(&'static str, u32)> {
    let entries: &[&str] = match model {
        MachineModel::Nc1020 => &["汉英", "通讯", "换算", "资料", "游戏", "其他"],
        MachineModel::Nc2000 | MachineModel::Nc2600c => {
            &["汉英", "通讯", "换算", "记事", "游戏", "其他"]
        }
        MachineModel::Pc1000 => &["汉英", "记事", "换算", "测验", "游戏", "其他"],
        MachineModel::Cc800
        | MachineModel::Cc880
        | MachineModel::Nc3000
        | MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360 => &["游戏", "换算", "系统", "汉英", "词库", "学习"],
        MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => &["游戏", "换算", "系统", "汉英", "词库", "学习"],
    };
    let color = category_color(model);
    match (model, def.drow, def.dcol) {
        (MachineModel::Nc3000, 0, column @ 0..=5) => Some((entries[column as usize], color)),
        (MachineModel::Nc3000, _, _) => None,
        (_, 0, column @ 0..=5) => Some((entries[column as usize], color)),
        _ => None,
    }
}

fn category_color(model: MachineModel) -> u32 {
    match model {
        MachineModel::Nc1020 => 0xC0202C,
        _ => 0x2F55B4,
    }
}

/// The function-key caption shown beside or above the F1-F4 buttons.
fn f_key_caption(model: MachineModel, def: &KeyDef) -> Option<&'static str> {
    if def.drow != 1 || !matches!(def.dcol, 2..=5) {
        return None;
    }
    Some(match (model, def.dcol) {
        (_, 2) => "插入",
        (_, 3) => "删除",
        (MachineModel::Nc1020, 4) => "查设",
        (_, 4) => "查找",
        _ => "修改",
    })
}

fn key_superscript(model: MachineModel, def: &KeyDef) -> Option<(&'static str, u32)> {
    let color = superscript_color(model);
    if model == MachineModel::Pc1000 && def.drow == 3 && def.dcol == 9 {
        return Some(("输入", 0x1A3298));
    }
    if def.drow == 5 {
        return match (model, def.dcol) {
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 2) => Some(("反查CAPS", color)),
            (MachineModel::Nc2000 | MachineModel::Nc2600c, 4) => Some(("录音", color)),
            (MachineModel::Nc3000, 4) => Some(("双解", color)),
            (MachineModel::Nc3000, 5) => Some(("英解 −", color)),
            (MachineModel::Nc3000, 6) => Some(("汉解 √", color)),
            (MachineModel::Pc1000, 4) => Some(("继续", color)),
            (_, 1) => Some(("SHIFT", color)),
            (_, 2) => Some(("CAPS", color)),
            (_, 5) => Some(("−", color)),
            (_, 6) => Some(("√", color)),
            _ => None,
        };
    }
    let latin = match (def.drow, def.dcol) {
        (2, 0) => "sin⁻¹",
        (2, 1) => "cos⁻¹",
        (2, 2) => "tan⁻¹",
        (2, 3) => "hyp",
        (2, 8) => "#",
        (2, 9) => "合",
        (3, 0) => "10ˣ",
        (3, 1) => "eˣ",
        (3, 2) => "ʸ√x",
        (3, 3) => "x²",
        (3, 7) => "?",
        (3, 8) => "*",
        (4, 0) => ")",
        (4, 1) => "x!",
        (4, 2) => "° //”",
        _ => return None,
    };
    Some((latin, color))
}

fn superscript_color(model: MachineModel) -> u32 {
    match model {
        MachineModel::Nc3000 | MachineModel::Nc2000 | MachineModel::Nc2600c => 0x2A3C78,
        MachineModel::Pc1000 => 0x1A3298,
        _ => 0xC0202C,
    }
}

fn key_sublabel(model: MachineModel, def: &KeyDef) -> Option<(&'static str, u32)> {
    let label = match (def.drow, def.dcol) {
        (2, 0) => "sin",
        (2, 1) => "cos",
        (2, 2) => "tan",
        (2, 3) => "1/x",
        (2, 7) => "%",
        (2, 8) => "÷",
        (2, 9) => "MC",
        (3, 0) => "log",
        (3, 1) => "ln",
        (3, 2) => "xʸ",
        (3, 3) => "√",
        (3, 7) => "±",
        (3, 8) => "x",
        (4, 0) => "(",
        (4, 1) => "π",
        (4, 2) => "EXP",
        (4, 3) => "c",
        (5, 3) => "AC",
        (5, 6) => "=",
        _ => return None,
    };
    // V key's "c" subscript is red on the reference device.
    let color = if matches!((def.drow, def.dcol), (5, 3) | (4, 3))
        && matches!(
            model,
            MachineModel::Nc1020 | MachineModel::Nc2000 | MachineModel::Nc2600c
        ) {
        0xC0202C
    } else {
        sublabel_color(model)
    };
    Some((label, color))
}

fn sublabel_color(model: MachineModel) -> u32 {
    match model {
        MachineModel::Nc1020 | MachineModel::Nc2000 | MachineModel::Nc2600c => 0x2456B0,
        MachineModel::Pc1000 => 0x8ED4D2,
        MachineModel::Cc800
        | MachineModel::Cc880
        | MachineModel::Nc3000
        | MachineModel::Tc1000
        | MachineModel::Tc1000s
        | MachineModel::Tc808
        | MachineModel::Tc800
        | MachineModel::Tc806
        | MachineModel::Cc100
        | MachineModel::Cc180
        | MachineModel::Cc300
        | MachineModel::Cc360
        | MachineModel::Nc360 => 0x7AC8CE,
        MachineModel::Pc1000a
        | MachineModel::Pc110
        | MachineModel::Pc120
        | MachineModel::Pc200
        | MachineModel::Pc220
        | MachineModel::Pc260
        | MachineModel::Pc270
        | MachineModel::Pc500
        | MachineModel::Pc530
        | MachineModel::Pc560
        | MachineModel::Pc700
        | MachineModel::Gp150
        | MachineModel::Gp160
        | MachineModel::Pc505
        | MachineModel::Pc506
        | MachineModel::Pc1010
        | MachineModel::Pc1300
        | MachineModel::Pc2300 => 0x7AC8CE,
    }
}

fn text_width(text: &str, size: u8) -> i32 {
    let mut width = 0;
    let count = text.chars().count();
    for (index, ch) in text.chars().enumerate() {
        match font::glyph(ch, size) {
            Some(glyph) => {
                if index + 1 == count {
                    width += glyph.x_offset + glyph.width as i32;
                } else {
                    width += glyph.advance;
                }
            }
            None => width += size as i32 / 2,
        }
    }
    width
}

pub(super) fn mix(first: u32, second: u32, first_weight: u32, second_weight: u32) -> u32 {
    let total = first_weight + second_weight;
    let channel = |shift: u32| {
        (((first >> shift) & 0xFFu32) * first_weight
            + ((second >> shift) & 0xFFu32) * second_weight)
            / total
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub(super) struct Canvas {
    pixels: Vec<u32>,
}

impl Canvas {
    pub(super) fn new() -> Self {
        Self {
            pixels: vec![WINDOW_BACKGROUND; SOURCE_WIDTH * SOURCE_HEIGHT],
        }
    }

    pub(super) fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < SOURCE_WIDTH && y < SOURCE_HEIGHT {
            self.pixels[y * SOURCE_WIDTH + x] = color;
        }
    }

    pub(super) fn get_pixel(&self, x: usize, y: usize) -> u32 {
        if x < SOURCE_WIDTH && y < SOURCE_HEIGHT {
            self.pixels[y * SOURCE_WIDTH + x]
        } else {
            WINDOW_BACKGROUND
        }
    }

    pub(super) fn rounded_rect(&mut self, rect: Rect, radius: usize, color: u32) {
        self.paint_rounded_rect(rect, radius, |_| color);
    }

    pub(super) fn gradient_rounded_rect(
        &mut self,
        rect: Rect,
        radius: usize,
        top: u32,
        bottom: u32,
    ) {
        let span = rect.height.max(1).saturating_sub(1);
        self.paint_rounded_rect(rect, radius, |row| {
            let weight = row.min(span);
            mix(top, bottom, (span - weight) as u32, weight as u32)
        });
    }

    /// Fill each row from `top` to `bottom` with the span returned by `span`
    /// and the color returned by `color`. Lets a skin describe an analytic
    /// curved silhouette (arched lid, rounded bottom, curved notch) without
    /// hard-coding per-pixel bitmaps.
    pub(super) fn fill_profile(
        &mut self,
        top: usize,
        bottom: usize,
        span: impl Fn(usize) -> Option<(usize, usize)>,
        color: impl Fn(usize) -> u32,
    ) {
        for y in top..bottom.min(SOURCE_HEIGHT) {
            if let Some((left, right)) = span(y) {
                let color = color(y);
                for x in left..right.min(SOURCE_WIDTH) {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    pub(super) fn horizontal_gradient_rounded_rect(
        &mut self,
        rect: Rect,
        radius: usize,
        left: u32,
        right: u32,
    ) {
        let span = rect.width.max(1).saturating_sub(1);
        let x1 = (rect.x + rect.width).min(SOURCE_WIDTH);
        let y1 = (rect.y + rect.height).min(SOURCE_HEIGHT);
        let radius = radius.min(rect.width / 2).min(rect.height / 2);
        for y in rect.y.min(SOURCE_HEIGHT)..y1 {
            for x in rect.x.min(SOURCE_WIDTH)..x1 {
                let dx = if x < rect.x + radius {
                    rect.x + radius - x
                } else {
                    x.saturating_sub(rect.x + rect.width - radius - 1)
                };
                let dy = if y < rect.y + radius {
                    rect.y + radius - y
                } else {
                    y.saturating_sub(rect.y + rect.height - radius - 1)
                };
                if dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius {
                    let weight = (x - rect.x).min(span);
                    self.pixels[y * SOURCE_WIDTH + x] =
                        mix(left, right, (span - weight) as u32, weight as u32);
                }
            }
        }
    }

    fn paint_rounded_rect(&mut self, rect: Rect, radius: usize, color: impl Fn(usize) -> u32) {
        let x1 = (rect.x + rect.width).min(SOURCE_WIDTH);
        let y1 = (rect.y + rect.height).min(SOURCE_HEIGHT);
        let radius = radius.min(rect.width / 2).min(rect.height / 2);
        for y in rect.y.min(SOURCE_HEIGHT)..y1 {
            let color = color(y.saturating_sub(rect.y));
            for x in rect.x.min(SOURCE_WIDTH)..x1 {
                let dx = if x < rect.x + radius {
                    rect.x + radius - x
                } else {
                    x.saturating_sub(rect.x + rect.width - radius - 1)
                };
                let dy = if y < rect.y + radius {
                    rect.y + radius - y
                } else {
                    y.saturating_sub(rect.y + rect.height - radius - 1)
                };
                if dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    pub(super) fn circle(&mut self, center_x: usize, center_y: usize, radius: usize, color: u32) {
        let rect = Rect::centered(center_x, center_y, radius * 2 + 1, radius * 2 + 1);
        for y in rect.y..(rect.y + rect.height).min(SOURCE_HEIGHT) {
            for x in rect.x..(rect.x + rect.width).min(SOURCE_WIDTH) {
                let dx = x as isize - center_x as isize;
                let dy = y as isize - center_y as isize;
                if dx * dx + dy * dy <= (radius * radius) as isize {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    pub(super) fn ellipse(
        &mut self,
        center_x: usize,
        center_y: usize,
        radius_x: usize,
        radius_y: usize,
        color: u32,
    ) {
        if radius_x == 0 || radius_y == 0 {
            return;
        }
        let rect = Rect {
            x: center_x.saturating_sub(radius_x),
            y: center_y.saturating_sub(radius_y),
            width: radius_x * 2 + 1,
            height: radius_y * 2 + 1,
        };
        let rx2 = (radius_x * radius_x) as isize;
        let ry2 = (radius_y * radius_y) as isize;
        for y in rect.y..(rect.y + rect.height).min(SOURCE_HEIGHT) {
            for x in rect.x..(rect.x + rect.width).min(SOURCE_WIDTH) {
                let dx = x as isize - center_x as isize;
                let dy = y as isize - center_y as isize;
                if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    pub(super) fn ring(
        &mut self,
        center_x: usize,
        center_y: usize,
        radius: usize,
        thickness: usize,
        color: u32,
    ) {
        let inner = radius.saturating_sub(thickness);
        let rect = Rect::centered(center_x, center_y, radius * 2 + 1, radius * 2 + 1);
        for y in rect.y..(rect.y + rect.height).min(SOURCE_HEIGHT) {
            for x in rect.x..(rect.x + rect.width).min(SOURCE_WIDTH) {
                let dx = x as isize - center_x as isize;
                let dy = y as isize - center_y as isize;
                let distance = (dx * dx + dy * dy) as usize;
                if distance <= radius * radius && distance > inner * inner {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    pub(super) fn dot_grid(
        &mut self,
        origin: (usize, usize),
        columns: usize,
        rows: usize,
        spacing: usize,
        radius: usize,
        color: u32,
    ) {
        for row in 0..rows {
            for column in 0..columns {
                self.circle(
                    origin.0 + column * spacing,
                    origin.1 + row * spacing,
                    radius,
                    color,
                );
            }
        }
    }

    pub(super) fn triangle(
        &mut self,
        center_x: usize,
        center_y: usize,
        radius: usize,
        direction: (isize, isize),
        color: u32,
    ) {
        let center_x = center_x as isize;
        let center_y = center_y as isize;
        let radius = radius as isize;
        let perpendicular = (-direction.1, direction.0);
        let tip = (
            center_x + direction.0 * radius,
            center_y + direction.1 * radius,
        );
        let base_center = (
            center_x - direction.0 * radius,
            center_y - direction.1 * radius,
        );
        let points = [
            tip,
            (
                base_center.0 + perpendicular.0 * radius,
                base_center.1 + perpendicular.1 * radius,
            ),
            (
                base_center.0 - perpendicular.0 * radius,
                base_center.1 - perpendicular.1 * radius,
            ),
        ];
        for y in (center_y - radius).max(0)..=(center_y + radius).min(SOURCE_HEIGHT as isize - 1) {
            for x in (center_x - radius).max(0)..=(center_x + radius).min(SOURCE_WIDTH as isize - 1)
            {
                let edge = |first: (isize, isize), second: (isize, isize)| {
                    (x - second.0) * (first.1 - second.1) - (first.0 - second.0) * (y - second.1)
                };
                let signs = [
                    edge(points[0], points[1]),
                    edge(points[1], points[2]),
                    edge(points[2], points[0]),
                ];
                if signs.iter().all(|sign| *sign >= 0) || signs.iter().all(|sign| *sign <= 0) {
                    self.pixels[y as usize * SOURCE_WIDTH + x as usize] = color;
                }
            }
        }
    }

    pub(super) fn line(
        &mut self,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
        thickness: usize,
        color: u32,
    ) {
        let steps = x0.abs_diff(x1).max(y0.abs_diff(y1)).max(1);
        for step in 0..=steps {
            let x = x0 as isize + (x1 as isize - x0 as isize) * step as isize / steps as isize;
            let y = y0 as isize + (y1 as isize - y0 as isize) * step as isize / steps as isize;
            self.rounded_rect(
                Rect::centered(x.max(0) as usize, y.max(0) as usize, thickness, thickness),
                thickness / 2,
                color,
            );
        }
    }

    pub(super) fn text_centered(
        &mut self,
        text: &str,
        center_x: usize,
        center_y: usize,
        size: u8,
        color: u32,
    ) {
        let width = text_width(text, size);
        let Some(top) = ink_top(text, size) else {
            return;
        };
        let bottom = ink_bottom(text, size);
        self.draw_text(
            text,
            center_x as i32 - width / 2,
            center_y as i32 - (top + bottom) / 2,
            size,
            color,
        );
    }

    /// Draw text centred on (center_x, center_y) with its upper rows shifted
    /// right, giving the italic slant of brand marks and number ovals.
    pub(super) fn text_centered_italic(
        &mut self,
        text: &str,
        center_x: usize,
        center_y: usize,
        size: u8,
        color: u32,
    ) {
        let width = text_width(text, size);
        let Some(top) = ink_top(text, size) else {
            return;
        };
        let bottom = ink_bottom(text, size);
        let baseline = center_y as i32 - (top + bottom) / 2;
        let mut pen = center_x as i32 - width / 2;
        for ch in text.chars() {
            let Some(glyph) = font::glyph(ch, size) else {
                pen += size as i32 / 2;
                continue;
            };
            let x = pen + glyph.x_offset;
            let y = baseline + glyph.y_offset;
            for row in 0..glyph.height {
                let shift = (glyph.height - row) as i32 / 7;
                for column in 0..glyph.width {
                    let alpha = glyph.alpha[row * glyph.width + column] as u32;
                    if alpha == 0 {
                        continue;
                    }
                    let pixel_x = x + column as i32 + shift;
                    let pixel_y = y + row as i32;
                    if pixel_x < 0
                        || pixel_x >= SOURCE_WIDTH as i32
                        || pixel_y < 0
                        || pixel_y >= SOURCE_HEIGHT as i32
                    {
                        continue;
                    }
                    let index = pixel_y as usize * SOURCE_WIDTH + pixel_x as usize;
                    let background = self.pixels[index];
                    self.pixels[index] = mix(color, background, alpha, 255 - alpha);
                }
            }
            pen += glyph.advance;
        }
    }

    /// Draw a slightly heavier weight for large key legends, keeping small
    /// annotations single-pass so they stay crisp and legible.
    pub(super) fn text_centered_bold(
        &mut self,
        text: &str,
        center_x: usize,
        center_y: usize,
        size: u8,
        color: u32,
    ) {
        self.text_centered(text, center_x, center_y, size, color);
        if size >= 24 {
            self.text_centered(text, center_x + 1, center_y, size, color);
        }
    }

    pub(super) fn draw_text(&mut self, text: &str, x: i32, baseline_y: i32, size: u8, color: u32) {
        let mut pen = x;
        for ch in text.chars() {
            match font::glyph(ch, size) {
                Some(glyph) => {
                    self.draw_glyph(
                        glyph,
                        pen + glyph.x_offset,
                        baseline_y + glyph.y_offset,
                        color,
                    );
                    pen += glyph.advance;
                }
                None => pen += size as i32 / 2,
            }
        }
    }

    fn draw_glyph(&mut self, glyph: &font::Glyph, x: i32, y: i32, color: u32) {
        for row in 0..glyph.height {
            let pixel_y = y + row as i32;
            if pixel_y < 0 || pixel_y >= SOURCE_HEIGHT as i32 {
                continue;
            }
            for column in 0..glyph.width {
                let alpha = glyph.alpha[row * glyph.width + column] as u32;
                if alpha == 0 {
                    continue;
                }
                let pixel_x = x + column as i32;
                if pixel_x < 0 || pixel_x >= SOURCE_WIDTH as i32 {
                    continue;
                }
                let index = pixel_y as usize * SOURCE_WIDTH + pixel_x as usize;
                let background = self.pixels[index];
                self.pixels[index] = mix(color, background, alpha, 255 - alpha);
            }
        }
    }

    /// Draw a glyph rotated around its ink center by `angle` radians
    /// (clockwise positive in screen coordinates).
    fn draw_glyph_at_angle(
        &mut self,
        glyph: &font::Glyph,
        center_x: f32,
        center_y: f32,
        color: u32,
        angle: f32,
    ) {
        let cos = angle.cos();
        let sin = angle.sin();
        let half_width = glyph.width as f32 / 2.0;
        let half_height = glyph.height as f32 / 2.0;
        for row in 0..glyph.height {
            for column in 0..glyph.width {
                let alpha = glyph.alpha[row * glyph.width + column] as u32;
                if alpha == 0 {
                    continue;
                }
                let dx = column as f32 - half_width + 0.5;
                let dy = row as f32 - half_height + 0.5;
                // Clockwise rotation in screen coordinates (y grows downward).
                let rotated_x = dx * cos - dy * sin;
                let rotated_y = dx * sin + dy * cos;
                let pixel_x = (center_x + rotated_x) as i32;
                let pixel_y = (center_y + rotated_y) as i32;
                if pixel_x < 0
                    || pixel_x >= SOURCE_WIDTH as i32
                    || pixel_y < 0
                    || pixel_y >= SOURCE_HEIGHT as i32
                {
                    continue;
                }
                let index = pixel_y as usize * SOURCE_WIDTH + pixel_x as usize;
                let background = self.pixels[index];
                self.pixels[index] = mix(color, background, alpha, 255 - alpha);
            }
        }
    }

    /// Draw text along a circular arc so the silk-screen curves like the
    /// reference device. Each character's ink center sits on the circle of
    /// `radius` around (center_x, center_y) and is rotated to follow the
    /// tangent. `top` selects the upper or lower arc; character tops face
    /// away from the circle on the top arc and toward it on the bottom arc,
    /// matching how the printed labels read.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn text_arc(
        &mut self,
        text: &str,
        center_x: usize,
        center_y: usize,
        radius: f32,
        size: u8,
        color: u32,
        top: bool,
    ) {
        let glyphs: Vec<&font::Glyph> = text
            .chars()
            .filter_map(|ch| font::glyph(ch, size))
            .collect();
        if glyphs.is_empty() {
            return;
        }
        let total: f32 = glyphs.iter().map(|glyph| glyph.advance as f32).sum();
        let mut pen = -total / 2.0;
        for glyph in glyphs {
            let offset = pen + glyph.advance as f32 / 2.0;
            // Angular position from the vertical, positive toward the right.
            let theta = offset / radius;
            let (sin, cos) = (theta.sin(), theta.cos());
            let (position_x, position_y, rotation) = if top {
                (
                    center_x as f32 + radius * sin,
                    center_y as f32 - radius * cos,
                    theta,
                )
            } else {
                (
                    center_x as f32 + radius * sin,
                    center_y as f32 + radius * cos,
                    -theta,
                )
            };
            self.draw_glyph_at_angle(glyph, position_x, position_y, color, rotation);
            pen += glyph.advance as f32;
        }
    }

    pub(super) fn resize(self, width: usize, height: usize) -> Vec<u32> {
        let mut raw = Vec::with_capacity(self.pixels.len() * 3);
        for color in self.pixels {
            raw.push(((color >> 16) & 0xFF) as u8);
            raw.push(((color >> 8) & 0xFF) as u8);
            raw.push((color & 0xFF) as u8);
        }
        let source: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_raw(SOURCE_WIDTH as u32, SOURCE_HEIGHT as u32, raw)
                .expect("code skin buffer dimensions must match");
        let resized =
            image::imageops::resize(&source, width as u32, height as u32, FilterType::Lanczos3);
        resized
            .pixels()
            .map(|pixel| {
                let [r, g, b] = pixel.0;
                ((r as u32) << 16) | ((g as u32) << 8) | b as u32
            })
            .collect()
    }
}

fn ink_top(text: &str, size: u8) -> Option<i32> {
    text.chars()
        .filter_map(|ch| font::glyph(ch, size))
        .map(|glyph| glyph.y_offset)
        .min()
}

fn ink_bottom(text: &str, size: u8) -> i32 {
    text.chars()
        .filter_map(|ch| font::glyph(ch, size))
        .map(|glyph| glyph.y_offset + glyph.height as i32)
        .max()
        .unwrap_or(0)
}

/// Shared scientific and navigation legends on the CC300 and CC360 decks.
fn cc_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, lavender: bool) {
    let (x, y) = (region.x + region.width / 2, region.y + region.height / 2);
    let (r, k) = (def.drow as usize, def.dcol as usize);
    let (ink, sub, cap, arrow) = if lavender {
        (0x121020, 0x18346A, 0x153B60, 0xC04D3C)
    } else {
        (0xFCFCF6, 0xFFF1AD, 0x19171F, 0x58CDC0)
    };
    let captions = [
        ["sin⁻¹", "cos⁻¹", "tan⁻¹", "hyp", "", "", "", "", "#", ""],
        ["10ˣ", "eˣ", "ʸ√x", "x²", "", "", "", "?", "*", ""],
        [")", "X!", "° ' \"", "", "", "", "", "", "", ""],
        ["", "SHIFT", "CAPS", "", "", "−", "", "", "", ""],
    ];
    let caption = match (r, k, lavender) {
        (1, 7, false) | (3, 2, false) => "",
        (1, 9, false) => "?",
        (2, 7, false) => "搜索",
        (3, 4, true) => "继续",
        _ => captions[r][k],
    };
    canvas.text_centered_bold(
        caption,
        x + if k < 4 && r < 3 { 15 } else { 0 },
        region.y - 13,
        if r == 3 && k < 3 { 20 } else { 16 },
        cap,
    );
    if (r, k) == (0, 9) {
        cc800::draw_handset(canvas, x + 14, region.y - 13);
    }
    if !lavender && k == 9 && (1..=2).contains(&r) {
        let ax = x - 20;
        let ay = region.y - 13;
        let dir = if r == 1 { -1 } else { 1 };
        canvas.line(ax, ay - 6, ax, ay + 6, 5, 0x643463);
        canvas.triangle(
            ax,
            if dir < 0 { ay - 4 } else { ay + 4 },
            6,
            (0, dir),
            0x643463,
        );
    }
    if r < 3 && k < 7 || r < 2 && k < 9 {
        let main = [b"QWERTYUIO", b"ASDFGHJKL", b"ZXCVBNM  "][r][k] as char;
        canvas.text_centered(&main.to_string(), x - 17, y, 32, ink);
        if !(4..7).contains(&k) {
            let small = [
                ["sin", "cos", "tan", "1/x", "", "", "", "%", "÷"],
                ["log", "ln", "xʸ", "√", "", "", "", "+/-", "×"],
                ["(", "π", "EXP", "C", "", "", "", "", ""],
            ][r][k];
            canvas.text_centered_bold(
                small,
                x + 15,
                y + 6,
                if small.len() > 2 { 16 } else { 20 },
                if main == 'V' {
                    if lavender {
                        0xC54548
                    } else {
                        0x22A989
                    }
                } else {
                    sub
                },
            );
        }
    }
    if (4..=6).contains(&k) && (r < 3 || k < 6) {
        let digit = if r == 3 {
            if k == 4 { "0" } else { "·" }.to_string()
        } else {
            (k + 3 - r * 3).to_string()
        };
        let (bg, fg) = if lavender {
            (0x1D5199, 0xFFFFFF)
        } else {
            (0xEED066, 0x342B23)
        };
        canvas.rounded_rect(
            Rect::centered(x + 16, y, 33, 44),
            if lavender { 9 } else { 4 },
            bg,
        );
        canvas.text_centered(&digit, x + 16, y, 28, fg);
    }
    match (r, k) {
        (0, 9) => {
            canvas.text_centered("P", x - 17, y, 32, ink);
            canvas.text_centered("MC", x + 15, y + 5, 16, sub);
        }
        (1, 9) => {
            if lavender {
                canvas.text_centered("输", x - 17, y - 10, 16, ink);
                canvas.text_centered("入", x - 17, y + 10, 16, ink);
            }
            canvas.text_centered("MR", x + if lavender { 14 } else { 0 }, y + 4, 20, sub);
        }
        (2, 7) if !lavender => canvas.text_centered("增值税", x, y, 20, ink),
        (2, 7) => {
            for dy in [0, 13] {
                canvas.triangle(x - 17, y + 5 - dy, 8, (0, -1), arrow);
            }
            canvas.text_centered("税", x + 12, y, 24, ink);
        }
        (2, 8) | (2, 9) | (3, 7..=9) => {
            if !lavender && (r, k) == (2, 9) {
                canvas.text_centered("输入", x, y - 10, 20, ink);
                canvas.text_centered("M−", x + 8, y + 12, 16, sub);
                return;
            }
            let (dir, label) = match (r, k) {
                (2, 8) => ((0, -1), "−"),
                (2, 9) => ((0, 1), "M−"),
                (3, 7) => ((-1, 0), ""),
                (3, 8) => ((0, 1), "+"),
                _ => ((1, 0), "M+"),
            };
            if k == 9 && r == 2 {
                canvas.triangle(x - 15, y - 8, 7, dir, arrow);
                canvas.triangle(x - 15, y + 6, 7, dir, arrow);
            } else {
                canvas.triangle(x - 15, y, 10, dir, arrow);
            }
            canvas.text_centered_bold(label, x + 14, y + 5, 16, sub);
        }
        (3, 0..=3) => {
            let label = ["求助", "中英数", "输入法", "跳出"][k];
            canvas.text_centered_bold(
                label,
                x,
                y - if k == 3 { 10 } else { 0 },
                20,
                if k != 0 {
                    ink
                } else if lavender {
                    0x9B262A
                } else {
                    arrow
                },
            );
            if k == 3 {
                canvas.text_centered_bold(
                    "AC",
                    x + 10,
                    y + 12,
                    16,
                    if lavender { 0xA03434 } else { arrow },
                );
            }
        }
        (3, 4) => {
            canvas.text_centered("符", x - 17, y - 10, 16, ink);
            canvas.text_centered("号", x - 17, y + 10, 16, ink);
        }
        (3, 5) => {
            if lavender {
                canvas.circle(x - 16, y + 7, 3, ink);
            }
            canvas.circle(x + 16, y, 3, if lavender { 0xFFFFFF } else { 0x332915 });
        }
        (3, 6) => {
            canvas.text_centered("空格", x, y - 9, 20, ink);
            canvas.text_centered("=", x + 8, y + 12, 20, sub);
        }
        _ => {}
    }
}

/// Scientific legends share a grid, but ink, shortcuts and shifted functions vary by generation.
fn nc_key(canvas: &mut Canvas, rect: Rect, model: MachineModel, def: &KeyDef) {
    let old = model == MachineModel::Nc1020;
    let dark = model == MachineModel::Nc3000;
    let (r, k) = (def.drow as usize - 2, def.dcol as usize);
    let (x, y) = (rect.x + rect.width / 2, rect.y + rect.height / 2);
    let ink = if dark { WHITE } else { 0x181719 };
    let sub = if dark {
        0xC0E7EB
    } else if old {
        0x0558BA
    } else {
        0x3326AA
    };
    let accent = if old { 0xC6202F } else { 0x292999 };
    let arrow = if dark {
        0xE3A7C6
    } else if old {
        0xC01A35
    } else {
        0xF47B28
    };
    let face = if (r, k) == (1, 9) {
        if old {
            0xF88832
        } else if dark {
            0xEEA9CB
        } else {
            0x70C2D4
        }
    } else if dark {
        0x515358
    } else {
        0xD9D8D7
    };
    let radius = if dark { 12 } else { 6 };
    canvas.rounded_rect(rect, radius, 0x18161A);
    let inset = if dark { 5 } else { 3 };
    let inside = Rect {
        x: rect.x + inset,
        y: rect.y + inset,
        width: rect.width - inset * 2,
        height: rect.height - 2 * inset - 1,
    };
    canvas.gradient_rounded_rect(
        inside,
        radius - 2,
        mix(face, WHITE, 8, 1),
        mix(face, 0, 12, 1),
    );
    let mut cap = match (r, k) {
        (0, 0) => "sin⁻¹",
        (0, 1) => "cos⁻¹",
        (0, 2) => "tan⁻¹",
        (0, 3) => "hyp",
        (0, 8) => "#",
        (1, 0) => "10ˣ",
        (1, 1) => "eˣ",
        (1, 2) => {
            if old || dark {
                "ʸ√x"
            } else {
                "√x"
            }
        }
        (1, 3) => "x²",
        (1, 7) => "?",
        (1, 8) => "*",
        (2, 0) => ")",
        (2, 1) => "X!",
        (2, 2) => "° ' \"",
        (3, 1) => "SHIFT",
        (3, 2) => {
            if old {
                "CAPS"
            } else {
                "反查 CAPS"
            }
        }
        (3, 4) if dark => "双解",
        (3, 4) if !old => "录音",
        (3, 5) if dark => "英解 −",
        (3, 5) => "−",
        (3, 6) if dark => "汉解",
        _ => "",
    };
    let cy = rect.y - 13;
    let cx = if r == 3 { x } else { x + 18 };
    if (r, k) == (0, 9) {
        if old {
            cap = "合";
        } else {
            cc800::draw_handset(canvas, cx, cy);
        }
    }
    canvas.text_centered_bold(
        cap,
        cx,
        cy,
        if r == 3 && k == 2 && !old { 16 } else { 20 },
        accent,
    );
    if (r, k) == (3, 6) {
        let dx = if dark { x + 28 } else { x };
        canvas.line(dx - 6, cy, dx - 1, cy + 6, 3, accent);
        canvas.line(dx - 1, cy + 6, dx + 8, cy - 7, 3, accent);
    }
    if (4..7).contains(&k) && (r < 3 || k < 6) {
        let digit = if r == 3 { 0 } else { k + 3 - 3 * r };
        let digit_ink = if dark && r < 3 { sub } else { WHITE };
        if !dark || (r, k) == (3, 5) {
            let bg = if dark {
                0x686A70
            } else if old {
                0x075FC7
            } else {
                0x4936CD
            };
            canvas.rounded_rect(
                Rect {
                    x,
                    y: inside.y,
                    width: inside.width / 2,
                    height: inside.height,
                },
                3,
                bg,
            );
        }
        if (r, k) == (3, 5) {
            canvas.circle(x - 17, y + 7, 4, 0x161616);
            canvas.circle(x + 17, y - 2, 4, WHITE);
        } else {
            canvas.text_centered(&digit.to_string(), x + 17, y, 32, digit_ink);
        }
        if r == 3 && k == 4 {
            let (a, b) = if dark { ("零", "点") } else { ("符", "号") };
            canvas.text_centered(a, x - 16, y - 10, 16, ink);
            canvas.text_centered(b, x - 16, y + 10, 16, ink);
        }
    }
    if r == 0 || r == 1 && k < 9 || r == 2 && k < 7 {
        let letter = [b"QWERTYUIOP", b"ASDFGHJKL ", b"ZXCVBNM   "][r][k] as char;
        canvas.text_centered(
            &letter.to_string(),
            x - 16,
            y - 1,
            if dark { 28 } else { 32 },
            ink,
        );
        let annotation = match (r, k) {
            (0, 0) => "sin",
            (0, 1) => "cos",
            (0, 2) => "tan",
            (0, 3) => "1/x",
            (0, 7) => "%",
            (0, 8) => "÷",
            (0, 9) => "MC",
            (1, 0) => "log",
            (1, 1) => "ln",
            (1, 2) => {
                if old || dark {
                    "xʸ"
                } else {
                    "x²"
                }
            }
            (1, 3) => "√",
            (1, 7) => {
                if old || dark {
                    "±"
                } else {
                    "x"
                }
            }
            (1, 8) => "×",
            (2, 0) => "(",
            (2, 1) => "π",
            (2, 2) => "EXP",
            (2, 3) => "C",
            _ => "",
        };
        let color = if (r, k) == (2, 3) {
            if dark {
                arrow
            } else {
                0xBF2028
            }
        } else if dark && k < 4 {
            WHITE
        } else {
            sub
        };
        canvas.text_centered(
            annotation,
            x + 15,
            y + 6,
            if annotation.len() >= 3 { 16 } else { 20 },
            color,
        );
    } else if (r, k) == (1, 9) {
        canvas.text_centered("输入", x - 6, y - 7, 20, 0x151218);
        canvas.text_centered_bold("MR", x + 11, y + 11, 16, 0x222252);
    } else if k >= 7 {
        let (direction, label) = match (r, k) {
            (2, 7) => ((0, -1), "税"),
            (2, 8) => ((0, -1), "−"),
            (2, 9) => ((0, 1), "M−"),
            (3, 7) => ((-1, 0), ""),
            (3, 8) => ((0, 1), "+"),
            _ => ((1, 0), "M+"),
        };
        if r == 2 && (k == 7 || k == 9 && !dark) {
            for dy in [0, 13] {
                canvas.triangle(x - 16, y + 6 - dy, 7, direction, arrow);
            }
        } else {
            canvas.triangle(x - 13, y - 4, 10, direction, arrow);
        }
        canvas.text_centered(
            label,
            x + 14,
            y + 4,
            if label == "税" { 22 } else { 20 },
            if label == "税" { ink } else { sub },
        );
    } else if r == 3 {
        match k {
            0 => canvas.text_centered(
                if dark {
                    "帮助"
                } else if old {
                    "求助"
                } else {
                    "变焦"
                },
                x,
                y,
                20,
                if dark { ink } else { arrow },
            ),
            1 => canvas.text_centered(if dark { "中英度" } else { "中英数" }, x, y, 20, ink),
            2 => canvas.text_centered("输入法", x, y, 20, ink),
            3 => {
                canvas.text_centered(if dark { "删除" } else { "跳出" }, x - 5, y - 8, 20, ink);
                canvas.text_centered(
                    "AC",
                    x + 14,
                    y + 11,
                    16,
                    if dark { arrow } else { 0xB11C33 },
                );
            }
            6 => {
                canvas.text_centered("空格", x, y - 8, 20, ink);
                canvas.text_centered("=", x + 10, y + 11, 24, sub);
            }
            _ => {}
        }
    }
}
