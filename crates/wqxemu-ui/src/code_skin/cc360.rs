//! CC360 code-drawn device skin (device-shell preview only).
//!
//! Cream clamshell: a ribbed grey lid under a blue-grey rim, a white
//! display panel with the weekday strip and four F-key captions, an orange
//! brand block, six yellow hotkeys and the blue F-key strip with the
//! network key on the lower deck, plus a 10x4 lavender keypad.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const LCD_BG: u32 = 0x8C9C89;
const PANEL: u32 = 0xEDEDEF;
const CONTAINER: u32 = 0xEFEBE3;
const SHELL_LIGHT: u32 = 0xF6F4F0;
const RIM_EDGE: u32 = 0x9E9A92;
const KEY_EDGE: u32 = 0x1A1121;
const KEY_FACE_TOP: u32 = 0xDED3E7;
const KEY_FACE_BOTTOM: u32 = 0xA9A1BD;
const KEY_INK: u32 = 0x0D0D18;
const KEY_ACCENT: u32 = 0x15367A;
const SUP_ACCENT: u32 = 0x1F4E9C;
const ORANGE: u32 = 0xE27127;
const TEAL: u32 = 0x1F6B72;
const INK: u32 = 0x2A2A28;
const HOT_EDGE: u32 = 0x241C2A;
const HOT_TOP: u32 = 0xFAF3A8;
const HOT_BOTTOM: u32 = 0xCFC27A;
const FKEY_EDGE: u32 = 0x171824;
const FKEY_TOP: u32 = 0xD9E3F6;
const FKEY_BOTTOM: u32 = 0x94A2C8;

/// Keypad column centres, keypad row centres and keycap size.
const COLUMNS: [usize; 10] = [85, 187, 288, 390, 491, 593, 695, 796, 898, 999];
const ROWS: [usize; 4] = [1057, 1149, 1241, 1332];
const KEY_WIDTH: usize = 79;
const KEY_HEIGHT: usize = 58;

/// Hotkey row: six yellow keys inside the upper capsule.
const HOTKEYS: [usize; 6] = [475, 576, 676, 777, 878, 978];
const HOTKEY_Y: usize = 822;
const HOTKEY_SIZE: usize = 83;
const HOTKEY_LABELS: [(&str, &str); 6] = [
    ("英汉", "应试"),
    ("汉语", "学习"),
    ("成语", "百科"),
    ("名片", "秘书"),
    ("计算", "换算"),
    ("时间", "其他"),
];

/// F-key strip: four blue keys and the round network key.
const FKEYS: [usize; 4] = [436, 540, 644, 748];
const FKEY_Y: usize = 940;
const FKEY_LABELS: [(&str, &str); 4] = [
    ("插入", "F1"),
    ("删除", "F2"),
    ("查找", "F3"),
    ("修改", "F4"),
];
const NETWORK: (usize, usize) = (855, 938);
const POWER: (usize, usize) = (374, 822);

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match def.drow {
        0..=3 => {
            let column = *COLUMNS.get(def.dcol as usize)?;
            Some(Rect::centered(
                column,
                ROWS[def.drow as usize],
                KEY_WIDTH,
                KEY_HEIGHT,
            ))
        }
        4 => {
            let column = *HOTKEYS.get(def.dcol as usize)?;
            Some(Rect::centered(column, HOTKEY_Y, HOTKEY_SIZE, HOTKEY_SIZE))
        }
        5 => match def.dcol {
            0..=3 => Some(Rect::centered(FKEYS[def.dcol as usize], FKEY_Y, 70, 62)),
            4 => Some(Rect::centered(NETWORK.0, NETWORK.1, 66, 66)),
            _ => None,
        },
        6 => match def.dcol {
            0 => Some(Rect::centered(POWER.0, POWER.1, 58, 58)),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas, screen);
    draw_lower_shell(canvas);
    draw_hinge(canvas);
    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn inset(rect: Rect, amount: usize) -> Rect {
    Rect {
        x: rect.x + amount,
        y: rect.y + amount,
        width: rect.width.saturating_sub(amount * 2),
        height: rect.height.saturating_sub(amount * 2),
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Blue-grey rim of the clamshell lid.
    canvas.gradient_rounded_rect(Rect::centered(544, 355, 1064, 690), 46, 0x8D9BBA, 0x6C7C96);
    // Specular highlight along the top rim.
    canvas.rounded_rect(Rect::centered(544, 18, 900, 5), 3, 0xAEBBD3);

    // Recessed ribbed plate.
    canvas.rounded_rect(Rect::centered(544, 366, 1026, 646), 34, 0x3E4757);
    canvas.rounded_rect(Rect::centered(544, 366, 1020, 640), 32, 0xC9C8C7);

    // Ribbed texture: fine horizontal ribs that undulate across the plate.
    for y in 46..686 {
        let phase = std::f64::consts::PI + 2.0 * std::f64::consts::PI * (y as f64) / 15.0;
        let level = (212.0 + 12.0 * phase.sin()).clamp(0.0, 255.0) as u32;
        canvas.rounded_rect(
            Rect {
                x: 36,
                y,
                width: 1016,
                height: 1,
            },
            0,
            (level << 16) | (level << 8) | level,
        );
    }

    // White display panel.
    canvas.rounded_rect(Rect::centered(549, 377, 914, 410), 16, PANEL);

    // Weekday strip above the LCD.
    for (text, x) in [
        ("日", 422),
        ("一", 468),
        ("二", 517),
        ("三", 565),
        ("四", 613),
        ("五", 661),
        ("六", 708),
    ] {
        canvas.text_centered(text, x, 208, 28, INK);
    }

    // F-key captions in the right margin of the panel.
    for (index, (caption, y)) in [("同义", 312), ("反义", 351), ("时态", 390), ("片语", 429)]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&format!("F{}", index + 1), 892, y, 24, INK);
        canvas.circle(916, y, 2, INK);
        canvas.text_centered(caption, 958, y, 28, INK);
    }

    // Key numbers printed under the LCD.
    for (index, x) in [343, 392, 442, 492, 542, 592, 641, 691, 741]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 545, 24, INK);
    }

    // Brand block: 文曲星 CC360 in orange.
    canvas.text_centered("文曲星", 235, 121, 52, ORANGE);
    canvas.text_centered("CC360", 372, 135, 36, ORANGE);

    // LCD bezel, screen and the shadow under the upper bezel.
    canvas.rounded_rect(
        Rect::centered(
            screen.x + screen.width / 2,
            screen.y + screen.height / 2,
            screen.width + 12,
            screen.height + 12,
        ),
        10,
        0x4C5747,
    );
    canvas.rounded_rect(screen, 7, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: screen.x + 8,
            y: screen.y + 3,
            width: screen.width - 16,
            height: 10,
        },
        5,
        mix(LCD_BG, 0x000000, 90, 10),
    );
}

fn draw_lower_shell(canvas: &mut Canvas) {
    canvas.gradient_rounded_rect(Rect::centered(545, 1091, 1074, 703), 44, 0xEDE9E3, 0xE7E3DC);
    // Specular highlight on the top edge of the deck.
    canvas.rounded_rect(Rect::centered(545, 748, 1040, 8), 4, SHELL_LIGHT);
    // Parting groove above the keypad.
    canvas.rounded_rect(Rect::centered(545, 998, 1034, 3), 1, 0xBAB6B0);

    // Address line.
    canvas.text_centered("www.ggv.com.cn", 160, 839, 24, TEAL);

    // Capsules that back the hotkey row and the F-key strip.
    capsule(canvas, Rect::centered(678, 824, 720, 116), 46);
    capsule(canvas, Rect::centered(643, 944, 499, 109), 54);

    // RESET pinhole and caption.
    canvas.circle(341, 922, 13, 0x4F4F63);
    canvas.text_centered("RESET", 341, 964, 24, TEAL);

    // Serial port opening.
    canvas.rounded_rect(Rect::centered(545, 1398, 72, 30), 8, 0x141414);
}

/// Hinge barrel between the lid and the lower deck: two blue knuckles and a
/// silver sleeve over the dark hinge pin.
fn draw_hinge(canvas: &mut Canvas) {
    canvas.gradient_rounded_rect(Rect::centered(615, 720, 600, 44), 12, 0xE4E4E9, 0xD0D0D5);
    canvas.rounded_rect(Rect::centered(615, 712, 560, 14), 7, 0xF5F5F8);

    canvas.gradient_rounded_rect(Rect::centered(241, 720, 153, 44), 10, 0x222C4A, 0x2A3350);
    canvas.rounded_rect(Rect::centered(241, 714, 146, 12), 5, 0x7585AD);

    canvas.gradient_rounded_rect(Rect::centered(927, 720, 30, 44), 8, 0x222C4A, 0x2A3350);

    canvas.gradient_rounded_rect(Rect::centered(93, 718, 143, 56), 22, 0x93A2C2, 0x5C6B8C);
    canvas.rounded_rect(Rect::centered(94, 718, 3, 50), 1, 0x44506E);
    canvas.gradient_rounded_rect(Rect::centered(1000, 718, 131, 56), 22, 0x93A2C2, 0x5C6B8C);
}

fn capsule(canvas: &mut Canvas, rect: Rect, radius: usize) {
    canvas.rounded_rect(
        Rect {
            x: rect.x - 3,
            y: rect.y - 3,
            width: rect.width + 6,
            height: rect.height + 6,
        },
        radius + 3,
        RIM_EDGE,
    );
    canvas.rounded_rect(rect, radius, CONTAINER);
    // Light lip along the lower edge of the capsule.
    canvas.rounded_rect(
        Rect {
            x: rect.x + 24,
            y: rect.y + rect.height - 3,
            width: rect.width - 48,
            height: 5,
        },
        2,
        0xFBF9F3,
    );
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match def.drow {
        6 => draw_power(canvas, region),
        4 => draw_hotkey(canvas, def.dcol, region),
        5 => {
            if def.dcol < 4 {
                draw_fkey(canvas, def.dcol, region);
            } else {
                draw_network(canvas, region);
            }
        }
        _ => draw_keypad(canvas, def, region),
    }
}

fn draw_power(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 31, 0xFBF9F5);
    canvas.circle(cx, cy, 28, 0x221B26);
    canvas.circle(cx, cy, 24, 0xE98C9A);
    canvas.circle(cx - 3, cy - 7, 15, 0xF6ACB6);
    canvas.text_centered("ON/OFF", cx, cy + 1, 16, 0x2A1B24);
}

fn draw_hotkey(canvas: &mut Canvas, col: u8, region: Rect) {
    canvas.rounded_rect(region, 28, HOT_EDGE);
    canvas.gradient_rounded_rect(inset(region, 5), 24, HOT_TOP, HOT_BOTTOM);
    let (top, bottom) = HOTKEY_LABELS[col as usize];
    let cx = region.x + region.width / 2;
    canvas.text_centered(top, cx, region.y + 22, 24, INK);
    canvas.text_centered(bottom, cx, region.y + 52, 24, INK);
}

fn draw_fkey(canvas: &mut Canvas, col: u8, region: Rect) {
    canvas.rounded_rect(region, 26, FKEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 5), 21, FKEY_TOP, FKEY_BOTTOM);
    let (caption, key) = FKEY_LABELS[col as usize];
    let cx = region.x + region.width / 2;
    canvas.text_centered(caption, cx, region.y + 20, 24, 0x0F1420);
    canvas.text_centered(key, cx, region.y + 45, 24, 0x1B3F8C);
}

fn draw_network(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 34, 0x1B1622);
    canvas.circle(cx, cy, 28, 0xE4D687);
    canvas.circle(cx - 2, cy - 8, 20, 0xF7F0AE);
    canvas.text_centered("网", cx, cy - 13, 24, INK);
    canvas.text_centered("络", cx, cy + 13, 24, INK);
}

fn draw_keypad(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 22, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 19, KEY_FACE_TOP, KEY_FACE_BOTTOM);
    draw_legend(canvas, def, region, cx, cy);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize) {
    match (def.drow, def.dcol) {
        (0, 0) => legend(canvas, cx, cy, "Q", Some("sin⁻¹"), Some("sin")),
        (0, 1) => legend(canvas, cx, cy, "W", Some("cos⁻¹"), Some("cos")),
        (0, 2) => legend(canvas, cx, cy, "E", Some("tan⁻¹"), Some("tan")),
        (0, 3) => legend(canvas, cx, cy, "R", Some("hyp"), Some("1/x")),
        (0, 4) => bubble(canvas, region, "T", "7"),
        (0, 5) => bubble(canvas, region, "Y", "8"),
        (0, 6) => bubble(canvas, region, "U", "9"),
        (0, 7) => legend(canvas, cx, cy, "I", Some("#"), Some("÷")),
        (0, 8) => legend(canvas, cx, cy, "O", None, Some("÷")),
        (0, 9) => legend(canvas, cx, cy, "P", None, Some("MC")),
        (1, 0) => legend(canvas, cx, cy, "A", Some("10ˣ"), Some("log")),
        (1, 1) => legend(canvas, cx, cy, "S", Some("eˣ"), Some("ln")),
        (1, 2) => legend(canvas, cx, cy, "D", Some("x²"), Some("√x")),
        (1, 3) => legend(canvas, cx, cy, "F", Some("1/X"), Some("√")),
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => legend(canvas, cx, cy, "K", Some("?"), Some("+")),
        (1, 8) => legend(canvas, cx, cy, "L", Some("*"), Some("×")),
        (1, 9) => canvas.text_centered("MR", cx, cy, 24, KEY_INK),
        (2, 0) => legend(canvas, cx, cy, "Z", Some("ʸ√x"), Some("xʸ")),
        (2, 1) => legend(canvas, cx, cy, "X", Some("X!"), Some("π")),
        (2, 2) => legend(canvas, cx, cy, "C", Some("° '\""), Some("EXP")),
        (2, 3) => legend(canvas, cx, cy, "V", None, Some("C")),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx, cy - 14, 12, (0, -1), 0xB4232C);
            canvas.text_centered("税", cx, cy + 10, 24, KEY_INK);
        }
        (2, 8) => {
            canvas.triangle(cx, cy - 14, 12, (0, -1), 0xB4232C);
            canvas.text_centered("−", cx, cy + 10, 24, KEY_INK);
        }
        (2, 9) => {
            canvas.triangle(cx, cy - 14, 12, (0, 1), 0x2A6E4A);
            canvas.text_centered("M-", cx, cy + 12, 20, KEY_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 24, KEY_INK),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 20, KEY_INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 20, KEY_INK),
        (3, 3) => canvas.text_centered("跳出", cx, cy, 24, KEY_INK),
        (3, 4) => canvas.text_centered("符号", cx, cy, 20, KEY_INK),
        (3, 5) => bubble(canvas, region, "", "0"),
        (3, 6) => canvas.text_centered("=", cx, cy, 24, KEY_INK),
        (3, 7) => canvas.text_centered("空格", cx, cy, 24, KEY_INK),
        (3, 8) => {
            canvas.triangle(cx, cy - 12, 12, (0, 1), 0x2A6E4A);
            canvas.text_centered("+", cx, cy + 14, 22, KEY_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 14, cy, 12, (1, 0), 0x2A6E4A);
            canvas.text_centered("M+", cx + 12, cy, 18, KEY_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 22, KEY_INK),
    }
}

fn legend(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    letter: &str,
    sup: Option<&str>,
    sub: Option<&str>,
) {
    if let Some(sup) = sup {
        canvas.text_centered(sup, cx, cy - 44, 16, SUP_ACCENT);
    }
    canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    if let Some(sub) = sub {
        canvas.text_centered(sub, cx + 14, cy + 4, 16, KEY_ACCENT);
    }
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    if !letter.is_empty() {
        canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    }
    let bx = cx + 15;
    canvas.gradient_rounded_rect(Rect::centered(bx, cy + 1, 29, 44), 14, 0x2C66B0, 0x1B4488);
    canvas.text_centered(digit, bx, cy + 1, 24, 0xFFFBCC);
}
