//! GP150 code-drawn device skin (device-shell preview only).
//!
//! A tall orange dictionary: the front face carries the LCD behind a dark
//! bezel, a 2-row keypad of pale-green function keys (with white F1-F4 /
//! hotkey badges, stacked scroll arrows, a wide enter key and an X-split
//! directional pad), and a silver lower plate with an embossed brand logo.
//! Light orange side rails frame the face.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const KEY_FACE: u32 = 0xA7B29E;
const KEY_SEAM: u32 = 0x3B4C42;
const KEY_INK: u32 = 0x39473F;
const BADGE: u32 = 0xC2CDBB;
const BADGE_INK: u32 = 0x2E3C34;
const LCD_BG: u32 = 0x99A8A1;
const LCD_EDGE: u32 = 0x1A1512;

/// Keypad grid boundaries: ten columns and three rows of cells.
const GRID_COLS: [usize; 11] = [198, 260, 321, 383, 444, 506, 567, 629, 690, 738, 787];
const GRID_ROWS: [usize; 3] = [764, 835, 905];

/// Label pairs printed on the eight function columns (top row, bottom row).
const TOP_LABELS: [&str; 8] = [
    "网络", "插入", "删除", "查找", "修改", "切换", "热键", "求助",
];
const BOTTOM_LABELS: [&str; 8] = [
    "目录", "名片", "行程", "计算", "时间", "英汉", "热键", "跳出",
];

/// Silhouette of the whole device: row -> (left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (3, 123, 960),
    (6, 104, 978),
    (9, 96, 987),
    (12, 90, 993),
    (15, 85, 998),
    (18, 82, 1001),
    (21, 79, 1004),
    (24, 76, 1007),
    (27, 74, 1009),
    (30, 72, 1011),
    (33, 71, 1013),
    (36, 69, 1014),
    (39, 68, 1016),
    (42, 67, 1017),
    (45, 66, 1017),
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
    (980, 64, 1020),
    (1040, 66, 1018),
    (1100, 68, 1016),
    (1160, 71, 1013),
    (1220, 75, 1010),
    (1280, 81, 1005),
    (1300, 83, 1003),
    (1304, 84, 1002),
    (1308, 84, 1002),
    (1312, 85, 1001),
    (1316, 85, 1001),
    (1320, 86, 1000),
    (1324, 86, 1000),
    (1328, 87, 999),
    (1332, 88, 998),
    (1336, 88, 998),
    (1340, 89, 997),
    (1344, 89, 996),
    (1348, 90, 996),
    (1352, 91, 995),
    (1356, 91, 994),
    (1360, 92, 993),
    (1364, 93, 993),
    (1368, 94, 992),
    (1372, 94, 991),
    (1376, 95, 990),
    (1380, 96, 988),
    (1384, 97, 987),
    (1388, 98, 986),
    (1392, 99, 984),
    (1396, 101, 983),
    (1400, 103, 981),
    (1404, 106, 977),
    (1408, 110, 973),
    (1412, 115, 968),
    (1416, 120, 964),
    (1420, 127, 957),
    (1424, 138, 944),
    (1428, 158, 917),
    (1432, 186, 883),
    (1436, 234, 832),
    (1440, 303, 764),
    (1444, 412, 645),
];

/// Silver plate arc: x -> top edge y.
const ARC: &[(u16, u16)] = &[
    (135, 977),
    (140, 979),
    (160, 986),
    (180, 993),
    (200, 1000),
    (220, 1005),
    (240, 1010),
    (260, 1015),
    (280, 1019),
    (300, 1023),
    (320, 1026),
    (340, 1029),
    (360, 1032),
    (380, 1034),
    (400, 1036),
    (420, 1038),
    (440, 1040),
    (460, 1041),
    (480, 1042),
    (500, 1043),
    (540, 1043),
    (580, 1043),
    (600, 1042),
    (620, 1041),
    (640, 1040),
    (660, 1038),
    (680, 1036),
    (700, 1034),
    (720, 1032),
    (740, 1029),
    (760, 1026),
    (780, 1023),
    (800, 1019),
    (820, 1014),
    (840, 1010),
    (860, 1005),
    (880, 1000),
    (900, 993),
    (920, 987),
    (940, 980),
    (952, 977),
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

fn arc_y(x: usize) -> usize {
    if x <= ARC[0].0 as usize {
        return ARC[0].1 as usize;
    }
    for pair in ARC.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if x >= x0 as usize && x <= x1 as usize {
            let d = (x1 - x0).max(1) as i64;
            let t = (x - x0 as usize) as i64;
            return (y0 as i64 + (y1 as i64 - y0 as i64) * t / d).max(0) as usize;
        }
    }
    ARC[ARC.len() - 1].1 as usize
}

/// Piecewise-linear colour ramp.
fn ramp(stops: &[(u16, u32)], y: usize) -> u32 {
    if y <= stops[0].0 as usize {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as i64;
            let t = (y - y0 as usize) as i64;
            return mix(c0, c1, (d - t) as u32, t as u32);
        }
    }
    stops[stops.len() - 1].1
}

const FACE_STOPS: &[(u16, u32)] = &[
    (32, 0xEF9065),
    (120, 0xEC8E62),
    (200, 0xEB8D61),
    (400, 0xE5865B),
    (600, 0xE28152),
    (760, 0xDF8154),
    (840, 0xDB7B4E),
    (900, 0xD87449),
    (1000, 0xDB7749),
];

const RAIL_STOPS: &[(u16, u32)] = &[
    (21, 0xF7A177),
    (60, 0xF9A87D),
    (160, 0xFBAF85),
    (700, 0xFAAE84),
    (940, 0xF9A87D),
    (1000, 0xF59E72),
    (1180, 0xF39B73),
    (1240, 0xEE966B),
    (1300, 0xD47E55),
    (1360, 0xA15839),
    (1420, 0x7A4A30),
    (1446, 0x6A4030),
];

const SILVER_STOPS: &[(u16, u32)] = &[
    (1044, 0xF3F1F0),
    (1050, 0xEAE5E3),
    (1090, 0xE9E5E3),
    (1100, 0xD0CAC8),
    (1130, 0xC6C2C0),
    (1160, 0xC4C0BF),
    (1200, 0xC7C5C5),
    (1250, 0xC5C2C4),
    (1300, 0xC4C2C3),
    (1330, 0xB0AFAF),
    (1350, 0xA3A2A3),
    (1380, 0x9C9A99),
    (1390, 0x999693),
    (1400, 0x969491),
    (1415, 0xA29D99),
    (1430, 0x6F6B67),
    (1446, 0x877F79),
];

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let region = match (def.drow, def.dcol) {
        (0, column @ 0..=7) => {
            let cx = (GRID_COLS[column as usize] + GRID_COLS[column as usize + 1]) / 2;
            Rect::centered(cx, 799, 58, 68)
        }
        (0, 8) => Rect::centered(714, 799, 44, 68),
        (0, 9) => Rect::centered(762, 799, 45, 68),
        (1, column @ 0..=7) => {
            let cx = (GRID_COLS[column as usize] + GRID_COLS[column as usize + 1]) / 2;
            Rect::centered(cx, 870, 58, 68)
        }
        (1, 8) => Rect::centered(738, 870, 93, 68),
        (2, 0) => Rect::centered(834, 795, 60, 50),
        (2, 1) => Rect::centered(834, 874, 60, 50),
        (2, 2) => Rect::centered(800, 834, 40, 52),
        (2, 3) => Rect::centered(868, 834, 40, 52),
        _ => return None,
    };
    Some(region)
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, _layout: &[KeyDef]) {
    draw_body(canvas);
    draw_screen(canvas, screen);
    draw_keypad(canvas);
    draw_plate(canvas);
}

fn draw_body(canvas: &mut Canvas) {
    // Side rails: the full-height orange shell.
    for y in 21..=1446usize {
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
            ramp(RAIL_STOPS, y),
        );
    }

    // Inner face between the two side rails.
    for y in 32..=1436usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let x0 = left.max(135);
        let x1 = right.min(952);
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

    // Highlight lip along the top edge.
    for y in 22..=31usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let color = match y {
            22..=24 => 0xF2AB83,
            25..=27 => 0xFADDC1,
            28 => 0xFDF5E8,
            29..=30 => 0xF7C5A7,
            _ => 0xE8A079,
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
    // Soft seam under the lip.
    canvas.rounded_rect(
        Rect {
            x: 136,
            y: 31,
            width: 816,
            height: 2,
        },
        1,
        0xD77848,
    );
}

fn draw_screen(canvas: &mut Canvas, screen: Rect) {
    canvas.rounded_rect(
        Rect {
            x: screen.x - 5,
            y: screen.y - 4,
            width: screen.width + 10,
            height: screen.height + 8,
        },
        4,
        LCD_EDGE,
    );
    canvas.rounded_rect(screen, 3, LCD_BG);
    // Inner shadow cast by the bezel on the top and left edges.
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 26,
        },
        3,
        0x4B574F,
        LCD_BG,
    );
    for y in screen.y + 26..screen.y + screen.height {
        canvas.rounded_rect(
            Rect {
                x: screen.x,
                y,
                width: 10,
                height: 1,
            },
            0,
            mix(0x606C64, LCD_BG, 1, 2),
        );
    }
    // Lower edge of the display recess.
    canvas.rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y + screen.height,
            width: screen.width,
            height: 3,
        },
        0,
        0x8C9A92,
    );
}

fn cell(canvas: &mut Canvas, x0: usize, x1: usize, y0: usize, y1: usize) {
    canvas.rounded_rect(
        Rect {
            x: x0 + 2,
            y: y0 + 2,
            width: x1 - x0 - 3,
            height: y1 - y0 - 3,
        },
        2,
        KEY_FACE,
    );
}

fn draw_keypad(canvas: &mut Canvas) {
    // Dark seam block behind the cells.
    canvas.rounded_rect(
        Rect {
            x: GRID_COLS[0],
            y: GRID_ROWS[0],
            width: 882 - GRID_COLS[0] + 1,
            height: GRID_ROWS[2] - GRID_ROWS[0] + 2,
        },
        3,
        KEY_SEAM,
    );
    for column in 0..8usize {
        let (x0, x1) = (GRID_COLS[column], GRID_COLS[column + 1]);
        cell(canvas, x0, x1, GRID_ROWS[0], GRID_ROWS[1]);
        cell(canvas, x0, x1, GRID_ROWS[1], GRID_ROWS[2]);
    }
    // Scroll arrow pair and the wide enter key.
    cell(canvas, 690, 738, GRID_ROWS[0], GRID_ROWS[1]);
    cell(canvas, 738, 787, GRID_ROWS[0], GRID_ROWS[1]);
    cell(canvas, 690, 787, GRID_ROWS[1], GRID_ROWS[2]);
    // Directional pad spans both rows.
    cell(canvas, 787, 882, GRID_ROWS[0], GRID_ROWS[2] + 1);

    // Function column labels: two stacked characters, optionally with a badge.
    for column in 0..8usize {
        let cx = (GRID_COLS[column] + GRID_COLS[column + 1]) / 2;
        let top = TOP_LABELS[column];
        let bottom = BOTTOM_LABELS[column];
        let badge = match column {
            1 => Some("F1"),
            2 => Some("F2"),
            3 => Some("F3"),
            4 => Some("F4"),
            6 => Some("1"),
            _ => None,
        };
        if let Some(label) = badge {
            stacked(canvas, top, cx, 780, 801);
            key_badge(canvas, label, cx, 822);
        } else {
            stacked(canvas, top, cx, 787, 812);
        }
        let bottom_badge = if column == 6 { Some("2") } else { None };
        if let Some(label) = bottom_badge {
            stacked(canvas, bottom, cx, 849, 871);
            key_badge(canvas, label, cx, 892);
        } else {
            stacked(canvas, bottom, cx, 856, 883);
        }
    }

    // Scroll arrows: two stacked triangles in each narrow cell.
    for (cx, up) in [(714usize, true), (762usize, false)] {
        for index in 0..2usize {
            let cy = if up {
                791 + index * 18
            } else {
                793 + index * 19
            };
            let direction = if up { (0, -1) } else { (0, 1) };
            canvas.triangle(cx, cy, 9, direction, KEY_INK);
        }
    }
    // Enter key.
    canvas.text_centered("输入", 738, 870, 28, KEY_INK);

    // Directional pad: diagonal split lines plus four triangles.
    let (x0, x1, y0, y1) = (788usize, 881usize, 765usize, 904usize);
    canvas.line(x0, y0, x1, y1, 2, KEY_SEAM);
    canvas.line(x0, y1, x1, y0, 2, KEY_SEAM);
    canvas.triangle(834, 791, 12, (0, -1), KEY_INK);
    canvas.triangle(834, 880, 12, (0, 1), KEY_INK);
    canvas.triangle(800, 834, 11, (-1, 0), KEY_INK);
    canvas.triangle(867, 834, 11, (1, 0), KEY_INK);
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

fn key_badge(canvas: &mut Canvas, label: &str, cx: usize, cy: usize) {
    canvas.rounded_rect(Rect::centered(cx, cy, 38, 22), 11, BADGE);
    canvas.text_centered(label, cx, cy, 14, BADGE_INK);
}

fn draw_plate(canvas: &mut Canvas) {
    // Silver lower plate: fills the face below the curved seam. Above the
    // bottom of the arc the plate splits into the two side shoulders.
    for y in 976..=1446usize {
        let spans: Vec<(usize, usize)> = if y < 1043 {
            let mut left = None;
            let mut right = None;
            for x in 135..=540usize {
                if arc_y(x) <= y {
                    left = Some(x);
                }
            }
            for x in (540..=952usize).rev() {
                if arc_y(x) <= y {
                    right = Some(x);
                }
            }
            let mut out = Vec::new();
            if let Some(x) = left {
                out.push((135, x));
            }
            if let Some(x) = right {
                out.push((x, 952));
            }
            out
        } else if y < 1400 {
            vec![(135, 952)]
        } else {
            match span(y) {
                Some((left, right)) => vec![(left, right)],
                None => continue,
            }
        };
        for (x0, x1) in spans {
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
                ramp(SILVER_STOPS, y),
            );
        }
    }
    // Bright bevel band that follows the arc.
    for x in 135..=952usize {
        let top = arc_y(x);
        if top + 52 > 1446 {
            continue;
        }
        canvas.rounded_rect(
            Rect {
                x,
                y: top + 2,
                width: 1,
                height: 2,
            },
            0,
            0xF2F0EF,
        );
        canvas.rounded_rect(
            Rect {
                x,
                y: top + 4,
                width: 1,
                height: 46,
            },
            0,
            0xEAE5E3,
        );
    }

    // Dark seam following the arc.
    for pair in ARC.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        canvas.line(
            x0 as usize,
            y0 as usize,
            x1 as usize,
            y1 as usize,
            2,
            0x5A2D16,
        );
    }

    // Embossed brand on the plate.
    canvas.text_centered("文曲星", 546, 1247, 72, 0xE9E5E1);
    canvas.text_centered("文曲星", 543, 1242, 72, 0x5A5755);
}
