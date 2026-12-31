//! GP160 code-drawn device skin (device-shell preview only).
//!
//! A silver dictionary: a rounded silver shell with light side rails, the
//! model name above a large green LCD, a single row of pale-green keys
//! (目录 / 名片 / 英汉 / 热键 / 跳出 / 输入 and four arrow keys) and a silver
//! lower plate with a bright bevel band and an embossed brand logo.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const KEY_FACE: u32 = 0xADC1B0;
const KEY_SEAM: u32 = 0x344D4A;
const KEY_INK: u32 = 0x0E2422;
const LCD_BG: u32 = 0x9AA8A1;
const LCD_EDGE: u32 = 0x23282A;

/// Key row boundaries: ten cells in a single row.
const KEY_COLS: [usize; 11] = [196, 264, 334, 402, 471, 540, 608, 678, 746, 815, 882];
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
    draw_screen(canvas, screen);
    draw_key_row(canvas);
    draw_plate(canvas);
}

fn draw_body(canvas: &mut Canvas) {
    // Side rails: the full-height silver shell with a rounded bevel that
    // darkens towards the outer edge.
    for y in 21..=1446usize {
        let Some((left, right)) = span(y) else {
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
        let bevel = 26usize.min((right - left) / 2);
        if bevel > 2 {
            canvas.horizontal_gradient_rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: bevel,
                    height: 1,
                },
                0,
                0x8C8D8E,
                color,
            );
            canvas.horizontal_gradient_rounded_rect(
                Rect {
                    x: right + 1 - bevel,
                    y,
                    width: bevel,
                    height: 1,
                },
                0,
                color,
                0x8C8D8E,
            );
        }
    }

    // Inner face between the two side rails.
    for y in 34..=1436usize {
        let Some((left, right)) = span(y) else {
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
        let Some((left, right)) = span(y) else {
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
    canvas.text_centered("GP160", 271, 68, 50, 0x33363A);
}

fn draw_screen(canvas: &mut Canvas, screen: Rect) {
    // Light frame around the display, then the dark bezel and the glass.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 8,
            y: screen.y - 8,
            width: screen.width + 16,
            height: screen.height + 16,
        },
        10,
        0xD8D9DD,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 3,
            y: screen.y - 3,
            width: screen.width + 6,
            height: screen.height + 6,
        },
        6,
        LCD_EDGE,
    );
    canvas.rounded_rect(screen, 4, LCD_BG);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 24,
        },
        4,
        0x46524B,
        LCD_BG,
    );
    for y in screen.y + 24..screen.y + screen.height {
        canvas.rounded_rect(
            Rect {
                x: screen.x,
                y,
                width: 9,
                height: 1,
            },
            0,
            mix(0x5E6B64, LCD_BG, 1, 2),
        );
    }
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
                x: x0 + 3,
                y: KEY_TOP + 3,
                width: x1 - x0 - 6,
                height: KEY_BOTTOM - KEY_TOP - 6,
            },
            3,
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
        (6usize, true, 858usize, 11usize),
        (6, true, 876, 11),
        (7, false, 861, 11),
        (7, false, 880, 11),
        (8, true, 866, 14),
        (9, false, 870, 13),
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
    // Shadowed lip and the bright highlight line under the key row.
    canvas.rounded_rect(
        Rect {
            x: 135,
            y: 911,
            width: 831,
            height: 7,
        },
        0,
        0x80838A,
    );
    canvas.rounded_rect(
        Rect {
            x: 135,
            y: 918,
            width: 831,
            height: 9,
        },
        0,
        0xFAFAFB,
    );

    // Silver lower plate below the curved seam, split into the two side
    // shoulders above the bottom of the arc.
    for y in 973..=1446usize {
        let spans: Vec<(usize, usize)> = if y < 1041 {
            let mut left = None;
            let mut right = None;
            for x in 135..=540usize {
                if arc_y(x) <= y {
                    left = Some(x);
                }
            }
            for x in (540..=965usize).rev() {
                if arc_y(x) <= y {
                    right = Some(x);
                }
            }
            let mut out = Vec::new();
            if let Some(x) = left {
                out.push((135, x));
            }
            if let Some(x) = right {
                out.push((x, 965));
            }
            out
        } else if y < 1400 {
            vec![(135, 965)]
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
                ramp(PLATE_STOPS, y),
            );
        }
    }

    // Bright bevel band that follows the arc, deeper in the middle.
    for x in 135..=965usize {
        let top = arc_y(x);
        let band = 10 + (top.saturating_sub(974)) * 78 / 100;
        let mut d = 0usize;
        while d < band && top + d < 1440 {
            let step = 8usize.min(band - d);
            let color = mix(0xF8F8F9, 0xE6E5EC, d as u32, (band - d) as u32);
            canvas.rounded_rect(
                Rect {
                    x,
                    y: top + d,
                    width: 1,
                    height: step,
                },
                0,
                color,
            );
            d += step;
        }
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
            0x2B2A2A,
        );
    }

    // Embossed brand on the plate.
    canvas.text_centered("文曲星", 551, 1239, 72, 0xF4F3F1);
    canvas.text_centered("文曲星", 550, 1237, 72, 0x1E1E20);
}
