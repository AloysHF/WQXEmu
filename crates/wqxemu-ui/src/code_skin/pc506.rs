//! PC506 code-drawn device skin.
//!
//! A cream clamshell: the gold-tinted lid carries the brand line, weekday
//! strip, a wide green LCD with the 1-7 ruler and www.ggv.com.cn, and a
//! honeycomb speaker grille down the right side. A barrel hinge with a small
//! silver latch block joins it to the dark grey deck: a caption row, five
//! yellow legend pills, four cream round F keys and a pink pronunciation
//! pill, then a 10x4 cream keypad with blue number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const GLASS: u32 = 0xA3B49A;
const BRAND: u32 = 0x0D337B;
const MODEL_INK: u32 = 0x183889;
const WEEKDAY_INK: u32 = 0x0A0A22;
const RULER_INK: u32 = 0x130A1B;
const WWW_INK: u32 = 0x0A0A20;
const CAPTION: u32 = 0xF7F4E8;
const KEY_EDGE: u32 = 0x14141C;
const KEY_TOP: u32 = 0xF8F2D9;
const KEY_BOTTOM: u32 = 0xCDC7B2;
const KEY_INK: u32 = 0x14141E;
const SUB_INK: u32 = 0x1B4A6B;
const BUBBLE: u32 = 0x218BB7;
const BUBBLE_INK: u32 = 0xF8F6EF;
const PILL_TOP: u32 = 0xFBE06E;
const PILL_BOTTOM: u32 = 0xDDAF44;
const FKEY_TOP: u32 = 0xF3EED8;
const FKEY_BOTTOM: u32 = 0xD5D0B7;
const PINK_TOP: u32 = 0xEEA2BA;
const PINK_BOTTOM: u32 = 0xCF829C;
const ALERT_INK: u32 = 0xC32246;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [86, 188, 289, 390, 491, 593, 695, 796, 897, 998];
const ROWS: [usize; 4] = [954, 1073, 1188, 1301];
const KEY_WIDTH: usize = 72;
const KEY_HEIGHT: usize = 50;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        let x = *[86, 171, 256, 341, 426, 511, 596, 681, 766, 892, 1000].get(def.dcol as usize)?;
        return Some(Rect::centered(
            x,
            862,
            if (5..=8).contains(&def.dcol) { 38 } else { 68 },
            48,
        ));
    }
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
    draw_captions(canvas);
    for def in layout.iter().filter(|key| key.drow < 4) {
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

/// Silhouette of the whole device: row -> (left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (21, 29, 999),
    (25, 18, 1067),
    (29, 14, 1071),
    (33, 11, 1074),
    (37, 9, 1076),
    (41, 8, 1077),
    (45, 7, 1078),
    (49, 6, 1079),
    (53, 5, 1080),
    (57, 5, 1081),
    (61, 4, 1081),
    (65, 4, 1081),
    (69, 4, 1082),
    (73, 3, 1082),
    (77, 3, 1082),
    (81, 3, 1082),
    (85, 3, 1082),
    (89, 3, 1082),
    (93, 3, 1082),
    (97, 3, 1082),
    (101, 3, 1082),
    (105, 3, 1082),
    (109, 3, 1082),
    (113, 3, 1082),
    (117, 3, 1082),
    (120, 3, 1082),
    (160, 3, 1082),
    (200, 3, 1082),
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
    (680, 4, 1081),
    (700, 4, 1081),
    (706, 4, 1081),
    (712, 4, 1081),
    (718, 4, 1081),
    (724, 6, 1081),
    (730, 9, 1078),
    (736, 9, 1079),
    (742, 8, 1080),
    (748, 7, 1080),
    (754, 7, 1080),
    (760, 7, 1080),
    (766, 7, 1080),
    (772, 8, 1080),
    (778, 8, 1079),
    (784, 9, 1078),
    (790, 7, 1080),
    (796, 5, 1080),
    (802, 5, 1081),
    (808, 5, 1081),
    (814, 5, 1081),
    (820, 5, 1081),
    (860, 5, 1081),
    (900, 5, 1081),
    (940, 5, 1081),
    (980, 5, 1081),
    (1020, 5, 1080),
    (1060, 5, 1080),
    (1100, 5, 1080),
    (1140, 5, 1080),
    (1180, 5, 1080),
    (1220, 5, 1080),
    (1260, 5, 1080),
    (1300, 5, 1080),
    (1340, 5, 1080),
    (1380, 7, 1079),
    (1396, 12, 1074),
    (1398, 13, 1073),
    (1400, 14, 1072),
    (1402, 15, 1071),
    (1404, 16, 1070),
    (1406, 17, 1068),
    (1408, 19, 1066),
    (1410, 21, 1065),
    (1412, 23, 1062),
    (1414, 25, 1060),
    (1416, 28, 1057),
    (1418, 31, 1054),
    (1420, 35, 1049),
    (1422, 41, 1044),
    (1424, 50, 1035),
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
    (21, 0xEDEAE2),
    (27, 0xE5D9B2),
    (33, 0xE8DFB8),
    (39, 0xECE2BE),
    (45, 0xEDE4C2),
    (51, 0xEFE6C6),
    (60, 0xF1E8CD),
    (75, 0xF6EFDB),
    (90, 0xF4EDD7),
    (105, 0xEFE7CB),
    (120, 0xEAE1C1),
    (140, 0xE4DAB7),
    (160, 0xD7CFAB),
    (170, 0xC7BD95),
    (180, 0xC0B897),
    (195, 0xC5C0A4),
    (210, 0xA99D71),
    (230, 0xD6D1C0),
    (260, 0xD9D4C4),
    (300, 0xDAD6C6),
    (690, 0xDED9CA),
    (700, 0xE0DBCB),
    (712, 0xE2DDCD),
    (720, 0xDFD8C3),
    (726, 0xEBE7D6),
    (732, 0xF3EEE1),
    (738, 0xF6F2E6),
    (744, 0xEBE5D2),
    (750, 0xC1B692),
    (756, 0x181610),
    (762, 0xAEA8A0),
    (768, 0x928A7E),
    (774, 0x696053),
    (780, 0x2D291F),
    (786, 0x5B574F),
    (792, 0x9B958D),
    (798, 0x888179),
    (806, 0x89837B),
    (814, 0x8A847C),
    (900, 0x89837A),
    (1000, 0x8B857C),
    (1100, 0x8A847B),
    (1200, 0x8A847B),
    (1300, 0x8C867C),
    (1380, 0x878177),
    (1400, 0x868176),
    (1415, 0x696559),
    (1424, 0x777268),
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

    // Silver latch block on the right side of the hinge barrel.
    for y in 752..=792usize {
        let t = (y - 752).min(40) as u32;
        let color = mix(0xE8E4E1, 0xA29A92, 40 - t, t);
        canvas.rounded_rect(
            Rect {
                x: 826,
                y,
                width: 176,
                height: 1,
            },
            0,
            color,
        );
    }
    // Bright folded knuckles at both ends of the hinge barrel.
    const KNUCKLE: &[(u16, u32)] = &[
        (750, 0x2A2011),
        (756, 0xECE3C8),
        (766, 0xE2D7B1),
        (776, 0xD0C197),
        (786, 0xB2A676),
        (792, 0x8B7F52),
    ];
    for y in 750..=792usize {
        let color = ramp(KNUCKLE, y);
        for x in [78usize, 958] {
            canvas.rounded_rect(
                Rect {
                    x,
                    y,
                    width: 62,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // LCD bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 76,
            y: 332,
            width: 708,
            height: 282,
        },
        4,
        0x121310,
    );
    canvas.rounded_rect(screen, 3, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 36,
        },
        3,
        0x647264,
        GLASS,
    );

    // Brand line and model number above the screen.
    canvas.text_centered("文曲星", 142, 262, 48, BRAND);
    canvas.text_centered("PC506", 685, 262, 46, MODEL_INK);

    // Weekday strip.
    for (index, cx) in [403usize, 441, 479, 517, 555, 593, 631]
        .into_iter()
        .enumerate()
    {
        let label = ["日", "一", "二", "三", "四", "五", "六"][index];
        canvas.text_centered(label, cx, 306, 20, WEEKDAY_INK);
    }

    // Number ruler under the screen.
    for (index, cx) in [221usize, 286, 351, 416, 482, 547, 612]
        .into_iter()
        .enumerate()
    {
        canvas.circle(cx, 641, 15, 0x88C9DB);
        canvas.text_centered(&(index + 1).to_string(), cx, 641, 20, RULER_INK);
    }

    canvas.text_centered("www.ggv.com.cn", 604, 687, 20, WWW_INK);

    // Honeycomb speaker grille down the right side of the lid.
    const GRILLE: &[(usize, usize, usize)] = &[
        (258, 899, 6),
        (277, 871, 8),
        (296, 861, 10),
        (315, 852, 10),
        (334, 861, 10),
        (353, 852, 10),
        (372, 861, 10),
        (391, 852, 10),
        (410, 880, 8),
        (429, 890, 6),
    ];
    for &(y, x0, count) in GRILLE {
        for index in 0..count {
            canvas.circle(x0 + index * 19, y, 5, 0x3A372F);
        }
    }
}

fn draw_pill(canvas: &mut Canvas, cx: usize, top: u32, bottom: u32, label: &str, ink: u32) {
    canvas.rounded_rect(Rect::centered(cx, 862, 68, 48), 18, 0x1B1B20);
    canvas.gradient_rounded_rect(Rect::centered(cx, 862, 64, 44), 17, top, bottom);
    canvas.text_centered(label, cx, 862, 16, ink);
}

fn draw_base(canvas: &mut Canvas) {
    // Printed captions above the legend row.
    for (label, cx) in [
        ("汉英", 85usize),
        ("记事", 170),
        ("换算", 255),
        ("测验", 341),
        ("其他", 426),
        ("插入", 511),
        ("删除", 596),
        ("查找", 681),
        ("修改", 766),
    ] {
        canvas.text_centered(label, cx, 822, 16, CAPTION);
    }

    // Five yellow legend pills, four cream round F keys and the pink pill.
    for (label, cx) in [
        ("英汉", 86usize),
        ("名片", 171),
        ("计算", 256),
        ("提醒", 341),
        ("时间", 426),
    ] {
        draw_pill(canvas, cx, PILL_TOP, PILL_BOTTOM, label, 0x2A2418);
    }
    for (index, cx) in [511usize, 596, 681, 766].into_iter().enumerate() {
        canvas.circle(cx, 864, 19, 0x16161A);
        canvas.circle(cx, 862, 17, FKEY_BOTTOM);
        canvas.circle(cx, 860, 15, FKEY_TOP);
        canvas.text_centered(&format!("F{}", index + 1), cx, 862, 14, 0x3A3520);
    }
    draw_pill(canvas, 892, PILL_TOP, PILL_BOTTOM, "开关", 0x2A2418);
    draw_pill(canvas, 1000, PINK_TOP, PINK_BOTTOM, "发音", 0x33202C);
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 97usize),
        ("cos⁻¹", 198),
        ("tan⁻¹", 300),
        ("hyp", 402),
    ] {
        canvas.text_centered(text, cx, 910, 16, CAPTION);
    }
    canvas.text_centered("#", 909, 910, 16, CAPTION);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1010, 906, 16, 7), 3, CAPTION);
    canvas.rounded_rect(Rect::centered(1003, 910, 6, 9), 3, CAPTION);
    canvas.rounded_rect(Rect::centered(1017, 910, 6, 9), 3, CAPTION);

    for (text, cx) in [("10ˣ", 98usize), ("eˣ", 200), ("y√x", 300), ("x²", 402)] {
        canvas.text_centered(text, cx, 1022, 16, CAPTION);
    }
    canvas.text_centered("?", 808, 1022, 16, CAPTION);
    canvas.text_centered("*", 909, 1022, 16, CAPTION);

    for (text, cx) in [(")", 98usize), ("X!", 199), ("o'''", 300)] {
        canvas.text_centered(text, cx, 1138, 16, CAPTION);
    }

    canvas.text_centered("SHIFT", 289, 1252, 16, CAPTION);
    canvas.text_centered("继续", 491, 1252, 16, CAPTION);
    canvas.text_centered("−", 593, 1252, 16, CAPTION);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 13, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 11, KEY_TOP, KEY_BOTTOM);
    draw_legend(canvas, def, region, cx, cy);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize) {
    match (def.drow, def.dcol) {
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
        (1, 9) => canvas.text_centered("MR", cx, cy, 20, SUB_INK),
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "℃"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx - 16, cy, 9, (0, -1), ALERT_INK);
            canvas.text_centered("税", cx + 10, cy, 20, KEY_INK);
        }
        (2, 8) => {
            canvas.triangle(cx - 16, cy, 9, (0, -1), ALERT_INK);
            canvas.text_centered("−", cx + 12, cy, 20, SUB_INK);
        }
        (2, 9) => {
            canvas.triangle(cx - 14, cy, 9, (0, 1), ALERT_INK);
            canvas.text_centered("M−", cx + 12, cy, 16, SUB_INK);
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
