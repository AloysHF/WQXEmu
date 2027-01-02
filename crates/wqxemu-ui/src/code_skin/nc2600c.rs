//! NC2600C code-drawn device skin.
//!
//! The NC2600C shares the NC2000 keypad matrix but uses a brushed-silver
//! upper cover, champagne-gold trim, silver keycaps and a cream lower shell.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect, SZ_INFO, SZ_KEY, SZ_NUM, WHITE};

const COLS: [usize; 10] = [81, 184, 286, 389, 491, 594, 696, 799, 901, 1003];
const ROWS: [usize; 4] = [1128, 1212, 1296, 1379];
const KEY_W: usize = 72;
const KEY_H: usize = 58;

const HOTKEY_COLS: [usize; 7] = [389, 491, 594, 696, 799, 901, 1003];
const HOTKEY_Y: usize = 1043;
const HOTKEY_W: usize = 68;
const HOTKEY_H: usize = 42;
const HOTKEY_LABELS: [&str; 7] = ["英汉", "剑桥", "计算", "名片", "行程", "时间", "网络"];
const CATEGORY_LABELS: [&str; 6] = ["汉英", "学习", "换算", "记事", "游戏", "系统"];

const FKEY_X: [usize; 4] = [491, 595, 699, 802];
const FKEY_Y: usize = 660;
const PWR_X: usize = 172;

const LCD_MARGIN_X: usize = 992;
const LCD_BOTTOM: usize = 502;

const NUM_X: [usize; 9] = [287, 352, 418, 483, 549, 615, 679, 746, 811];

// Palette sampled from the NC2600C hardware.
const GOLD_EDGE: u32 = 0x7E6040;
const GOLD_TOP: u32 = 0xECD4B2;
const GOLD_BOTTOM: u32 = 0x9A7B5A;
const GOLD_HIGHLIGHT: u32 = 0xF6E8CC;
const RIM_PEARL: u32 = 0xDDDAD5;
const SEAM: u32 = 0x7D7873;
const PLATE_TOP: u32 = 0xAFB0B4;
const PLATE_BOTTOM: u32 = 0xA6A6AC;
const LCD_BG: u32 = 0xACB9A6;
const LCD_BORDER: u32 = 0x727373;
const LABEL_MARGIN: u32 = 0xA6A7AB;
const INK: u32 = 0x1E2024;
const BLUE_INK: u32 = 0x3A2E72;
const ORANGE: u32 = 0xB47224;
const RED_INK: u32 = 0xA84828;
const KEY_BORDER: u32 = 0x382D30;
const KEY_TOP: u32 = 0xE5DFE4;
const KEY_BOTTOM: u32 = 0xC2BBC1;
const PURPLE_TOP: u32 = 0x795CB6;
const PURPLE_BOTTOM: u32 = 0x492E81;
const YELLOW_TOP: u32 = 0xE5E6BE;
const YELLOW_BOTTOM: u32 = 0x9FA471;
const CYAN_TOP: u32 = 0xB5E5ED;
const CYAN_BOTTOM: u32 = 0x60A9B8;
const CREAM: u32 = 0xE2DCD5;
const PANEL_TOP: u32 = 0xC6C6CA;
const PANEL_BOTTOM: u32 = 0xB8B8BD;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=6) => Some(Rect::centered(
            HOTKEY_COLS[col as usize],
            HOTKEY_Y,
            HOTKEY_W,
            HOTKEY_H,
        )),
        (1, col @ 2..=5) => Some(Rect::centered(FKEY_X[(col - 2) as usize], FKEY_Y, 68, 42)),
        (1, 8) => Some(Rect::centered(PWR_X, FKEY_Y, 68, 42)),
        (row @ 2..=5, col @ 0..=9) => Some(Rect::centered(
            COLS[col as usize],
            ROWS[(row - 2) as usize],
            KEY_W,
            KEY_H,
        )),
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lower_cover(canvas);
    draw_keyboard(canvas, layout);
    draw_upper_cover(canvas, screen);
    draw_hinge(canvas);
    draw_latch(canvas);
}

fn draw_lower_cover(canvas: &mut Canvas) {
    canvas.rounded_rect(
        Rect {
            x: 4,
            y: 740,
            width: 1078,
            height: 706,
        },
        26,
        0xB9B0A3,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 6,
            y: 742,
            width: 1074,
            height: 702,
        },
        24,
        0xEAE5DC,
        0xE1DAD0,
    );
    // Moulded notch at the centre of the bottom lip.
    canvas.rounded_rect(
        Rect {
            x: 504,
            y: 1413,
            width: 78,
            height: 22,
        },
        5,
        0xC9BEAC,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 506,
            y: 1415,
            width: 74,
            height: 19,
        },
        3,
        0x5E4E39,
        0xC6BAA6,
    );
    // Soft shadow cast by the hinge across the top of the lower shell.
    canvas.gradient_rounded_rect(
        Rect {
            x: 14,
            y: 752,
            width: 1058,
            height: 28,
        },
        10,
        0xB7AFA1,
        0xEBE5DC,
    );
    // Brushed-silver upper panel of the lower shell.
    canvas.rounded_rect(
        Rect {
            x: 16,
            y: 776,
            width: 1054,
            height: 214,
        },
        14,
        0x8E887F,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 19,
            y: 779,
            width: 1048,
            height: 208,
        },
        12,
        PANEL_TOP,
        PANEL_BOTTOM,
    );
    canvas.rounded_rect(
        Rect {
            x: 40,
            y: 781,
            width: 1006,
            height: 2,
        },
        1,
        0xE1E1E4,
    );

    // Speaker grille.
    for row in 0..13usize {
        for col in 0..20usize {
            let x = 86 + (col * 313 + 9) / 19;
            let y = 794 + (row * 177 + 6) / 12;
            canvas.circle(x, y, 3, 0x2F2C2D);
        }
    }

    canvas.text_centered("www.ggv.com.cn", 874, 823, 32, 0x6C6A6F);
    canvas.text_centered("文曲星", 656, 920, 52, 0x454247);
    // The model script is tracked out wider than the default advance.
    for (index, ch) in "NC2600C".chars().enumerate() {
        canvas.text_centered(&ch.to_string(), 775 + index * 25, 923, 36, 0x5A5A62);
    }
    for i in 0..25usize {
        let x = 548 + (i * 467 + 12) / 24;
        canvas.circle(x, 958, 2, 0x453F47);
    }
}

fn draw_keyboard(canvas: &mut Canvas, layout: &[KeyDef]) {
    for (index, label) in CATEGORY_LABELS.iter().enumerate() {
        canvas.text_centered(label, HOTKEY_COLS[index], 1007, 22, BLUE_INK);
    }

    let voice = Rect::centered(81, HOTKEY_Y, HOTKEY_W, HOTKEY_H);
    draw_keycap(canvas, voice, CYAN_TOP, CYAN_BOTTOM);
    canvas.text_centered("发音", 81, HOTKEY_Y, 22, 0x16232A);
    let replay = Rect::centered(184, HOTKEY_Y, HOTKEY_W, HOTKEY_H);
    draw_keycap(canvas, replay, CYAN_TOP, CYAN_BOTTOM);
    canvas.text_centered("复读", 184, HOTKEY_Y, 22, 0x16232A);

    canvas.text_centered("RESET", 287, 1036, SZ_INFO, INK);
    canvas.circle(286, 1062, 6, 0x55525A);
    canvas.circle(286, 1062, 5, 0x1A1820);
    canvas.circle(285, 1061, 2, 0x4A4854);

    for def in layout {
        if def.drow == 1 {
            continue;
        }
        let Some(region) = key_region(def) else {
            continue;
        };
        draw_key(canvas, def, region);
    }

    // Captions printed above the bottom key row.
    for (label, x, size) in [
        ("SHIFT", 185, 20u8),
        ("反查", 257, 20),
        ("CAPS", 328, 20),
        ("双解", 481, 24),
        ("英解", 584, 24),
        ("−", 630, 24),
        ("汉解", 686, 24),
        ("√", 728, 24),
    ] {
        canvas.text_centered(label, x, 1338, size.min(20), BLUE_INK);
    }
}

fn draw_upper_cover(canvas: &mut Canvas, screen: Rect) {
    // Champagne-gold outer frame.
    canvas.rounded_rect(
        Rect {
            x: 4,
            y: 14,
            width: 1078,
            height: 689,
        },
        28,
        GOLD_EDGE,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 6,
            y: 16,
            width: 1074,
            height: 685,
        },
        26,
        GOLD_TOP,
        GOLD_BOTTOM,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 12,
            y: 19,
            width: 1062,
            height: 8,
        },
        4,
        GOLD_HIGHLIGHT,
        GOLD_TOP,
    );
    // Pearl inner rim, dark top groove and recessed seam.
    canvas.rounded_rect(
        Rect {
            x: 19,
            y: 26,
            width: 1048,
            height: 660,
        },
        20,
        RIM_PEARL,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 22,
            y: 25,
            width: 1042,
            height: 9,
        },
        4,
        0x5E4A33,
        0x6E645A,
    );
    canvas.rounded_rect(
        Rect {
            x: 33,
            y: 35,
            width: 1020,
            height: 644,
        },
        16,
        SEAM,
    );
    // Brushed-silver front plate.
    canvas.gradient_rounded_rect(
        Rect {
            x: 36,
            y: 38,
            width: 1014,
            height: 620,
        },
        14,
        PLATE_TOP,
        PLATE_BOTTOM,
    );

    draw_display(canvas, screen);

    // Horizontal ribs between the display area and the button band.
    for (y, height, color) in [
        (588, 5, 0xDCDCDE),
        (593, 6, 0x8A8C8E),
        (599, 8, 0xD8D8DA),
        (607, 4, 0x75777A),
        (611, 12, 0xE0E0E2),
        (623, 6, 0x7C7E80),
        (629, 7, 0xE2E0E1),
        (636, 3, 0x6E7074),
    ] {
        canvas.rounded_rect(
            Rect {
                x: 36,
                y,
                width: 1014,
                height,
            },
            0,
            color,
        );
    }

    // The sticker badge sits on top of the groove lines.
    draw_badge(canvas);

    // Captions above the metallic function/power keys, each breaking the
    // groove lines with a small clear gap.
    for (label, x, gap) in [
        ("ON/OFF", PWR_X, 78),
        ("F1插入", FKEY_X[0], 78),
        ("F2删除", FKEY_X[1], 78),
        ("F3查找", FKEY_X[2], 78),
        ("F4修改", FKEY_X[3], 78),
    ] {
        canvas.rounded_rect(Rect::centered(x, 614, gap, 26), 3, 0xDADADB);
        canvas.text_centered(label, x, 614, SZ_INFO, INK);
    }

    // Button band.
    canvas.rounded_rect(
        Rect {
            x: 36,
            y: 639,
            width: 1014,
            height: 42,
        },
        0,
        0x9B9CA0,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 36,
            y: 639,
            width: 1014,
            height: 39,
        },
        0,
        0xA6A7AB,
        0x929397,
    );
    canvas.rounded_rect(
        Rect {
            x: 36,
            y: 679,
            width: 1014,
            height: 3,
        },
        0,
        0x7A7B7F,
    );
    // Lower lip of the upper cover.
    canvas.rounded_rect(
        Rect {
            x: 34,
            y: 682,
            width: 1018,
            height: 16,
        },
        6,
        0xD7D4D1,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 34,
            y: 682,
            width: 1018,
            height: 16,
        },
        6,
        mix(RIM_PEARL, WHITE, 4, 1),
        0xCFCBC7,
    );

    for x in [PWR_X, FKEY_X[0], FKEY_X[1], FKEY_X[2], FKEY_X[3]] {
        draw_metal_button(canvas, Rect::centered(x, FKEY_Y, 68, 42));
    }
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    // Display bezel and panel.  The active LCD fills the left part of the
    // green panel; the right column belongs to the printed F-key legends.
    canvas.rounded_rect(
        Rect {
            x: 88,
            y: 93,
            width: 964,
            height: 416,
        },
        9,
        LCD_BORDER,
    );
    canvas.rounded_rect(
        Rect {
            x: 92,
            y: 97,
            width: 956,
            height: 408,
        },
        6,
        0x6E7470,
    );
    canvas.rounded_rect(
        Rect {
            x: 94,
            y: 100,
            width: 898,
            height: 402,
        },
        4,
        LCD_BG,
    );
    // Right legend margin.
    canvas.rounded_rect(
        Rect {
            x: LCD_MARGIN_X,
            y: 100,
            width: 56,
            height: LCD_BOTTOM - 100,
        },
        0,
        LABEL_MARGIN,
    );
    canvas.rounded_rect(
        Rect {
            x: LCD_MARGIN_X - 2,
            y: 100,
            width: 4,
            height: LCD_BOTTOM - 100,
        },
        0,
        0x55585A,
    );
    canvas.rounded_rect(
        Rect {
            x: 997,
            y: 103,
            width: 3,
            height: LCD_BOTTOM - 106,
        },
        0,
        0xD8D8DB,
    );

    for y in 0..60 {
        let weight = (60 - y) as u32;
        for x in screen.x..LCD_MARGIN_X - 2 {
            canvas.set_pixel(x, screen.y + y, mix(LCD_BG, 0x43463F, 380 - weight, weight));
        }
    }
    for (index, (y, label, split)) in [
        (123usize, "同反义", false),
        (193, "相关字", false),
        (263, "辨析", true),
        (333, "例句", true),
    ]
    .into_iter()
    .enumerate()
    {
        canvas.text_centered(&format!("F{}", index + 1), 963, y, SZ_INFO, INK);
        if split {
            let mut chars = label.chars();
            if let (Some(first), Some(second)) = (chars.next(), chars.next()) {
                canvas.text_centered(&first.to_string(), 998, y, SZ_KEY, INK);
                canvas.text_centered(&second.to_string(), 1033, y, SZ_KEY, INK);
            }
        } else {
            canvas.text_centered(label, 1015, y, SZ_KEY, INK);
        }
        let underline = [138, 208, 278, 349][index];
        canvas.rounded_rect(
            Rect {
                x: 949,
                y: underline,
                width: 95,
                height: 2,
            },
            1,
            INK,
        );
    }

    // Level markers below the LCD.
    for (index, number) in (1..=9usize).enumerate() {
        canvas.text_centered(&number.to_string(), NUM_X[index], 527, SZ_NUM, 0x22242C);
    }
}

// -- Tilted dictionary badge ------------------------------------------------

const BADGE_CX: f32 = 946.0;
const BADGE_CY: f32 = 568.0;
const BADGE_DEG: f32 = 5.66;

/// Colour stops of the sticker face, positioned along the local u axis
/// (left to right across the tilted sticker).
const BADGE_STOPS: [(f32, u32); 13] = [
    (-98.0, 0xC8CC6E),
    (-90.0, 0xA8C973),
    (-80.0, 0x59B695),
    (-70.0, 0x09A4B7),
    (-55.0, 0x0097BD),
    (-30.0, 0x126CA6),
    (0.0, 0x214698),
    (30.0, 0x453390),
    (50.0, 0x5F288C),
    (60.0, 0x772B89),
    (70.0, 0x963386),
    (80.0, 0xB53A82),
    (95.0, 0xD9437F),
];

fn draw_badge(canvas: &mut Canvas) {
    let theta = BADGE_DEG.to_radians();
    let (sin, cos) = theta.sin_cos();

    // White sticker base with rounded corners.
    let outer_local = rounded_rect_points(103.0, 35.0, 19.0, 6);
    let outer = rotate_points(&outer_local, BADGE_CX, BADGE_CY, cos, sin);
    fill_polygon(canvas, &outer, 0xF4F1E6);

    // Rainbow gradient face.
    let face_local = rounded_rect_points(98.0, 30.0, 14.0, 6);
    let face = rotate_points(&face_local, BADGE_CX, BADGE_CY, cos, sin);
    fill_badge_face(canvas, &face, cos, sin);

    // Book emblem: dark spine, red cover and cream pages.
    let spine = rotate_points(
        &[
            (-90.4, -20.4),
            (-89.2, -20.4),
            (-59.6, 6.6),
            (-59.6, 20.5),
            (-61.4, 20.5),
            (-90.4, -7.5),
        ],
        BADGE_CX,
        BADGE_CY,
        cos,
        sin,
    );
    fill_polygon(canvas, &spine, 0x261829);

    let pages = rotate_points(
        &[
            (-57.4, 7.4),
            (-53.7, 5.4),
            (-6.8, 2.9),
            (-5.3, 3.2),
            (-5.3, 20.2),
            (-57.0, 20.5),
        ],
        BADGE_CX,
        BADGE_CY,
        cos,
        sin,
    );
    fill_polygon(canvas, &pages, 0xFFF8DC);
    let page_shade = rotate_points(
        &[
            (-57.4, 7.4),
            (-53.7, 5.4),
            (-6.8, 2.9),
            (-5.3, 3.2),
            (-5.3, 5.6),
            (-53.7, 8.0),
            (-57.4, 9.8),
        ],
        BADGE_CX,
        BADGE_CY,
        cos,
        sin,
    );
    fill_polygon(canvas, &page_shade, 0xE4D6A6);

    let cover = rotate_points(
        &[(-89.4, -20.4), (-42.5, -22.8), (-6.8, 2.8), (-53.7, 5.4)],
        BADGE_CX,
        BADGE_CY,
        cos,
        sin,
    );
    fill_polygon(canvas, &cover, 0xCD2B16);

    // Printed title. Glyphs are axis-aligned, so each character is placed
    // individually along the tilted baseline of the sticker.
    for (ch, x, y) in [('剑', 981, 561), ('桥', 999, 563)] {
        canvas.text_centered(&ch.to_string(), x, y, 20, WHITE);
    }
    for (index, ch) in "国际英语辞典".chars().enumerate() {
        let x = 948 + (index * 148) / 10;
        let y = 579 + (index * 3) / 2;
        canvas.text_centered(&ch.to_string(), x, y, 14, WHITE);
    }
}

/// Outline points of a rounded rectangle centred on the origin.
fn rounded_rect_points(hw: f32, hh: f32, radius: f32, steps: usize) -> Vec<(f32, f32)> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let r = radius.min(hw).min(hh);
    let corners = [
        (hw - r, -(hh - r), -FRAC_PI_2),
        (hw - r, hh - r, 0.0),
        (-(hw - r), hh - r, FRAC_PI_2),
        (-(hw - r), -(hh - r), PI),
    ];
    let mut points = Vec::with_capacity(corners.len() * (steps + 1));
    for (cx, cy, start) in corners {
        for step in 0..=steps {
            let angle = start + FRAC_PI_2 * step as f32 / steps as f32;
            points.push((cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    points
}

fn rotate_points(local: &[(f32, f32)], cx: f32, cy: f32, cos: f32, sin: f32) -> Vec<(f32, f32)> {
    local
        .iter()
        .map(|&(u, v)| (cx + u * cos - v * sin, cy + u * sin + v * cos))
        .collect()
}

/// Horizontal span covered by a polygon on the scanline at `y`.
fn scanline_span(poly: &[(f32, f32)], y: f32) -> Option<(f32, f32)> {
    let mut xs = Vec::new();
    for (index, &(x0, y0)) in poly.iter().enumerate() {
        let (x1, y1) = poly[(index + 1) % poly.len()];
        if (y0 <= y) != (y1 <= y) {
            let t = (y - y0) / (y1 - y0);
            xs.push(x0 + t * (x1 - x0));
        }
    }
    if xs.len() < 2 {
        return None;
    }
    xs.sort_by(|a, b| a.total_cmp(b));
    Some((xs[0], xs[xs.len() - 1]))
}

fn fill_polygon(canvas: &mut Canvas, poly: &[(f32, f32)], color: u32) {
    let min_y = poly.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let max_y = poly.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let top = min_y.floor().max(0.0) as usize;
    let bottom = max_y.ceil().max(0.0) as usize;
    for y in top..=bottom {
        let Some((left, right)) = scanline_span(poly, y as f32 + 0.5) else {
            continue;
        };
        let xa = left.ceil().max(0.0) as usize;
        let xb = right.floor().max(0.0) as usize;
        if xb > xa {
            canvas.rounded_rect(
                Rect {
                    x: xa,
                    y,
                    width: xb - xa,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

fn fill_badge_face(canvas: &mut Canvas, poly: &[(f32, f32)], cos: f32, sin: f32) {
    let min_y = poly.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let max_y = poly.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let top = min_y.floor().max(0.0) as usize;
    let bottom = max_y.ceil().max(0.0) as usize;
    for y in top..=bottom {
        let scan_y = y as f32 + 0.5;
        let Some((left, right)) = scanline_span(poly, scan_y) else {
            continue;
        };
        let xa = left.ceil().max(0.0) as usize;
        let xb = right.floor().max(0.0) as usize;
        let mut x = xa;
        while x < xb {
            let end = (x + 4).min(xb);
            let u0 = (x as f32 - BADGE_CX) * cos + (scan_y - BADGE_CY) * sin;
            let u1 = (end as f32 - BADGE_CX) * cos + (scan_y - BADGE_CY) * sin;
            let rect = Rect {
                x,
                y,
                width: end - x,
                height: 1,
            };
            if end - x == 1 {
                // A one-pixel gradient has zero span, so paint it flat.
                canvas.rounded_rect(rect, 0, badge_color((u0 + u1) / 2.0));
            } else {
                canvas.horizontal_gradient_rounded_rect(rect, 0, badge_color(u0), badge_color(u1));
            }
            x = end;
        }
    }
}

fn badge_color(u: f32) -> u32 {
    if u <= BADGE_STOPS[0].0 {
        return BADGE_STOPS[0].1;
    }
    for pair in BADGE_STOPS.windows(2) {
        let (u0, c0) = pair[0];
        let (u1, c1) = pair[1];
        if u <= u1 {
            let t = (u - u0) / (u1 - u0);
            let first = ((1.0 - t) * 1000.0) as u32;
            return mix(c0, c1, first, 1000 - first);
        }
    }
    BADGE_STOPS[BADGE_STOPS.len() - 1].1
}

fn draw_metal_button(canvas: &mut Canvas, region: Rect) {
    canvas.rounded_rect(
        Rect {
            x: region.x + 1,
            y: region.y + 2,
            ..region
        },
        11,
        0x5E6064,
    );
    canvas.rounded_rect(region, 11, 0x222326);
    let rim = Rect {
        x: region.x + 3,
        y: region.y + 3,
        width: region.width - 6,
        height: region.height - 8,
    };
    canvas.gradient_rounded_rect(rim, 8, 0xDFE1E5, 0x7E8186);
    let face = Rect {
        x: region.x + 6,
        y: region.y + 6,
        width: region.width - 12,
        height: region.height - 14,
    };
    canvas.gradient_rounded_rect(face, 6, 0xF4F5F7, 0xA8AAAF);
    canvas.rounded_rect(
        Rect {
            x: face.x + 5,
            y: face.y + 3,
            width: face.width - 10,
            height: 4,
        },
        2,
        0xFFFFFF,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    // Main ivory barrel.
    canvas.rounded_rect(
        Rect {
            x: 4,
            y: 702,
            width: 1078,
            height: 64,
        },
        26,
        0x8A7D68,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 6,
            y: 705,
            width: 1074,
            height: 59,
        },
        24,
        0xF4EFE5,
        0xCFC6B7,
    );
    // End caps.
    for (x, width) in [(6, 94), (986, 94)] {
        canvas.gradient_rounded_rect(
            Rect {
                x,
                y: 710,
                width,
                height: 54,
            },
            22,
            0xF3EFE7,
            0xD2CABD,
        );
    }
    // Long centre rod with its cream collar.
    canvas.rounded_rect(
        Rect {
            x: 398,
            y: 720,
            width: 462,
            height: 3,
        },
        1,
        0x3A3229,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 398,
            y: 723,
            width: 462,
            height: 15,
        },
        5,
        0xF2E4C9,
        0xC9A878,
    );
    canvas.rounded_rect(
        Rect {
            x: 398,
            y: 738,
            width: 462,
            height: 3,
        },
        1,
        0x7A5A34,
    );
    canvas.rounded_rect(
        Rect {
            x: 232,
            y: 711,
            width: 168,
            height: 44,
        },
        12,
        0xB8A98F,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 234,
            y: 713,
            width: 164,
            height: 40,
        },
        10,
        0xF7F2E8,
        0xD8CEBB,
    );
    canvas.gradient_rounded_rect(Rect::centered(228, 736, 14, 30), 4, 0xD9BE97, 0x9A7852);
    // Gold end drums.
    for x in [165usize, 929] {
        canvas.rounded_rect(Rect::centered(x, 738, 140, 56), 24, 0x6E5538);
        canvas.gradient_rounded_rect(Rect::centered(x, 738, 134, 50), 20, 0xE6CCA4, 0x8E6B47);
        canvas.rounded_rect(Rect::centered(x - 4, 731, 90, 8), 4, 0xF5E4C4);
    }
}

fn draw_latch(canvas: &mut Canvas) {
    // Soft shadow of the bracket on the silver plate.
    canvas.rounded_rect(Rect::centered(542, 56, 100, 7), 3, 0xA8A094);
    // Gold bracket frame with a recessed interior.
    canvas.gradient_rounded_rect(Rect::centered(542, 35, 100, 44), 10, 0xE8CBA0, 0x9A7850);
    canvas.gradient_rounded_rect(
        Rect {
            x: 498,
            y: 14,
            width: 88,
            height: 31,
        },
        8,
        0x2E2012,
        0x4A3320,
    );
    // Bright lower bar of the bracket.
    canvas.gradient_rounded_rect(
        Rect {
            x: 496,
            y: 43,
            width: 92,
            height: 9,
        },
        4,
        0xC7A576,
        0xF2DBB4,
    );
    // Ivory latch tab protruding above the frame.
    canvas.gradient_rounded_rect(
        Rect {
            x: 500,
            y: 6,
            width: 84,
            height: 33,
        },
        5,
        0xF7F2E8,
        0xDDD2BE,
    );
    canvas.rounded_rect(
        Rect {
            x: 506,
            y: 9,
            width: 70,
            height: 3,
        },
        1,
        0xFDFBF6,
    );
    canvas.rounded_rect(
        Rect {
            x: 502,
            y: 36,
            width: 80,
            height: 2,
        },
        1,
        0xC2B49C,
    );
    // Dark seam below the bracket.
    canvas.rounded_rect(Rect::centered(542, 54, 92, 4), 2, 0x5A4A35);
}

fn draw_keycap(canvas: &mut Canvas, region: Rect, top: u32, bottom: u32) -> Rect {
    canvas.rounded_rect(
        Rect {
            x: region.x + 1,
            y: region.y + 3,
            ..region
        },
        11,
        mix(CREAM, KEY_BORDER, 3, 1),
    );
    canvas.rounded_rect(region, 7, KEY_BORDER);
    let inset = Rect {
        x: region.x + 3,
        y: region.y + 3,
        width: region.width - 6,
        height: region.height - 7,
    };
    canvas.gradient_rounded_rect(inset, 5, top, bottom);
    canvas.rounded_rect(
        Rect {
            x: inset.x + 6,
            y: inset.y + 2,
            width: inset.width - 12,
            height: 2,
        },
        1,
        mix(top, WHITE, 5, 1),
    );
    inset
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;

    // Arrows and page keys.
    if let Some((icon, title, title_color)) = arrow_spec(def) {
        draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
        draw_arrow(canvas, region, icon, title, title_color);
        return;
    }

    match (def.drow, def.dcol) {
        (0, col @ 0..=6) => {
            draw_keycap(canvas, region, YELLOW_TOP, YELLOW_BOTTOM);
            canvas.text_centered(HOTKEY_LABELS[col as usize], cx, cy, 22, INK);
        }
        (3, 9) => {
            draw_keycap(canvas, region, 0xD3ECF1, CYAN_BOTTOM);
            canvas.text_centered("输入", cx - 8, cy - 9, 22, 0x16232A);
            canvas.text_centered("MR", cx + 13, cy + 10, SZ_KEY, BLUE_INK);
        }
        (5, 0) => {
            draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered("求助", cx, cy, SZ_INFO, ORANGE);
        }
        (5, 1) => {
            draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered("中英数", cx, cy, SZ_INFO, INK);
        }
        (5, 2) => {
            draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered("输入法", cx, cy, SZ_INFO, INK);
        }
        (5, 3) => {
            draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered("跳出", cx - 7, cy - 11, SZ_INFO, INK);
            canvas.text_centered("AC", cx + 12, cy + 10, SZ_KEY, ORANGE);
        }
        (5, 4) => {
            let (_, segment) = draw_purple_key(canvas, region);
            canvas.text_centered("符", region.x + 19, cy - 12, SZ_KEY, INK);
            canvas.text_centered("号", region.x + 19, cy + 6, SZ_KEY, INK);
            canvas.text_centered("0", segment.x + segment.width / 2, cy, 28, WHITE);
        }
        (5, 5) => {
            draw_purple_key(canvas, region);
            canvas.circle(region.x + 19, cy + 9, 3, INK);
            canvas.circle(region.x + 52, cy - 1, 3, WHITE);
        }
        (5, 6) => {
            draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered("空格", cx - 5, cy - 10, 20, INK);
            canvas.text_centered("=", cx + 12, cy + 13, SZ_NUM, BLUE_INK);
        }
        _ => {
            if let Some(digit) = numeric_digit(def) {
                let (_, segment) = draw_purple_key(canvas, region);
                canvas.text_centered(
                    def.label.split('/').next().unwrap_or(def.label),
                    region.x + region.width * 23 / 100,
                    cy,
                    28,
                    INK,
                );
                canvas.text_centered(digit, segment.x + segment.width / 2, cy, 28, WHITE);
            } else {
                draw_letter_key(canvas, def, region, cx, cy);
            }
        }
    }
    draw_superscript(canvas, def, region);
}

/// Keycap with the purple digit segment on the right half.
fn draw_purple_key(canvas: &mut Canvas, region: Rect) -> (Rect, Rect) {
    let inset = draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
    let seg_width = inset.width * 52 / 100;
    let segment = Rect {
        x: inset.x + inset.width - seg_width,
        y: inset.y + 1,
        width: seg_width,
        height: inset.height - 1,
    };
    canvas.gradient_rounded_rect(segment, 7, PURPLE_TOP, PURPLE_BOTTOM);
    canvas.gradient_rounded_rect(
        Rect {
            x: segment.x,
            y: segment.y,
            width: 4,
            height: segment.height,
        },
        0,
        PURPLE_TOP,
        PURPLE_BOTTOM,
    );
    (inset, segment)
}

fn draw_letter_key(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize) {
    draw_keycap(canvas, region, KEY_TOP, KEY_BOTTOM);
    let label = main_label(def);
    if let Some((sub, color)) = key_sublabel(def) {
        canvas.text_centered(label, region.x + region.width * 23 / 100, cy, 28, INK);
        canvas.text_centered(
            sub,
            region.x + region.width * 70 / 100,
            region.y + region.height * 60 / 100,
            SZ_INFO,
            color,
        );
    } else {
        canvas.text_centered(label, cx, cy, 28, INK);
    }
}

fn numeric_digit(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (2, 4..=6) => Some(["7", "8", "9"][(def.dcol - 4) as usize]),
        (3, 4..=6) => Some(["4", "5", "6"][(def.dcol - 4) as usize]),
        (4, 4..=6) => Some(["1", "2", "3"][(def.dcol - 4) as usize]),
        _ => None,
    }
}

fn main_label(def: &KeyDef) -> &'static str {
    match (def.drow, def.dcol) {
        (3, 9) => "输入",
        _ => def.label,
    }
}

fn key_sublabel(def: &KeyDef) -> Option<(&'static str, u32)> {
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
        _ => return None,
    };
    let color = if matches!((def.drow, def.dcol), (4, 3)) {
        RED_INK
    } else {
        BLUE_INK
    };
    Some((label, color))
}

fn draw_superscript(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let text = match (def.drow, def.dcol) {
        (2, 0) => "sin⁻¹",
        (2, 1) => "cos⁻¹",
        (2, 2) => "tan⁻¹",
        (2, 3) => "hyp",
        (2, 8) => "#",
        (2, 9) => {
            super::cc800::draw_handset(canvas, region.x + 55, region.y - 13);
            return;
        }
        (3, 0) => "10ˣ",
        (3, 1) => "eˣ",
        (3, 2) => "ʸ√x",
        (3, 3) => "x²",
        (3, 7) => "?",
        (3, 8) => "*",
        (4, 0) => ")",
        (4, 1) => "x!",
        (4, 2) => "° //”",
        _ => return,
    };
    canvas.text_centered(
        text,
        region.x + region.width / 2 + 18,
        region.y - 13,
        SZ_INFO,
        BLUE_INK,
    );
}

/// Arrow/page keys: icon kind, printed mark and mark color.
fn arrow_spec(def: &KeyDef) -> Option<(&'static str, &'static str, u32)> {
    match (def.drow, def.dcol) {
        (4, 7) => Some(("double-up", "税", INK)),
        (4, 8) => Some(("up", "−", BLUE_INK)),
        (4, 9) => Some(("double-down", "M−", BLUE_INK)),
        (5, 7) => Some(("back", "", BLUE_INK)),
        (5, 8) => Some(("down", "+", BLUE_INK)),
        (5, 9) => Some(("right", "M+", BLUE_INK)),
        _ => None,
    }
}

fn draw_arrow(canvas: &mut Canvas, region: Rect, icon: &str, title: &str, title_color: u32) {
    let cy = region.y + region.height / 2;
    match icon {
        "double-up" => {
            canvas.triangle(region.x + 21, cy - 9, 7, (0, -1), ORANGE);
            canvas.triangle(region.x + 21, cy + 5, 7, (0, -1), ORANGE);
            canvas.text_centered(title, region.x + 49, cy + 4, 22, title_color);
        }
        "up" => {
            canvas.triangle(region.x + 22, cy - 6, 8, (0, -1), ORANGE);
            canvas.text_centered(title, region.x + 50, cy + 4, SZ_NUM, title_color);
        }
        "double-down" => {
            canvas.triangle(region.x + 23, cy - 7, 7, (0, 1), ORANGE);
            canvas.triangle(region.x + 23, cy + 6, 7, (0, 1), ORANGE);
            canvas.text_centered(title, region.x + 50, cy + 4, SZ_INFO, title_color);
        }
        "back" => {
            canvas.rounded_rect(Rect::centered(region.x + 23, cy, 4, 20), 2, ORANGE);
            canvas.triangle(region.x + 36, cy, 9, (-1, 0), ORANGE);
        }
        "down" => {
            canvas.triangle(region.x + 22, cy - 4, 7, (0, 1), ORANGE);
            canvas.text_centered(title, region.x + 50, cy + 5, SZ_NUM, title_color);
        }
        "right" => {
            canvas.triangle(region.x + 22, cy - 4, 8, (1, 0), ORANGE);
            canvas.text_centered(title, region.x + 50, cy + 5, SZ_INFO, title_color);
        }
        _ => {}
    }
}
