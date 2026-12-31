//! PC1010 code-drawn device skin (device-shell preview only).
//!
//! A silver clamshell: the gold-tinted lid carries the brand line, a light
//! inner panel with the green LCD, the 1-9 ruler badges, four F keys on the
//! right and the printed www line. A silver hinge joins it to the deck: a
//! dot-matrix speaker grille on the left, six green legend pills, three
//! orange pills, the pink power button and four round F keys above a 10x4
//! grey keypad with blue number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const PANEL: u32 = 0xE0DEDC;
const GLASS: u32 = 0xA3B49A;
const BRAND: u32 = 0x5C6B78;
const MODEL_INK: u32 = 0x23262B;
const CAPTION_INK: u32 = 0x27486B;
const ALERT_INK: u32 = 0xA03050;
const KEY_EDGE: u32 = 0x1E1D27;
const KEY_TOP: u32 = 0x7A808A;
const KEY_BOTTOM: u32 = 0xC1C3C1;
const KEY_INK: u32 = 0x1B2430;
const SUB_INK: u32 = 0x3A5A8E;
const BUBBLE: u32 = 0x36548C;
const BUBBLE_INK: u32 = 0xF8FAFF;
const GREEN_TOP: u32 = 0x90AA67;
const GREEN_BOTTOM: u32 = 0x445E30;
const ORANGE_TOP: u32 = 0xECAD5B;
const ORANGE_BOTTOM: u32 = 0xC2751F;
const PINK_TOP: u32 = 0xF7B1C9;
const PINK_BOTTOM: u32 = 0xBB7391;
const FKEY_TOP: u32 = 0x777E88;
const FKEY_BOTTOM: u32 = 0xC1C3C1;
const SUP: u32 = 0x2A2E36;

/// Keypad grid: ten columns. The top two layout rows are the static
/// controls drawn on the deck (green hotkey pills, power/orange/F keys);
/// layout rows 2..=5 are the four grey keypad rows.
const COLUMNS: [usize; 10] = [86, 188, 289, 390, 492, 593, 694, 796, 897, 998];
const ROWS: [usize; 4] = [1032, 1125, 1218, 1312];
const KEY_WIDTH: usize = 78;
const KEY_HEIGHT: usize = 52;
const HOTKEY_COLUMNS: [usize; 6] = [352, 460, 567, 675, 783, 891];
const ORANGE_COLUMNS: [usize; 3] = [441, 541, 640];
const FKEY_COLUMNS: [usize; 4] = [757, 842, 927, 1012];

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match def.drow {
        0 => Some(Rect::centered(
            *HOTKEY_COLUMNS.get(def.dcol as usize)?,
            848,
            76,
            36,
        )),
        1 => match def.dcol {
            0 => Some(Rect::centered(339, 928, 46, 46)),
            col @ 1..=3 => Some(Rect::centered(
                ORANGE_COLUMNS[(col - 1) as usize],
                928,
                68,
                32,
            )),
            col @ 4..=7 => Some(Rect::centered(
                FKEY_COLUMNS[(col - 4) as usize],
                928,
                54,
                54,
            )),
            _ => None,
        },
        row @ 2..=5 => {
            let column = *COLUMNS.get(def.dcol as usize)?;
            let row = *ROWS.get((row - 2) as usize)?;
            Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
        }
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
    draw_captions(canvas);
    for def in layout {
        // The two top layout rows are painted by draw_base.
        if def.drow >= 2 {
            if let Some(region) = key_region(def) {
                draw_key(canvas, def, region);
            }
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

/// Silhouette of the whole device: row -> (left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (21, 59, 1030),
    (25, 36, 1050),
    (29, 27, 1058),
    (33, 22, 1063),
    (37, 18, 1068),
    (41, 15, 1071),
    (45, 12, 1073),
    (49, 10, 1075),
    (53, 8, 1077),
    (57, 7, 1078),
    (61, 6, 1079),
    (65, 5, 1080),
    (69, 5, 1080),
    (73, 4, 1081),
    (77, 4, 1081),
    (81, 4, 1081),
    (85, 4, 1081),
    (89, 4, 1081),
    (93, 4, 1081),
    (97, 4, 1081),
    (101, 4, 1081),
    (105, 4, 1081),
    (109, 4, 1081),
    (113, 4, 1081),
    (117, 4, 1081),
    (120, 4, 1081),
    (160, 4, 1081),
    (200, 4, 1081),
    (240, 4, 1081),
    (280, 4, 1081),
    (320, 4, 1081),
    (360, 4, 1081),
    (400, 4, 1081),
    (440, 4, 1081),
    (480, 4, 1081),
    (520, 4, 1081),
    (560, 4, 1081),
    (600, 4, 1081),
    (640, 4, 1081),
    (680, 6, 1080),
    (700, 10, 1076),
    (705, 11, 1075),
    (710, 11, 1074),
    (715, 12, 1073),
    (720, 13, 1072),
    (725, 14, 1071),
    (730, 14, 1071),
    (735, 13, 1072),
    (740, 12, 1073),
    (745, 12, 1074),
    (750, 11, 1074),
    (755, 10, 1075),
    (760, 10, 1076),
    (765, 10, 1077),
    (770, 9, 1078),
    (775, 9, 1078),
    (780, 9, 1079),
    (785, 9, 1080),
    (790, 9, 1080),
    (795, 8, 1081),
    (800, 8, 1081),
    (805, 8, 1081),
    (810, 8, 1081),
    (815, 8, 1081),
    (820, 8, 1081),
    (860, 8, 1081),
    (900, 8, 1081),
    (940, 8, 1081),
    (980, 8, 1081),
    (1020, 8, 1081),
    (1060, 8, 1081),
    (1100, 8, 1081),
    (1140, 8, 1081),
    (1180, 8, 1081),
    (1220, 8, 1081),
    (1260, 8, 1081),
    (1300, 8, 1081),
    (1340, 8, 1081),
    (1380, 11, 1076),
    (1396, 17, 1070),
    (1398, 18, 1069),
    (1400, 19, 1067),
    (1402, 20, 1066),
    (1404, 21, 1064),
    (1406, 23, 1063),
    (1408, 25, 1061),
    (1410, 26, 1059),
    (1412, 29, 1057),
    (1414, 31, 1054),
    (1416, 34, 1051),
    (1418, 38, 1047),
    (1420, 42, 1043),
    (1422, 47, 1038),
    (1424, 56, 1030),
];

fn span(y: usize) -> Option<(usize, usize)> {
    if y < SPAN[0].0 as usize || y > SPAN[SPAN.len() - 1].0 as usize {
        return None;
    }
    for pair in SPAN.windows(2) {
        let (y0, l0, r0) = pair[0];
        let (y1, l1, r1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as i64;
            let t = (y - y0 as usize) as i64;
            let left = l0 as i64 + (l1 as i64 - l0 as i64) * t / d;
            let right = r0 as i64 + (r1 as i64 - r0 as i64) * t / d;
            return Some((left.max(0) as usize, right.max(0) as usize));
        }
    }
    None
}

/// Shell colour by row: bevel, lid wall, hinge barrel and the dark base.
const BODY_STOPS: &[(u16, u32)] = &[
    (21, 0xD0D0D1),
    (25, 0x9F9FA5),
    (29, 0xB4B4BA),
    (33, 0xB8B8BE),
    (37, 0xE8E8EC),
    (41, 0xBAB9BE),
    (45, 0xB0AFB2),
    (50, 0xA5A4A7),
    (56, 0x474546),
    (62, 0x7D7D80),
    (68, 0xC7C5C9),
    (74, 0xBBBCC0),
    (80, 0xB3B3B8),
    (86, 0xB7B7BC),
    (92, 0xB9BABE),
    (98, 0xBCBCC1),
    (110, 0xBCBCC1),
    (120, 0xBEBEC3),
    (140, 0xAFAEB1),
    (200, 0xA9A9AD),
    (300, 0xAAAAAF),
    (400, 0xABABAF),
    (500, 0xAAA9AE),
    (560, 0xAAACAF),
    (580, 0xAAAAAE),
    (600, 0xA5A6AA),
    (610, 0xA7A8AC),
    (620, 0xA9A9AD),
    (630, 0xA5A6AC),
    (640, 0xA9AAAF),
    (650, 0xBEBEC1),
    (660, 0xB9B9BE),
    (680, 0x6B6B6A),
    (700, 0x6B6968),
    (720, 0x7A7A7E),
    (740, 0xAAAAAF),
    (760, 0xBCBBBF),
    (780, 0xB7B5BB),
    (790, 0xCACACE),
    (800, 0xA2A4A9),
    (810, 0xA7A8AD),
    (830, 0xA9AAAF),
    (850, 0xA7A7AD),
    (880, 0xAAABAF),
    (920, 0xABABB0),
    (960, 0xAEAEB3),
    (1000, 0xADAEB2),
    (1060, 0xAFB1B3),
    (1100, 0xACACB0),
    (1200, 0xA6A6AB),
    (1300, 0xA7A7AB),
    (1380, 0xA7A7AC),
    (1400, 0x99989E),
    (1415, 0xC8C7C8),
    (1424, 0xB8B8BA),
];

fn body_color(y: usize) -> u32 {
    if y <= BODY_STOPS[0].0 as usize {
        return BODY_STOPS[0].1;
    }
    for pair in BODY_STOPS.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as u32;
            let t = (y as u32).saturating_sub(y0 as u32);
            return mix(c0, c1, d - t, t);
        }
    }
    BODY_STOPS[BODY_STOPS.len() - 1].1
}

fn ramp(stops: &[(u16, u32)], y: usize) -> u32 {
    if y <= stops[0].0 as usize {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as u32;
            let t = (y as u32).saturating_sub(y0 as u32);
            return mix(c0, c1, d - t, t);
        }
    }
    stops[stops.len() - 1].1
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 21..=1424usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: right - left + 1,
                height: 1,
            },
            0,
            body_color(y),
        );
    }

    // Hinge: bright highlight band, grey barrel and the two knuckles.
    for y in 648..=800usize {
        let color = ramp(
            &[
                (648, 0x9F9FA2),
                (656, 0xE4E5E9),
                (664, 0xC8C8CC),
                (674, 0x9AA0A4),
                (684, 0xB4B6BA),
                (694, 0x9A9CA2),
                (704, 0xB0B0B6),
                (712, 0xF2F2F4),
                (720, 0xF2F1F4),
                (730, 0xAEAEB2),
                (740, 0x8E8E90),
                (752, 0x7C7E81),
                (764, 0x7A7A7E),
                (772, 0x181817),
                (780, 0x7C7D82),
                (788, 0xA8A8AD),
                (800, 0xA2A4A9),
            ],
            y,
        );
        canvas.rounded_rect(
            Rect {
                x: 44,
                y,
                width: 998,
                height: 1,
            },
            0,
            color,
        );
    }

    // Bright knuckles at both ends of the hinge barrel.
    for y in 726..=772usize {
        let color = ramp(
            &[
                (726, 0xE8E8EA),
                (740, 0xDCDCE0),
                (756, 0xC8C8CC),
                (772, 0xB0B0B4),
            ],
            y,
        );
        for (x, width) in [(56usize, 62usize), (996, 62)] {
            canvas.rounded_rect(
                Rect {
                    x,
                    y,
                    width,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Light inner panel that carries the LCD window.
    canvas.rounded_rect(
        Rect {
            x: 63,
            y: 120,
            width: 960,
            height: 494,
        },
        16,
        PANEL,
    );

    // Brand line, model name and the site address along the top.
    canvas.text_centered("文曲星", 120, 95, 48, BRAND);
    canvas.text_centered("PC1010", 280, 96, 46, MODEL_INK);
    canvas.text_centered("www.ggv.com.cn", 482, 104, 16, 0x5A5F64);

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 134,
            y: 186,
            width: 818,
            height: 356,
        },
        10,
        0x121310,
    );
    canvas.rounded_rect(screen, 4, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 34,
        },
        4,
        0x7A8A78,
        GLASS,
    );

    // 1-9 ruler badges under the screen.
    for (index, cx) in [312usize, 371, 431, 490, 550, 610, 670, 730, 789]
        .into_iter()
        .enumerate()
    {
        canvas.rounded_rect(Rect::centered(cx, 572, 40, 40), 9, 0xCFCFD3);
        canvas.text_centered(&(index + 1).to_string(), cx, 572, 20, 0x3A3E44);
    }

    // Four round F keys on the panel's right edge.
    for (index, cy) in [215usize, 277, 339, 401].into_iter().enumerate() {
        canvas.rounded_rect(Rect::centered(992, cy, 42, 42), 11, 0x4A4A50);
        canvas.gradient_rounded_rect(Rect::centered(992, cy, 36, 36), 9, FKEY_TOP, FKEY_BOTTOM);
        canvas.text_centered(&format!("F{}", index + 1), 992, cy, 20, 0x22252A);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pill(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    w: usize,
    h: usize,
    top: u32,
    bottom: u32,
    label: &str,
    ink: u32,
) {
    canvas.rounded_rect(Rect::centered(cx, cy, w + 4, h + 4), 16, 0x201F27);
    canvas.gradient_rounded_rect(Rect::centered(cx, cy, w, h), 14, top, bottom);
    canvas.text_centered(label, cx, cy, 20, ink);
}

fn draw_base(canvas: &mut Canvas) {
    // Dot-matrix speaker grille at the left of the deck.
    for row in 0..8usize {
        for column in 0..12usize {
            canvas.circle(55 + column * 19, 806 + row * 19, 5, 0x393841);
        }
    }

    // Blue captions above the green legend pills.
    for (label, cx) in [
        ("汉英", 352usize),
        ("记事", 460),
        ("换算", 567),
        ("测验", 675),
        ("游戏", 783),
        ("其他", 891),
    ] {
        canvas.text_centered(label, cx, 814, 16, CAPTION_INK);
    }
    for (label, cx) in [
        ("英汉", 352usize),
        ("名片", 460),
        ("计算", 567),
        ("提醒", 675),
        ("资料", 783),
        ("时间", 891),
    ] {
        draw_pill(
            canvas,
            cx,
            848,
            76,
            36,
            GREEN_TOP,
            GREEN_BOTTOM,
            label,
            0xF4F8EE,
        );
    }

    // Maroon captions above the F keys and the power button.
    canvas.text_centered("ON/OFF", 353, 886, 16, ALERT_INK);
    for (label, cx) in [
        ("插入", 757usize),
        ("删除", 842),
        ("查找", 927),
        ("修改", 1012),
    ] {
        canvas.text_centered(label, cx, 886, 16, ALERT_INK);
    }

    // Pink power button.
    canvas.circle(339, 928, 21, 0x191821);
    canvas.gradient_rounded_rect(Rect::centered(339, 928, 32, 32), 16, PINK_TOP, PINK_BOTTOM);

    // Three orange legend pills.
    for (label, cx) in [("发音", 441usize), ("报时", 541), ("网络", 640)] {
        draw_pill(
            canvas,
            cx,
            928,
            68,
            32,
            ORANGE_TOP,
            ORANGE_BOTTOM,
            label,
            0xFDF6EA,
        );
    }

    // Round function keys on the deck.
    for (index, cx) in [757usize, 842, 927, 1012].into_iter().enumerate() {
        canvas.circle(cx, 928, 27, 0x2C2C33);
        canvas.circle(cx, 927, 25, FKEY_BOTTOM);
        canvas.gradient_rounded_rect(Rect::centered(cx, 924, 44, 40), 20, FKEY_TOP, FKEY_BOTTOM);
        canvas.text_centered(&format!("F{}", index + 1), cx, 928, 20, 0x22252A);
    }
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 97usize),
        ("cos⁻¹", 198),
        ("tan⁻¹", 300),
        ("hyp", 402),
    ] {
        canvas.text_centered(text, cx, 985, 16, SUP);
    }
    canvas.text_centered("#", 909, 985, 16, SUP);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1010, 981, 16, 7), 3, SUP);
    canvas.rounded_rect(Rect::centered(1003, 985, 6, 9), 3, SUP);
    canvas.rounded_rect(Rect::centered(1017, 985, 6, 9), 3, SUP);

    for (text, cx) in [("10ˣ", 98usize), ("eˣ", 200), ("y√x", 300), ("x²", 402)] {
        canvas.text_centered(text, cx, 1083, 16, SUP);
    }
    canvas.text_centered("?", 808, 1083, 16, SUP);
    canvas.text_centered("*", 909, 1083, 16, SUP);
    canvas.text_centered("输入", 1010, 1083, 14, SUP);

    for (text, cx) in [(")", 98usize), ("X!", 199), ("o'''", 300)] {
        canvas.text_centered(text, cx, 1174, 16, SUP);
    }

    canvas.text_centered("SHIFT", 188, 1267, 16, SUP);
    canvas.text_centered("反查 CAPS", 289, 1267, 14, SUP);
    canvas.text_centered("续查", 492, 1267, 16, SUP);
    canvas.text_centered("−", 593, 1267, 16, SUP);
    canvas.text_centered("√", 694, 1267, 16, SUP);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 13, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 11, KEY_TOP, KEY_BOTTOM);
    draw_legend(canvas, def, region, cx, cy);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize) {
    let keypad_row = def.drow.saturating_sub(2);
    match (keypad_row, def.dcol) {
        (0, 0) => sub_legend(canvas, cx, cy, "Q", "sin"),
        (0, 1) => sub_legend(canvas, cx, cy, "W", "cos"),
        (0, 2) => sub_legend(canvas, cx, cy, "E", "tan"),
        (0, 3) => sub_legend(canvas, cx, cy, "R", "1/x"),
        (0, 4) => bubble(canvas, region, "T", "7"),
        (0, 5) => bubble(canvas, region, "Y", "8"),
        (0, 6) => bubble(canvas, region, "U", "9"),
        (0, 7) => sub_legend(canvas, cx, cy, "I", "%"),
        (0, 8) => sub_legend(canvas, cx, cy, "O", "÷"),
        (0, 9) => sub_legend(canvas, cx, cy, "P", "MC"),
        (1, 0) => sub_legend(canvas, cx, cy, "A", "log"),
        (1, 1) => sub_legend(canvas, cx, cy, "S", "ln"),
        (1, 2) => sub_legend(canvas, cx, cy, "D", "xʸ"),
        (1, 3) => sub_legend(canvas, cx, cy, "F", "√"),
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => sub_legend(canvas, cx, cy, "K", "+/−"),
        (1, 8) => sub_legend(canvas, cx, cy, "L", "×"),
        (1, 9) => {
            canvas.gradient_rounded_rect(inset(region, 3), 11, PINK_TOP, PINK_BOTTOM);
            canvas.text_centered("输入", cx, cy - 8, 16, 0x3A1F2C);
            canvas.text_centered("MR", cx, cy + 10, 18, 0x3A1F2C);
        }
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "℃"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => canvas.text_centered("增值税", cx, cy, 16, KEY_INK),
        (2, 8) => {
            canvas.triangle(cx - 8, cy, 9, (0, -1), SUB_INK);
            canvas.text_centered("−", cx + 14, cy, 20, SUB_INK);
        }
        (2, 9) => {
            canvas.text_centered("输入", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("M−", cx, cy + 10, 14, SUB_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 16, SUB_INK),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 16, KEY_INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 16, KEY_INK),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("AC", cx, cy + 10, 14, SUB_INK);
        }
        (3, 4) => bubble_cjk(canvas, region, "符号", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 20, cy, 24, KEY_INK);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("=", cx, cy + 10, 16, SUB_INK);
        }
        (3, 7) => {
            canvas.triangle(cx, cy, 10, (-1, 0), SUB_INK);
        }
        (3, 8) => {
            canvas.triangle(cx - 12, cy - 2, 10, (0, 1), SUB_INK);
            canvas.text_centered("+", cx + 12, cy, 20, SUB_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 2, 10, (1, 0), SUB_INK);
            canvas.text_centered("M+", cx + 14, cy, 14, SUB_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, KEY_INK),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 14, cy, 28, KEY_INK);
    canvas.text_centered(sub, cx + 14, cy + 10, 14, SUB_INK);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 16, cy, 28, KEY_INK);
    let bx = cx + 16;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 27, 36), 7, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 14, cy, 16, KEY_INK);
    let bx = cx + 20;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 26, 36), 7, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_mark(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    let bx = cx + 12;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 26, 36), 7, BUBBLE);
    canvas.text_centered("•", bx, cy + 1, 20, BUBBLE_INK);
}
