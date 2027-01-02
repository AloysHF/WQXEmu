//! GP160 code-drawn device skin.
//!
//! A silver dictionary: a rounded silver shell with light side rails, the
//! model name above a large green LCD, a single row of pale-green keys
//! (目录 / 名片 / 英汉 / 热键 / 跳出 / 输入 and four arrow keys) and a silver
//! lower plate with a bright bevel band and an embossed brand logo.

use wqxemu_core::KeyDef;

use super::{gp, gp::ramp, Canvas, Rect};

const KEY_FACE: u32 = 0xADC1B0;
const KEY_SEAM: u32 = 0x344D4A;
const KEY_INK: u32 = 0x0E2422;
const LCD_BG: u32 = 0x9AA8A1;
const LCD_EDGE: u32 = 0x23282A;

/// Key row boundaries: ten cells in a single row.
const KEY_COLS: [usize; 11] = [196, 265, 334, 403, 471, 540, 609, 678, 747, 816, 886];
const KEY_TOP: usize = 826;
const KEY_BOTTOM: usize = 911;

/// Labels printed on the first six cells (two stacked characters each).
const LABELS: [&str; 6] = ["目录", "名片", "英汉", "热键", "跳出", "输入"];

/// Silhouette of the whole device: row -> (left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (3, 123, 960),
    (6, 105, 978),
    (9, 96, 987),
    (12, 90, 993),
    (15, 86, 998),
    (18, 82, 1001),
    (21, 79, 1004),
    (24, 76, 1007),
    (27, 74, 1009),
    (30, 72, 1011),
    (33, 71, 1013),
    (36, 69, 1014),
    (39, 68, 1015),
    (42, 67, 1016),
    (45, 67, 1017),
    (48, 66, 1018),
    (51, 65, 1019),
    (54, 65, 1019),
    (57, 64, 1020),
    (60, 64, 1020),
    (70, 64, 1020),
    (80, 64, 1020),
    (90, 64, 1020),
    (100, 64, 1020),
    (110, 64, 1020),
    (120, 64, 1020),
    (130, 64, 1020),
    (140, 64, 1020),
    (150, 64, 1020),
    (160, 64, 1020),
    (170, 64, 1020),
    (180, 64, 1020),
    (190, 64, 1020),
    (200, 64, 1020),
    (260, 64, 1020),
    (320, 64, 1020),
    (380, 64, 1020),
    (440, 64, 1020),
    (500, 64, 1020),
    (560, 64, 1020),
    (620, 64, 1020),
    (680, 64, 1020),
    (740, 64, 1020),
    (800, 64, 1020),
    (860, 64, 1020),
    (920, 64, 1020),
    (980, 65, 1020),
    (1040, 66, 1018),
    (1100, 68, 1016),
    (1160, 71, 1013),
    (1220, 76, 1010),
    (1280, 81, 1005),
    (1300, 83, 1002),
    (1304, 84, 1002),
    (1308, 84, 1002),
    (1312, 85, 1001),
    (1316, 85, 1001),
    (1320, 86, 1000),
    (1324, 87, 999),
    (1328, 87, 999),
    (1332, 88, 998),
    (1336, 88, 998),
    (1340, 89, 997),
    (1344, 89, 996),
    (1348, 90, 996),
    (1352, 91, 995),
    (1356, 92, 994),
    (1360, 92, 993),
    (1364, 93, 993),
    (1368, 94, 992),
    (1372, 94, 991),
    (1376, 95, 990),
    (1380, 96, 988),
    (1384, 97, 987),
    (1388, 98, 986),
    (1392, 100, 984),
    (1396, 102, 983),
    (1400, 105, 981),
    (1404, 108, 979),
    (1408, 112, 976),
    (1412, 117, 973),
    (1416, 122, 969),
    (1420, 127, 963),
    (1424, 137, 955),
    (1428, 157, 940),
    (1432, 185, 907),
    (1436, 232, 854),
    (1440, 301, 784),
    (1444, 405, 682),
];

/// Silver plate arc: x -> top edge y.
const ARC: &[(u16, u16)] = &[
    (135, 974),
    (140, 977),
    (180, 990),
    (220, 1001),
    (260, 1010),
    (300, 1018),
    (340, 1025),
    (380, 1031),
    (420, 1035),
    (460, 1038),
    (500, 1040),
    (540, 1041),
    (580, 1041),
    (620, 1040),
    (660, 1037),
    (700, 1034),
    (740, 1029),
    (780, 1023),
    (820, 1016),
    (860, 1008),
    (900, 1000),
    (940, 983),
    (965, 974),
];

const RAIL_STOPS: &[(u16, u32)] = &[
    (21, 0xD6D6DA),
    (36, 0xEFEEF1),
    (60, 0xF1F0F1),
    (900, 0xEFEEF0),
    (1000, 0xEBEBEC),
    (1080, 0xEBEBED),
    (1160, 0xE9E9EA),
    (1240, 0xDDDDE0),
    (1300, 0xAAAAAC),
    (1320, 0x969799),
    (1340, 0x818285),
    (1358, 0x727273),
    (1375, 0x7C7C7C),
    (1390, 0xC3C3C2),
    (1408, 0x9A9A9C),
    (1424, 0xA5A2A4),
    (1446, 0x8E8C8B),
];

const FACE_STOPS: &[(u16, u32)] = &[
    (34, 0xC1C2C9),
    (120, 0xBFC0C6),
    (200, 0xBDBFC4),
    (320, 0xB7B9BE),
    (400, 0xB3B5BC),
    (480, 0xB1B3BA),
    (560, 0xADB0B4),
    (640, 0xABACB1),
    (720, 0xA8AAB0),
    (800, 0xA6A7AC),
    (880, 0xA0A1A8),
    (920, 0x9B9DA3),
    (1000, 0xA7A9AF),
    (1040, 0xB1B2B9),
    (1080, 0xB6B8BE),
];

const PLATE_STOPS: &[(u16, u32)] = &[
    (1041, 0xE8E7ED),
    (1080, 0xCDCDD2),
    (1120, 0xC8C8CD),
    (1160, 0xC7C6CC),
    (1200, 0xC6C5CB),
    (1240, 0xC4C3C9),
    (1280, 0xC0C0C5),
    (1320, 0xBBBBC1),
    (1360, 0xA3A4A8),
    (1400, 0xA1A1A4),
    (1420, 0xA8A7AA),
    (1432, 0x777777),
    (1446, 0x8E8C8B),
];

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow != 0 || def.dcol > 9 {
        return None;
    }
    let column = def.dcol as usize;
    let cx = (KEY_COLS[column] + KEY_COLS[column + 1]) / 2;
    Some(Rect::centered(
        cx,
        (KEY_TOP + KEY_BOTTOM) / 2,
        KEY_COLS[column + 1] - KEY_COLS[column] - 6,
        KEY_BOTTOM - KEY_TOP - 6,
    ))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, _layout: &[KeyDef]) {
    draw_body(canvas);
    gp::side_rails(canvas, 965, SPAN, RAIL_STOPS, 0x68676B, 0x85868B);
    draw_screen(canvas, screen);
    draw_key_row(canvas);
    draw_plate(canvas);
}

fn draw_body(canvas: &mut Canvas) {
    // Side rails: the full-height silver shell with a rounded bevel that
    // darkens towards the outer edge.
    for y in 21..=1446usize {
        let Some((left, right)) = gp::span(SPAN, y) else {
            continue;
        };
        let color = ramp(RAIL_STOPS, y);
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: right - left + 1,
                height: 1,
            },
            0,
            color,
        );
    }

    // Inner face between the two side rails.
    for y in 34..=1436usize {
        let Some((left, right)) = gp::span(SPAN, y) else {
            continue;
        };
        let x0 = left.max(135);
        let x1 = right.min(965);
        if x1 <= x0 {
            continue;
        }
        canvas.rounded_rect(
            Rect {
                x: x0,
                y,
                width: x1 - x0 + 1,
                height: 1,
            },
            0,
            ramp(FACE_STOPS, y),
        );
    }

    // Bright lip along the top edge.
    for y in 24..=31usize {
        let Some((left, right)) = gp::span(SPAN, y) else {
            continue;
        };
        let color = match y {
            24..=25 => 0xE4E4E7,
            26..=30 => 0xFBFBFC,
            _ => 0xD4D5D9,
        };
        canvas.rounded_rect(
            Rect {
                x: left + 2,
                y,
                width: right - left - 3,
                height: 1,
            },
            0,
            color,
        );
    }

    // Model name above the display.
    draw_model_mark(canvas);
}

// Wide, rounded strokes on the GP160 top bezel.
fn draw_model_mark(canvas: &mut Canvas) {
    let ink = 0x444347;
    let face = ramp(FACE_STOPS, 88);
    let mut loop_stroke = |x, y, w, h| {
        canvas.rounded_rect(Rect::centered(x, y, w, h), 10, ink);
        canvas.rounded_rect(Rect::centered(x, y, w - 8, h - 8), 6, face);
    };
    loop_stroke(241, 89, 37, 30);
    loop_stroke(280, 84, 32, 20);
    loop_stroke(352, 89, 34, 30);
    loop_stroke(392, 89, 36, 30);
    canvas.rounded_rect(Rect::centered(257, 86, 7, 7), 1, face);
    canvas.rounded_rect(Rect::centered(250, 90, 19, 4), 1, ink);
    canvas.rounded_rect(Rect::centered(266, 89, 4, 30), 1, ink);
    canvas.line(307, 85, 319, 76, 5, ink);
    canvas.rounded_rect(Rect::centered(321, 89, 5, 30), 1, ink);
    canvas.rounded_rect(Rect::centered(367, 84, 6, 7), 1, face);
    canvas.rounded_rect(Rect::centered(352, 92, 32, 14), 7, ink);
    canvas.rounded_rect(Rect::centered(352, 94, 24, 11), 5, face);
}

fn draw_screen(canvas: &mut Canvas, screen: Rect) {
    let edge = Rect {
        x: screen.x - 4,
        y: screen.y - 4,
        width: screen.width + 8,
        height: 912 - screen.y + 10,
    };
    let rim = Rect {
        x: edge.x - 9,
        y: edge.y - 10,
        width: edge.width + 18,
        height: edge.height + 21,
    };
    canvas.gradient_rounded_rect(rim, 16, 0x6B6D72, 0xFDFEFF);
    canvas.rounded_rect(edge, 11, LCD_EDGE);
    canvas.rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: edge.height - 7,
        },
        7,
        LCD_BG,
    );
    super::nc_glass(canvas, screen, LCD_BG, 0x9CAAA3);
}

fn draw_key_row(canvas: &mut Canvas) {
    // Dark seam block behind the key row.
    canvas.rounded_rect(
        Rect {
            x: KEY_COLS[0],
            y: KEY_TOP,
            width: KEY_COLS[10] - KEY_COLS[0],
            height: KEY_BOTTOM - KEY_TOP,
        },
        4,
        KEY_SEAM,
    );
    for column in 0..10usize {
        let x0 = KEY_COLS[column];
        let x1 = KEY_COLS[column + 1];
        canvas.rounded_rect(
            Rect {
                x: x0 + 6,
                y: KEY_TOP + 7,
                width: x1 - x0 - 12,
                height: KEY_BOTTOM - KEY_TOP - 14,
            },
            1,
            KEY_FACE,
        );
    }

    for (column, label) in LABELS.iter().enumerate() {
        let cx = (KEY_COLS[column] + KEY_COLS[column + 1]) / 2;
        stacked(canvas, label, cx, 855, 883);
    }

    // Arrow keys: double chevrons in the seventh and eighth cells, single
    // triangles in the last two.
    let arrows = [
        (6usize, true, 858usize, 9usize),
        (6, true, 877, 9),
        (7, false, 860, 9),
        (7, false, 879, 9),
        (8, true, 866, 12),
        (9, false, 870, 12),
    ];
    for (column, up, cy, radius) in arrows {
        let cx = (KEY_COLS[column] + KEY_COLS[column + 1]) / 2;
        let direction = if up { (0, -1) } else { (0, 1) };
        canvas.triangle(cx, cy, radius, direction, KEY_INK);
    }
}

fn stacked(canvas: &mut Canvas, label: &str, cx: usize, first_y: usize, second_y: usize) {
    let mut chars = label.chars();
    if let Some(first) = chars.next() {
        canvas.text_centered(&first.to_string(), cx, first_y, 24, KEY_INK);
    }
    if let Some(second) = chars.next() {
        canvas.text_centered(&second.to_string(), cx, second_y, 24, KEY_INK);
    }
}

fn draw_plate(canvas: &mut Canvas) {
    gp::draw_silver_plate(canvas, 965, SPAN, ARC, PLATE_STOPS, 0xF1F0F6);
}
