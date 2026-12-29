//! CC180 code-drawn device skin (device-shell preview only).
//!
//! Pale green clamshell: lid with the display panel, a cylindrical hinge,
//! then a light lower shell with four oval hotkeys and a 5-row keypad.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const PANEL: u32 = 0xDDDDE2;
const LCD_BG: u32 = 0x8E9E8A;
const KEY_FACE: u32 = 0xF1F0EC;
const KEY_EDGE: u32 = 0x2B2C30;
const INK: u32 = 0x24262A;
const GOLD_TOP: u32 = 0xD8B878;
const GOLD_BOTTOM: u32 = 0xB08A48;

/// drow, dcol, centre x, centre y, width, height (source canvas pixels).
const KEYS: &[(u8, u8, usize, usize, usize, usize)] = &[
    (0, 0, 102, 1045, 76, 62),
    (0, 1, 200, 1045, 76, 62),
    (0, 2, 298, 1045, 76, 62),
    (0, 3, 396, 1045, 76, 62),
    (0, 4, 494, 1045, 76, 62),
    (0, 5, 592, 1045, 76, 62),
    (0, 6, 690, 1045, 76, 62),
    (0, 7, 788, 1045, 76, 62),
    (0, 8, 886, 1045, 76, 62),
    (0, 9, 984, 1045, 76, 62),
    (1, 0, 102, 1137, 76, 62),
    (1, 1, 200, 1137, 76, 62),
    (1, 2, 298, 1137, 76, 62),
    (1, 3, 396, 1137, 76, 62),
    (1, 4, 494, 1137, 76, 62),
    (1, 5, 592, 1137, 76, 62),
    (1, 6, 690, 1137, 76, 62),
    (1, 7, 788, 1137, 76, 62),
    (1, 8, 886, 1137, 76, 62),
    (1, 9, 984, 1137, 76, 62),
    (2, 0, 102, 1230, 76, 62),
    (2, 1, 200, 1230, 76, 62),
    (2, 2, 298, 1230, 76, 62),
    (2, 3, 396, 1230, 76, 62),
    (2, 4, 494, 1230, 76, 62),
    (2, 5, 592, 1230, 76, 62),
    (2, 6, 690, 1230, 76, 62),
    (2, 7, 852, 1230, 64, 62),
    (2, 8, 988, 1230, 76, 62),
    (3, 0, 204, 1323, 76, 62),
    (3, 1, 302, 1323, 76, 62),
    (3, 2, 400, 1323, 76, 62),
    (3, 3, 498, 1323, 76, 62),
    (3, 4, 596, 1323, 76, 62),
    (3, 5, 694, 1323, 76, 62),
    (4, 0, 760, 1276, 64, 56),
    (4, 1, 910, 1276, 64, 56),
    (4, 2, 852, 1323, 64, 62),
];
pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    KEYS.iter()
        .find(|key| key.0 == def.drow && key.1 == def.dcol)
        .map(|key| Rect::centered(key.2, key.3, key.4, key.5))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas, screen);
    draw_lower_shell(canvas);
    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Pale green lid with its cream inner face.
    canvas.gradient_rounded_rect(Rect::centered(541, 355, 1024, 690), 44, 0xE4EAB8, 0xCBD28E);
    canvas.gradient_rounded_rect(Rect::centered(541, 357, 1006, 664), 40, 0xECECDF, 0xE6E5D4);

    canvas.text_centered("文曲星", 322, 165, 52, 0x1E4A5E);
    canvas.text_centered("CC-180", 505, 170, 24, INK);
    canvas.text_centered("www.ggv.com.cn", 812, 165, 24, INK);

    // Display panel with the weekday strip and the LCD glass.
    canvas.rounded_rect(Rect::centered(540, 391, 830, 356), 30, PANEL);
    canvas.text_centered("日 一 二 三 四 五 六", 592, 247, 22, INK);
    canvas.rounded_rect(
        Rect {
            x: screen.x - 6,
            y: screen.y - 6,
            width: screen.width + 12,
            height: screen.height + 12,
        },
        14,
        0x5E6B58,
    );
    canvas.rounded_rect(screen, 8, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: screen.x + 8,
            y: screen.y + 2,
            width: screen.width - 16,
            height: 6,
        },
        3,
        mix(LCD_BG, 0x000000, 5, 1),
    );
    for (index, x) in [372, 463, 554, 645, 736].into_iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), x, 530, 22, INK);
    }
    canvas.text_centered("扩", 872, 356, 24, INK);
    canvas.text_centered("展", 872, 418, 24, INK);
    canvas.line(905, 300, 905, 480, 3, 0x9A9A9E);

    // Hinge: pale green bar with a light cylinder between the caps.
    canvas.gradient_rounded_rect(Rect::centered(541, 736, 1024, 66), 32, 0xE0E6AC, 0xC2C87E);
    canvas.gradient_rounded_rect(Rect::centered(636, 736, 470, 60), 28, 0xF4F4F0, 0xC8C8C4);
    canvas.rounded_rect(Rect::centered(541, 712, 900, 5), 2, 0xB8B49A);
}

fn draw_lower_shell(canvas: &mut Canvas) {
    canvas.gradient_rounded_rect(Rect::centered(541, 1105, 1024, 670), 32, 0xE9E8EC, 0xDCDBE0);
    // Hotkey panel.
    canvas.rounded_rect(Rect::centered(636, 852, 500, 128), 60, 0xF4F1EA);
    canvas.text_centered("RESET", 300, 858, 20, INK);
    canvas.circle(405, 854, 12, 0x4A4A50);

    let hotkeys = [
        ("汉英", "英汉"),
        ("练习", "名片"),
        ("换算", "计算"),
        ("其它", "时间"),
    ];
    for (index, (top, bottom)) in hotkeys.iter().enumerate() {
        let center = Rect::centered([483, 590, 698, 805][index], 853, 68, 94);
        canvas.gradient_rounded_rect(center, 34, GOLD_TOP, GOLD_BOTTOM);
        canvas.text_centered(top, center.x + 34, center.y + 26, 22, INK);
        canvas.text_centered(bottom, center.x + 34, center.y + 66, 22, INK);
    }
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let legend = (def.drow, def.dcol);
    // Faces.
    match legend {
        (3, 0) => {
            canvas.rounded_rect(region, 30, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 2,
                    y: region.y + 2,
                    width: region.width - 4,
                    height: region.height - 5,
                },
                28,
                0xE8A2AE,
                0xC8687A,
            );
        }
        (2, 7) | (4, 0) | (4, 1) | (4, 2) => {
            canvas.rounded_rect(region, 18, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 2,
                    y: region.y + 2,
                    width: region.width - 4,
                    height: region.height - 5,
                },
                16,
                0xE2D8F0,
                0xB9A6D6,
            );
        }
        (2, 8) => {
            canvas.rounded_rect(region, 14, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 2,
                    y: region.y + 2,
                    width: region.width - 4,
                    height: region.height - 5,
                },
                12,
                GOLD_TOP,
                GOLD_BOTTOM,
            );
        }
        _ => {
            canvas.rounded_rect(region, 20, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 2,
                    y: region.y + 2,
                    width: region.width - 4,
                    height: region.height - 5,
                },
                18,
                KEY_FACE,
                0xDDDCD6,
            );
        }
    }
    draw_legend(canvas, def, region);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match (def.drow, def.dcol) {
        (0, 0) => letter_key(canvas, region, "Q", Some("sin⁻¹"), Some("sin"), None),
        (0, 1) => letter_key(canvas, region, "W", Some("cos⁻¹"), Some("cos"), None),
        (0, 2) => letter_key(canvas, region, "E", Some("tan⁻¹"), Some("tan"), None),
        (0, 3) => letter_key(canvas, region, "R", Some("hyp"), Some("%"), None),
        (0, 4) => letter_key(canvas, region, "T", None, None, Some("7")),
        (0, 5) => letter_key(canvas, region, "Y", None, None, Some("8")),
        (0, 6) => letter_key(canvas, region, "U", None, None, Some("9")),
        (0, 7) => letter_key(canvas, region, "I", Some("−"), Some("−"), None),
        (0, 8) => letter_key(canvas, region, "O", Some("#"), Some("÷"), None),
        (0, 9) => letter_key(canvas, region, "P", None, None, None),
        (1, 0) => letter_key(canvas, region, "A", Some("10ˣ"), Some("log"), None),
        (1, 1) => letter_key(canvas, region, "S", Some("eˣ"), Some("ln"), None),
        (1, 2) => letter_key(canvas, region, "D", Some("x²"), Some("√x"), None),
        (1, 3) => letter_key(canvas, region, "F", Some("1/X"), Some("+/−"), None),
        (1, 4) => letter_key(canvas, region, "G", None, None, Some("4")),
        (1, 5) => letter_key(canvas, region, "H", None, None, Some("5")),
        (1, 6) => letter_key(canvas, region, "J", None, None, Some("6")),
        (1, 7) => letter_key(canvas, region, "K", Some("?"), Some("+"), None),
        (1, 8) => letter_key(canvas, region, "L", Some("*"), Some("×"), None),
        (1, 9) => canvas.text_centered("求助", cx, cy, 24, INK),
        (2, 0) => letter_key(canvas, region, "Z", Some("ʸ√x"), Some("xʸ"), None),
        (2, 1) => letter_key(canvas, region, "X", Some("X!"), Some("π"), None),
        (2, 2) => letter_key(canvas, region, "C", Some("° ' \""), Some("EXP"), None),
        (2, 3) => letter_key(canvas, region, "V", None, Some("C"), None),
        (2, 4) => letter_key(canvas, region, "B", None, None, Some("1")),
        (2, 5) => letter_key(canvas, region, "N", None, None, Some("2")),
        (2, 6) => letter_key(canvas, region, "M", None, None, Some("3")),
        (2, 7) => canvas.text_centered("M-", cx, cy, 20, 0x6A4E9A),
        (2, 8) => canvas.text_centered("输入", cx, cy, 24, INK),
        (3, 0) => {
            canvas.text_centered("ON/", cx, cy - 16, 20, INK);
            canvas.text_centered("OFF", cx, cy + 18, 20, INK);
        }
        (3, 1) => canvas.text_centered("中英数", cx, cy, 22, INK),
        (3, 2) => {
            canvas.text_centered("跳出", cx, cy - 14, 22, INK);
            canvas.text_centered("AC", cx, cy + 20, 18, 0xB03040);
        }
        (3, 3) => {
            canvas.text_centered("符号", cx - 4, cy, 20, INK);
            canvas.circle(cx + 20, cy + 6, 14, 0x9A8AC0);
            canvas.text_centered("0", cx + 20, cy + 6, 20, 0xFFFFFF);
        }
        (3, 4) => canvas.text_centered("扩展", cx, cy, 22, INK),
        (3, 5) => {
            canvas.text_centered("空格", cx, cy - 14, 22, INK);
            canvas.text_centered("=", cx, cy + 20, 20, INK);
        }
        (4, 0) => canvas.text_centered("MR", cx, cy, 20, 0x6A4E9A),
        (4, 1) => canvas.text_centered("MC", cx, cy, 20, 0x6A4E9A),
        (4, 2) => canvas.text_centered("M+", cx, cy, 20, 0x6A4E9A),
        _ => {}
    }
}

/// Standard CC180 key: face letter on the left, optional red superscript
/// above and blue sub-label at the lower right, plus a purple number bubble.
fn letter_key(
    canvas: &mut Canvas,
    region: Rect,
    letter: &str,
    sup: Option<&str>,
    sub: Option<&str>,
    bubble: Option<&str>,
) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    if let Some(sup) = sup {
        canvas.text_centered(sup, cx + 4, region.y - 14, 20, 0x2A4E9A);
    }
    canvas.text_centered(letter, region.x + region.width * 30 / 100, cy, 28, INK);
    if let Some(sub) = sub {
        canvas.text_centered(
            sub,
            region.x + region.width * 74 / 100,
            region.y + region.height * 66 / 100,
            16,
            0x2A4E9A,
        );
    }
    if let Some(bubble) = bubble {
        let bx = region.x + region.width * 66 / 100;
        let by = region.y + region.height * 58 / 100;
        canvas.circle(bx, by, 20, 0xA894CC);
        canvas.text_centered(bubble, bx, by, 24, 0xFFFFFF);
    }
}
