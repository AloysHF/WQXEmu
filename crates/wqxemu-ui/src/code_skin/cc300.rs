//! CC300 code-drawn device skin (device-shell preview only).
//!
//! Periwinkle clamshell: cream display panel with four F-keys beside the
//! LCD, a dark hinge, six pink hotkeys, four F-keys and a 10x4 keypad.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const LCD_BG: u32 = 0x8E9E8A;
const PANEL: u32 = 0xE1D9D4;
const KEY_FACE: u32 = 0x7C7C76;
const KEY_EDGE: u32 = 0x2A2A30;
const INK: u32 = 0x22242A;
const KEY_TEXT: u32 = 0xF2F2EE;
const KEY_SUB: u32 = 0x9CC0E8;
const PINK_TOP: u32 = 0xEE9AA6;
const PINK_BOTTOM: u32 = 0xD06A78;
const BLUE_TOP: u32 = 0x8C96BB;
const BLUE_BOTTOM: u32 = 0x6A78A4;

/// drow, dcol, centre x, centre y, width, height (source canvas pixels).
const KEYS: &[(u8, u8, usize, usize, usize, usize)] = &[
    // Row 0: Q W E R T Y U I O P
    (0, 0, 89, 1018, 80, 65),
    (0, 1, 190, 1018, 80, 65),
    (0, 2, 291, 1018, 80, 65),
    (0, 3, 392, 1018, 80, 65),
    (0, 4, 493, 1018, 80, 65),
    (0, 5, 594, 1018, 80, 65),
    (0, 6, 695, 1018, 80, 65),
    (0, 7, 796, 1018, 80, 65),
    (0, 8, 897, 1018, 80, 65),
    (0, 9, 998, 1018, 80, 65),
    // Row 1: A S D F G H J K L MR
    (1, 0, 89, 1113, 80, 65),
    (1, 1, 190, 1113, 80, 65),
    (1, 2, 291, 1113, 80, 65),
    (1, 3, 392, 1113, 80, 65),
    (1, 4, 493, 1113, 80, 65),
    (1, 5, 594, 1113, 80, 65),
    (1, 6, 695, 1113, 80, 65),
    (1, 7, 796, 1113, 80, 65),
    (1, 8, 897, 1113, 80, 65),
    (1, 9, 998, 1113, 80, 65),
    // Row 2: Z X C V B N M, 增值税, 输入
    (2, 0, 89, 1207, 80, 65),
    (2, 1, 190, 1207, 80, 65),
    (2, 2, 291, 1207, 80, 65),
    (2, 3, 392, 1207, 80, 65),
    (2, 4, 493, 1207, 80, 65),
    (2, 5, 594, 1207, 80, 65),
    (2, 6, 695, 1207, 80, 65),
    (2, 7, 796, 1207, 80, 65),
    (2, 8, 897, 1207, 80, 65),
    (2, 9, 998, 1207, 80, 65),
    // Row 3: 求助 中英数 输入法 跳出 符号 0 … 空格
    (3, 0, 89, 1302, 80, 65),
    (3, 1, 190, 1302, 80, 65),
    (3, 2, 291, 1302, 80, 65),
    (3, 3, 392, 1302, 80, 65),
    (3, 4, 493, 1302, 80, 65),
    (3, 5, 594, 1302, 80, 65),
    (3, 6, 695, 1302, 80, 65),
    (3, 7, 796, 1302, 80, 65),
    (3, 8, 897, 1302, 80, 65),
    (3, 9, 998, 1302, 80, 65),
    // Row 4: six pink hotkeys.
    (4, 0, 192, 852, 118, 51),
    (4, 1, 333, 852, 118, 51),
    (4, 2, 475, 852, 118, 51),
    (4, 3, 616, 852, 118, 51),
    (4, 4, 757, 852, 118, 51),
    (4, 5, 898, 852, 118, 51),
    // Row 5: four F-keys and the power key.
    (5, 0, 326, 938, 88, 48),
    (5, 1, 463, 938, 88, 48),
    (5, 2, 601, 938, 88, 48),
    (5, 3, 739, 938, 88, 48),
    (5, 4, 898, 938, 52, 52),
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
    canvas.gradient_rounded_rect(Rect::centered(543, 379, 1056, 654), 40, 0x86A2DC, 0x90A9D6);
    canvas.gradient_rounded_rect(Rect::centered(543, 382, 1036, 620), 34, 0x8CA6DA, 0x94ACD6);

    // Cream display panel.
    canvas.rounded_rect(Rect::centered(481, 288, 818, 346), 26, PANEL);
    canvas.text_centered("日 一 二 三 四 五 六", 540, 147, 22, INK);
    canvas.rounded_rect(
        Rect {
            x: screen.x - 5,
            y: screen.y - 5,
            width: screen.width + 10,
            height: screen.height + 10,
        },
        12,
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
    for (index, x) in [209, 291, 372, 454, 536, 617, 699].into_iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), x, 434, 22, INK);
    }

    // Function key column printed beside the LCD.
    for (index, (label, y)) in [("同义", 230), ("反义", 270), ("时态", 310), ("片语", 350)]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(label, 742, y, 24, INK);
        canvas.circle(822, y, 22, 0x1E2024);
        canvas.text_centered(&format!("F{}", index + 1), 822, y, 20, 0xF0F0F0);
    }

    // Faint alphabet watermark printed across the lower lid.
    for (index, line) in ["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(line, 360, 594 + index * 40, 34, 0xA9BFE6);
    }
    // Top clip.
    canvas.rounded_rect(Rect::centered(543, 40, 70, 44), 10, 0x3A4E8A);

    // Brand block under the panel.
    canvas.text_centered("文曲星", 690, 584, 52, 0x1B2E86);
    canvas.text_centered("GLOBAL VIEW", 690, 632, 20, 0x1B2E86);
    canvas.text_centered("CC300", 917, 592, 50, 0x1B2E86);

    // Hinge: dark barrel with silver end cylinders.
    canvas.gradient_rounded_rect(Rect::centered(543, 729, 1056, 48), 24, 0x24272E, 0x121419);
    canvas.gradient_rounded_rect(Rect::centered(154, 729, 86, 46), 22, 0xF2F3F5, 0xB8BCC4);
    canvas.gradient_rounded_rect(Rect::centered(925, 729, 86, 46), 22, 0xF2F3F5, 0xB8BCC4);
}

fn draw_lower_shell(canvas: &mut Canvas) {
    canvas.gradient_rounded_rect(Rect::centered(543, 1105, 1056, 668), 32, 0xBEBEC1, 0xCBCBCD);
    // Hotkey captions.
    for (index, label) in ["汉英", "记事", "换算", "测验", "游戏", "其他"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(label, [192, 333, 475, 616, 757, 898][index], 791, 22, INK);
    }
    // F-key captions.
    for (index, label) in ["插入", "删除", "查找", "修改"].into_iter().enumerate() {
        canvas.text_centered(label, [326, 463, 601, 739][index], 900, 20, INK);
    }
    canvas.text_centered("RESET", 130, 938, 18, INK);
    canvas.circle(208, 938, 11, 0x50525A);
    canvas.text_centered("ON/OFF", 972, 938, 18, INK);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match (def.drow, def.dcol) {
        (4, _) => {
            canvas.gradient_rounded_rect(region, 26, PINK_TOP, PINK_BOTTOM);
            let label = ["英汉", "名片", "计算", "提醒", "资料", "时间"][def.dcol as usize];
            canvas.text_centered(
                label,
                region.x + region.width / 2,
                region.y + region.height / 2,
                24,
                0xFFF4F6,
            );
        }
        (5, col @ 0..=3) => {
            canvas.gradient_rounded_rect(region, 24, BLUE_TOP, BLUE_BOTTOM);
            canvas.text_centered(
                &format!("F{}", col + 1),
                region.x + region.width / 2,
                region.y + region.height / 2,
                24,
                0xF2F6FF,
            );
        }
        (5, _) => {
            canvas.gradient_rounded_rect(region, 26, PINK_TOP, PINK_BOTTOM);
        }
        _ => {
            canvas.rounded_rect(region, 18, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 2,
                    y: region.y + 2,
                    width: region.width - 4,
                    height: region.height - 5,
                },
                16,
                KEY_FACE,
                0x6A6A64,
            );
            draw_legend(canvas, def, region);
        }
    }
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    let left = region.x + region.width * 32 / 100;
    let sup_y = region.y - 12;
    match (def.drow, def.dcol) {
        (0, 0) => legend(canvas, region, "Q", Some("sin⁻¹"), Some("sin"), None),
        (0, 1) => legend(canvas, region, "W", Some("cos⁻¹"), Some("cos"), None),
        (0, 2) => legend(canvas, region, "E", Some("tan⁻¹"), Some("tan"), None),
        (0, 3) => legend(canvas, region, "R", Some("hyp"), Some("1/x"), None),
        (0, 4) => bubble(canvas, region, "T", "7"),
        (0, 5) => bubble(canvas, region, "Y", "8"),
        (0, 6) => bubble(canvas, region, "U", "9"),
        (0, 7) => legend(canvas, region, "I", Some("#"), Some("÷"), None),
        (0, 8) => legend(canvas, region, "O", None, Some("÷"), None),
        (0, 9) => legend(canvas, region, "P", None, Some("MC"), None),
        (1, 0) => legend(canvas, region, "A", Some("10ˣ"), Some("log"), None),
        (1, 1) => legend(canvas, region, "S", Some("eˣ"), Some("ln"), None),
        (1, 2) => legend(canvas, region, "D", Some("x²"), Some("√x"), None),
        (1, 3) => legend(canvas, region, "F", Some("1/X"), Some("√"), None),
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => legend(canvas, region, "K", Some("?"), Some("+"), None),
        (1, 8) => legend(canvas, region, "L", Some("*"), Some("×"), None),
        (1, 9) => canvas.text_centered("MR", cx, cy, 20, INK),
        (2, 0) => legend(canvas, region, "Z", Some("ʸ√x"), Some("xʸ"), None),
        (2, 1) => legend(canvas, region, "X", Some("X!"), Some("π"), None),
        (2, 2) => legend(canvas, region, "C", Some("° ' \""), Some("EXP"), None),
        (2, 3) => legend(canvas, region, "V", None, Some("C"), None),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.text_centered("搜索", cx, cy - 14, 18, KEY_TEXT);
            canvas.text_centered("增值税", cx, cy + 14, 18, KEY_TEXT);
        }
        (2, 8) => {
            canvas.text_centered("输入", cx, cy - 12, 20, KEY_TEXT);
            canvas.text_centered("M+", cx, cy + 18, 18, KEY_SUB);
        }
        (2, 9) => {
            canvas.text_centered("M+", cx, cy, 20, KEY_SUB);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 22, 0x2A6E4A),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 20, INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 20, INK),
        (3, 3) => canvas.text_centered("跳出", cx, cy, 20, 0x2A6E4A),
        (3, 4) => canvas.text_centered("符号", cx, cy, 20, INK),
        (3, 5) => bubble(canvas, region, "0", "0"),
        (3, 6) => canvas.text_centered("=", cx, cy, 20, INK),
        (3, 7) => canvas.text_centered("空格", cx, cy, 20, INK),
        (3, 8) => canvas.triangle(cx, cy, 14, (1, 0), 0x2A6E4A),
        (3, 9) => {
            canvas.text_centered("M+", cx, cy, 18, 0x8AE0A8);
        }
        _ => {
            canvas.text_centered(def.label, cx, cy, 22, KEY_TEXT);
        }
    }
    let _ = (left, sup_y);
}

fn legend(
    canvas: &mut Canvas,
    region: Rect,
    letter: &str,
    sup: Option<&str>,
    sub: Option<&str>,
    _extra: Option<&str>,
) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    if let Some(sup) = sup {
        canvas.text_centered(sup, cx + 2, region.y - 12, 18, KEY_SUB);
    }
    canvas.text_centered(letter, region.x + region.width * 30 / 100, cy, 28, KEY_TEXT);
    if let Some(sub) = sub {
        canvas.text_centered(
            sub,
            region.x + region.width * 74 / 100,
            region.y + region.height * 68 / 100,
            16,
            KEY_SUB,
        );
    }
}

/// Letter key with a purple number bubble on the right.
fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, region.x + region.width * 30 / 100, cy, 28, KEY_TEXT);
    let bx = region.x + region.width * 68 / 100;
    canvas.circle(bx, cy + 2, 19, 0xE0C562);
    canvas.text_centered(digit, bx, cy + 2, 22, 0x2A2A30);
}
