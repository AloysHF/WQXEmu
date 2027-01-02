//! NC360 code-drawn device skin (device-shell preview only).
//!
//! Silver clamshell: a grey bezel plate holding the green LCD with its
//! weekday strip, the four white F-key tabs and the number ruler, the blue
//! brand block, a twin-knuckle hinge, six green hotkeys over a bright tray,
//! one row of round function buttons and a 10x4 brown keypad.

use super::{mix, WHITE};
use wqxemu_core::KeyDef;

use super::{Canvas, Rect};

const SILVER_TOP: u32 = 0xEDEEF1;
const SILVER_BOTTOM: u32 = 0xD3D4DA;
const DECK_TOP: u32 = 0xC5C5C9;
const DECK_BOTTOM: u32 = 0xACADB1;
const INK: u32 = 0x2E2E2B;
const BRAND_BLUE: u32 = 0x1B3C8C;
const KEY_EDGE: u32 = 0x1F1615;
const KEY_TOP: u32 = 0x988880;
const KEY_BOTTOM: u32 = 0x534243;
const KEY_INK: u32 = 0xF1E9E0;
const KEY_SUP: u32 = 0x241C1E;
const KEY_SUB: u32 = 0xEFE29B;
const HOT_EDGE: u32 = 0x26221A;
const HOT_TOP: u32 = 0xBFD48D;
const HOT_BOTTOM: u32 = 0x799852;
const HOT_INK: u32 = 0xF3F7E4;

/// Keypad column centres, row centres, row heights and keycap width.
const COLUMNS: [usize; 10] = [96, 196, 295, 394, 494, 594, 693, 793, 892, 992];
const ROWS: [usize; 4] = [1025, 1115, 1206, 1297];
const ROW_HEIGHT: [usize; 4] = [63, 65, 65, 65];
const KEY_WIDTH: usize = 78;

/// Hotkey row: six green keys.
const HOTKEYS: [usize; 6] = [184, 328, 470, 613, 756, 900];
const HOTKEY_Y: usize = 846;
const HOTKEY_WIDTH: usize = 94;
const HOTKEY_HEIGHT: usize = 52;
const HOTKEY_LABELS: [(&str, &str); 6] = [
    ("通讯", "名片"),
    ("汉英", "英汉"),
    ("换算", "计算"),
    ("游戏", "提醒"),
    ("资料", "记事"),
    ("其他", "时间"),
];

/// Round function buttons under the hotkey row.
const FKEYS: [usize; 4] = [427, 536, 644, 752];
const FKEY_Y: usize = 939;
const FKEY_LABELS: [(&str, &str); 4] = [
    ("插入", "F1"),
    ("删除", "F2"),
    ("查找", "F3"),
    ("修改", "F4"),
];
const NETWORK: (usize, usize) = (290, 937);
const POWER: (usize, usize) = (898, 935);
const RESET: (usize, usize) = (95, 935);

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match def.drow {
        0..=3 => {
            let column = *COLUMNS.get(def.dcol as usize)?;
            let row = def.drow as usize;
            Some(Rect::centered(
                column,
                ROWS[row],
                KEY_WIDTH,
                ROW_HEIGHT[row],
            ))
        }
        4 => {
            let column = *HOTKEYS.get(def.dcol as usize)?;
            Some(Rect::centered(
                column,
                HOTKEY_Y,
                HOTKEY_WIDTH,
                HOTKEY_HEIGHT,
            ))
        }
        5 => match def.dcol {
            0..=3 => Some(Rect::centered(FKEYS[def.dcol as usize], FKEY_Y, 52, 52)),
            4 => Some(Rect::centered(NETWORK.0, NETWORK.1, 52, 52)),
            _ => None,
        },
        6 => match def.dcol {
            0 => Some(Rect::centered(POWER.0, POWER.1, 52, 52)),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas, screen);
    draw_hinge(canvas);
    draw_deck(canvas);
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

/// Brightness of the grey bezel plate at row `y`: a soft highlight band
/// around the LCD that falls off to a darker chin under the screen.
fn plate_level(y: usize) -> u32 {
    let y = y as f64;
    let v = 174.0 - (y - 96.0) * 0.087;
    v.clamp(120.0, 250.0) as u32
}

fn grey(level: u32) -> u32 {
    (level << 16) | (level << 8) | (level + 2).min(255)
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Dark chamfered rim of the lid.
    canvas.gradient_rounded_rect(Rect::centered(543, 375, 1080, 657), 58, 0xA19992, 0x625F61);
    // Brushed silver face.
    canvas.gradient_rounded_rect(
        Rect::centered(541, 382, 1042, 628),
        44,
        SILVER_TOP,
        SILVER_BOTTOM,
    );
    // Latch at the top edge of the lid.
    canvas.rounded_rect(Rect::centered(545, 68, 62, 31), 6, 0x2E2C2A);
    // Dark side band on the right edge of the lid.
    canvas.rounded_rect(
        Rect {
            x: 1062,
            y: 436,
            width: 22,
            height: 112,
        },
        4,
        0x3B3B3D,
    );

    // Grey bezel plate: rounded top corners plus the shallow arc that
    // forms its chin.
    for y in 96..478 {
        let (mut x0, mut x1) = (53usize, 975usize);
        if y < 118 {
            let dy = (118 - y) as f64;
            let cut = 22.0 - (22.0f64 * 22.0 - dy * dy).max(0.0).sqrt();
            x0 += cut as usize;
            x1 -= cut as usize;
        }
        canvas.rounded_rect(
            Rect {
                x: x0,
                y,
                width: x1 - x0,
                height: 1,
            },
            0,
            grey(plate_level(y)),
        );
    }
    for y in 478..=505 {
        let half = 460.0 * (((505 - y) as f64) / 27.0).max(0.0).sqrt();
        let x0 = 514usize.saturating_sub(half as usize);
        let x1 = (514 + half as usize).min(975);
        if x1 > x0 {
            canvas.rounded_rect(
                Rect {
                    x: x0,
                    y,
                    width: x1 - x0,
                    height: 1,
                },
                0,
                grey(plate_level(y)),
            );
        }
    }

    // LCD: dark bezel then the green glass.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 6,
            y: screen.y - 9,
            width: screen.width + 12,
            height: screen.height + 15,
        },
        8,
        0x727773,
    );
    super::nc_glass(canvas, screen, 0xB1C2B3, 0xABBEAB);

    // Weekday strip above the screen.
    for (text, x) in [
        ("日", 400),
        ("一", 439),
        ("二", 479),
        ("三", 519),
        ("四", 559),
        ("五", 599),
        ("六", 638),
    ] {
        canvas.text_centered(text, x, 105, 20, INK);
    }

    // Four white F-key tabs beside the screen.
    for (index, y) in [180usize, 219, 258, 297].into_iter().enumerate() {
        canvas.rounded_rect(Rect::centered(800, y, 86, 25), 9, 0xC9D4D6);
        canvas.triangle(758, y, 12, (-1, 0), 0xC9D4D6);
        canvas.text_centered(&format!("F{}", index + 1), 739, y, 20, INK);
        canvas.text_centered(["同义", "反义", "时态", "片语"][index], 801, y, 22, INK);
    }

    // Bright ruler under the screen with the 1-7 number strip.
    for y in 432..=450 {
        let droop = (y as f64 - 439.0).abs();
        let half = 299.0 - droop * 25.0;
        if half > 30.0 {
            canvas.rounded_rect(
                Rect {
                    x: (514 - half as usize).max(120),
                    y,
                    width: (half as usize * 2).min(600),
                    height: 1,
                },
                0,
                0xCBCCCF,
            );
        }
    }
    for (index, x) in [205, 277, 349, 418, 490, 562, 634].into_iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), x, 441, 24, 0x323230);
    }

    // Brand block: the brush wordmark is faked bold by double-striking.
    for dx in [-1isize, 0, 1] {
        canvas.text_centered("文曲星", (152i64 + dx as i64) as usize, 586, 52, BRAND_BLUE);
    }
    canvas.ring(233, 566, 12, 3, BRAND_BLUE);
    canvas.text_centered("N360", 282, 578, 32, 0xC2C4C9);
    for dx in [-1isize, 0, 1] {
        canvas.text_centered(
            "GOLDEN GLOBAL VIEW",
            (392i64 + dx as i64) as usize,
            592,
            14,
            BRAND_BLUE,
        );
        canvas.text_centered(
            "www.ggv.com.cn",
            (396i64 + dx as i64) as usize,
            617,
            16,
            0x8C8F96,
        );
    }

    // The raised dots form an irregular decorative pattern.
    for (height, xs) in [
        (
            592,
            &[
                515, 534, 562, 580, 613, 682, 715, 766, 834, 866, 885, 918, 951, 970, 1003,
            ][..],
        ),
        (606, &[515, 581, 613, 631, 663, 734, 815, 834, 885, 918]),
        (
            621,
            &[515, 534, 613, 715, 766, 784, 815, 866, 918, 951, 970, 1003],
        ),
    ] {
        for &x in xs {
            canvas.circle(x, height, 5, 0x77777E);
        }
    }
}

fn hinge_base(canvas: &mut Canvas) {
    canvas.rounded_rect(Rect::centered(543, 728, 1042, 56), 19, 0xD4D4D6);
    super::barrel(
        canvas,
        Rect::centered(543, 713, 1018, 22),
        6,
        0x111113,
        0xABACB0,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    hinge_base(canvas);
    super::barrel(
        canvas,
        Rect::centered(543, 720, 309, 41),
        4,
        0x424144,
        0xFFFFFF,
    );
    for x in [73, 1013] {
        super::barrel(
            canvas,
            Rect::centered(x, 720, 96, 48),
            15,
            0x383536,
            0xA6A4A5,
        );
    }
    for x in [168, 918] {
        super::barrel(
            canvas,
            Rect::centered(x, 720, 104, 48),
            18,
            0x57545A,
            0xF9F9F9,
        );
    }
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_rect(Rect::centered(543, 1061, 1074, 666), 63, 0x77777B);
    canvas.rounded_rect(Rect::centered(543, 1061, 1066, 658), 58, 0xFAFAFA);
    canvas.gradient_rounded_rect(Rect::centered(543, 1061, 1056, 650), 55, 0xCDCDD1, 0xDFE0E3);
    // Deck shell.
    canvas.gradient_rounded_rect(
        Rect::centered(543, 1073, 1046, 610),
        46,
        DECK_TOP,
        DECK_BOTTOM,
    );

    canvas.gradient_rounded_rect(Rect::centered(543, 766, 1044, 14), 5, 0x333338, DECK_TOP);
    // Shadowed groove that backs the hotkey row.
    canvas.gradient_rounded_rect(
        Rect {
            x: 118,
            y: 843,
            width: 850,
            height: 41,
        },
        10,
        0x68686A,
        0xF2F2F3,
    );

    // RESET pinhole and caption.
    canvas.circle(RESET.0, RESET.1, 15, 0x505055);
    canvas.circle(RESET.0, RESET.1, 12, 0x39393C);
    canvas.text_centered("RESET", 138, RESET.1, 16, 0x3E3E3A);

    // Round function buttons sit in shallow cups.
    for (cx, cy) in [
        (NETWORK.0, NETWORK.1),
        (FKEYS[0], FKEY_Y),
        (FKEYS[1], FKEY_Y),
        (FKEYS[2], FKEY_Y),
        (FKEYS[3], FKEY_Y),
        (POWER.0, POWER.1),
    ] {
        canvas.circle(cx, cy, 26, 0xC3C4C8);
        canvas.circle(cx, cy, 24, 0x67676B);
    }
    // Captions above the round buttons.
    canvas.text_centered("网络", NETWORK.0, 895, 20, INK);
    for (index, (caption, _)) in FKEY_LABELS.iter().enumerate() {
        canvas.text_centered(caption, FKEYS[index], 895, 20, INK);
    }
    canvas.text_centered("ON/OFF", 981, POWER.1, 20, 0x3E3E3A);

    // Latch at the bottom edge.
    canvas.rounded_rect(Rect::centered(545, 1367, 70, 30), 6, 0x2A2A2C);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match def.drow {
        6 => draw_power(canvas, region),
        5 => {
            if def.dcol < 4 {
                draw_fkey(canvas, def.dcol, region);
            } else {
                draw_network(canvas, region);
            }
        }
        4 => draw_hotkey(canvas, def.dcol, region),
        _ => draw_keypad(canvas, def, region),
    }
}

fn draw_power(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 22, 0x3A2A30);
    canvas.circle(cx, cy, 19, 0xD5909F);
    canvas.circle(cx - 2, cy - 7, 12, 0xE7A9B6);
}

fn draw_network(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 22, 0x343A20);
    canvas.circle(cx, cy, 19, 0x97B566);
    canvas.circle(cx - 2, cy - 6, 12, 0xACC985);
}

fn draw_fkey(canvas: &mut Canvas, col: u8, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 22, 0x3A2A40);
    canvas.circle(cx, cy, 19, 0x80708C);
    canvas.circle(cx - 2, cy - 6, 12, 0x9585A2);
    canvas.text_centered(
        match col {
            0 => "F1",
            1 => "F2",
            2 => "F3",
            _ => "F4",
        },
        cx,
        cy,
        16,
        HOT_INK,
    );
}

fn draw_hotkey(canvas: &mut Canvas, col: u8, region: Rect) {
    canvas.rounded_rect(region, 16, HOT_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 13, HOT_TOP, HOT_BOTTOM);
    let (caption, label) = HOTKEY_LABELS[col as usize];
    let cx = region.x + region.width / 2;
    canvas.text_centered(caption, cx, region.y - 22, 22, INK);
    canvas.text_centered(label, cx, region.y + region.height / 2, 22, HOT_INK);
}

fn draw_keypad(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    let green = def.drow == 1 && def.dcol == 9;
    let (top, bottom) = if green {
        (HOT_TOP, HOT_BOTTOM)
    } else {
        (KEY_TOP, KEY_BOTTOM)
    };
    for row in 0..region.height {
        let bend = row * row / (region.height * 10)
            + 16usize
                .saturating_sub(row.min(region.height - 1 - row))
                .pow(2)
                / 36;
        let n = region.height as u32;
        let color = mix(top, bottom, n - row as u32, row as u32);
        for col in bend..region.width - bend {
            let side = col.min(region.width - 1 - col) - bend;
            let edge = side.min(row).min(region.height - 1 - row);
            canvas.set_pixel(
                region.x + col,
                region.y + row,
                if edge < 4 {
                    KEY_EDGE
                } else if edge == 4 {
                    mix(WHITE, color, 1, 3)
                } else {
                    color
                },
            );
        }
    }
    // Bright lip under the keycap.
    canvas.rounded_rect(
        Rect {
            x: region.x + 8,
            y: region.y + region.height + 1,
            width: region.width - 16,
            height: 2,
        },
        1,
        0xEFEFEF,
    );
    let ink = if green { HOT_INK } else { KEY_INK };
    if def.drow == 3 {
        canvas.text_centered_bold(
            ["", "SHIFT", "CAPS", "", "继续", "−", "", "", "", ""][def.dcol as usize],
            cx,
            cy - 46,
            20,
            KEY_SUP,
        );
    }
    draw_legend(canvas, def, region, cx, cy, ink);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize, ink: u32) {
    match (def.drow, def.dcol) {
        (0, 0) => sup_legend(canvas, cx, cy, "Q", Some("sin⁻¹"), Some("sin")),
        (0, 1) => sup_legend(canvas, cx, cy, "W", Some("cos⁻¹"), Some("cos")),
        (0, 2) => sup_legend(canvas, cx, cy, "E", Some("tan⁻¹"), Some("tan")),
        (0, 3) => sup_legend(canvas, cx, cy, "R", Some("hyp"), Some("1/x")),
        (0, 4) => bubble(canvas, region, "T", "7"),
        (0, 5) => bubble(canvas, region, "Y", "8"),
        (0, 6) => bubble(canvas, region, "U", "9"),
        (0, 7) => sup_legend(canvas, cx, cy, "I", None, Some("%")),
        (0, 8) => sup_legend(canvas, cx, cy, "O", Some("#"), Some("÷")),
        (0, 9) => {
            super::cc800::draw_handset(canvas, cx + 17, cy - 46);
            sup_legend(canvas, cx, cy, "P", None, Some("MC"));
        }
        (1, 0) => sup_legend(canvas, cx, cy, "A", Some("10ˣ"), Some("log")),
        (1, 1) => sup_legend(canvas, cx, cy, "S", Some("eˣ"), Some("ln")),
        (1, 2) => sup_legend(canvas, cx, cy, "D", Some("ʸ√x"), Some("xʸ")),
        (1, 3) => sup_legend(canvas, cx, cy, "F", Some("x²"), Some("√")),
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => sup_legend(canvas, cx, cy, "K", Some("?"), Some("±")),
        (1, 8) => sup_legend(canvas, cx, cy, "L", Some("*"), Some("×")),
        (1, 9) => {
            canvas.text_centered("输入", cx - 5, cy - 10, 20, ink);
            canvas.text_centered("MR", cx + 11, cy + 11, 20, KEY_SUB);
        }
        (2, 0) => sup_legend(canvas, cx, cy, "Z", Some(")"), Some("(")),
        (2, 1) => sup_legend(canvas, cx, cy, "X", Some("X!"), Some("π")),
        (2, 2) => sup_legend(canvas, cx, cy, "C", Some("orr"), Some("EXP")),
        (2, 3) => sup_legend(canvas, cx, cy, "V", Some("-"), Some("C")),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            for dy in [0, 14] {
                canvas.triangle(cx - 17, cy + 4 - dy, 8, (0, -1), 0xDFC5D1);
            }
            canvas.text_centered("税", cx + 12, cy, 24, ink);
        }
        (2, 8..=9) | (3, 7..=9) => {
            let (dir, label) = match (def.drow, def.dcol) {
                (2, 8) => ((0, -1), "−"),
                (2, 9) => ((0, 1), "M−"),
                (3, 7) => ((-1, 0), ""),
                (3, 8) => ((0, 1), "+"),
                _ => ((1, 0), "M+"),
            };
            canvas.triangle(cx - 14, cy - 5, 9, dir, 0xDFC5D1);
            if (def.drow, def.dcol) == (2, 9) {
                canvas.triangle(cx - 14, cy + 9, 8, dir, 0xDFC5D1);
            }
            canvas.text_centered(label, cx + 15, cy + 4, 20, KEY_SUB);
        }
        (3, 0..=2) => canvas.text_centered_bold(
            ["求助", "中英数", "输入法"][def.dcol as usize],
            cx,
            cy,
            20,
            ink,
        ),
        (3, 3) => {
            canvas.text_centered("跳出", cx - 5, cy - 10, 20, ink);
            canvas.text_centered("AC", cx + 12, cy + 10, 16, 0xDFBED1);
        }
        (3, 4) => {
            canvas.text_centered("符", cx - 15, cy - 10, 16, ink);
            canvas.text_centered("号", cx - 15, cy + 10, 16, ink);
            bubble(canvas, region, "", "0");
        }
        (3, 5) => {
            canvas.circle(cx - 14, cy + 6, 3, ink);
            bubble(canvas, region, "", "·");
        }
        (3, 6) => {
            canvas.text_centered("空格", cx - 4, cy - 9, 20, ink);
            canvas.text_centered("=", cx + 12, cy + 11, 20, KEY_SUB);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, ink),
    }
}

fn sup_legend(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    letter: &str,
    sup: Option<&str>,
    sub: Option<&str>,
) {
    if let Some(sup) = sup {
        canvas.text_centered(sup, cx, cy - 47, 20, KEY_SUP);
    }
    canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    if let Some(sub) = sub {
        canvas.text_centered(sub, cx + 15, cy + 8, 16, KEY_SUB);
    }
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    if !letter.is_empty() {
        canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    }
    let bx = cx + 16;
    canvas.gradient_rounded_rect(Rect::centered(bx, cy + 1, 27, 40), 13, 0xE8E49A, 0xCBC670);
    canvas.text_centered(digit, bx, cy + 1, 24, 0x2A2A22);
}
