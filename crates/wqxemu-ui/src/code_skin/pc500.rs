//! PC500 code-drawn device skin (device-shell preview only).
//!
//! A blue clamshell whose LCD sits on the inside of the lid behind a dark
//! navy printed panel, with a star field and a beige signature plate on the
//! right. A barrel hinge joins the lid to the keypad deck: two rows of soft
//! legend keys, pink pill keys with a cluster of grey round function keys,
//! an arc-shaped speaker grille and a 10x4 grey keypad with yellow number
//! bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK_WHITE: u32 = 0xF4F6FB;
const PANEL: u32 = 0x192E4D;
const GLASS: u32 = 0xA5B69B;
const BRAND: u32 = 0x63B6BE;
const SUP: u32 = 0xDCE3F0;
const KEY_EDGE: u32 = 0x08080B;
const KEY_TOP: u32 = 0x969CA3;
const KEY_BOTTOM: u32 = 0x474951;
const KEYCAP_TOP: u32 = 0xE6E9D6;
const KEYCAP_BOTTOM: u32 = 0xB6BEAF;
const KEYCAP_INK: u32 = 0x1B2338;
const PINK_TOP: u32 = 0xC3637D;
const PINK_BOTTOM: u32 = 0x9A4160;
const ONOFF_TOP: u32 = 0xDCE0CD;
const ONOFF_BOTTOM: u32 = 0xB9BFA8;
const BEIGE: u32 = 0xD9D1BE;
const STAR: u32 = 0x25406D;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [88, 189, 290, 391, 491, 593, 693, 794, 895, 996];
const ROWS: [usize; 4] = [1044, 1137, 1230, 1323];
const KEY_WIDTH: usize = 66;
const KEY_HEIGHT: usize = 55;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
    super::pc_keypad::captions(canvas, wqxemu_core::MachineModel::Pc500, COLUMNS, ROWS, SUP);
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

/// Silhouette of the whole device: row -> (left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (23, 491, 599),
    (26, 282, 803),
    (29, 182, 903),
    (32, 110, 975),
    (35, 80, 1005),
    (38, 70, 1015),
    (41, 61, 1024),
    (44, 54, 1031),
    (47, 49, 1037),
    (50, 44, 1042),
    (53, 40, 1046),
    (56, 36, 1050),
    (59, 33, 1053),
    (62, 30, 1056),
    (65, 27, 1058),
    (68, 25, 1061),
    (71, 23, 1063),
    (74, 21, 1065),
    (77, 19, 1066),
    (80, 18, 1068),
    (83, 16, 1069),
    (86, 15, 1071),
    (89, 14, 1072),
    (92, 13, 1073),
    (95, 12, 1074),
    (98, 12, 1075),
    (101, 11, 1075),
    (104, 10, 1077),
    (107, 10, 1076),
    (110, 9, 1077),
    (113, 8, 1077),
    (116, 9, 1078),
    (119, 9, 1078),
    (120, 9, 1078),
    (140, 8, 1078),
    (160, 8, 1078),
    (180, 8, 1078),
    (200, 8, 1078),
    (220, 8, 1078),
    (240, 8, 1078),
    (260, 8, 1078),
    (280, 8, 1078),
    (300, 8, 1078),
    (320, 8, 1078),
    (340, 8, 1078),
    (360, 8, 1078),
    (380, 8, 1078),
    (400, 8, 1078),
    (420, 8, 1078),
    (440, 8, 1078),
    (460, 8, 1078),
    (480, 8, 1078),
    (500, 8, 1078),
    (520, 8, 1078),
    (540, 8, 1078),
    (560, 8, 1078),
    (580, 8, 1078),
    (600, 8, 1078),
    (620, 8, 1078),
    (640, 8, 1078),
    (660, 9, 1079),
    (663, 9, 1078),
    (666, 8, 1077),
    (669, 9, 1077),
    (672, 9, 1076),
    (675, 10, 1076),
    (678, 11, 1075),
    (681, 11, 1075),
    (684, 12, 1073),
    (687, 14, 1072),
    (690, 15, 1071),
    (693, 17, 1069),
    (696, 19, 1068),
    (699, 20, 1066),
    (702, 23, 1064),
    (705, 26, 1061),
    (708, 30, 1059),
    (711, 34, 1055),
    (714, 39, 1051),
    (717, 45, 1048),
    (720, 55, 1042),
    (723, 131, 1032),
    (726, 62, 1027),
    (729, 51, 1037),
    (732, 42, 1045),
    (735, 36, 1051),
    (738, 32, 1056),
    (741, 28, 1059),
    (744, 25, 1062),
    (747, 22, 1065),
    (750, 20, 1067),
    (753, 18, 1069),
    (756, 16, 1070),
    (759, 15, 1072),
    (760, 14, 1072),
    (800, 8, 1079),
    (840, 7, 1080),
    (880, 6, 1081),
    (920, 5, 1082),
    (960, 5, 1082),
    (1000, 4, 1083),
    (1040, 3, 1083),
    (1080, 3, 1083),
    (1120, 4, 1083),
    (1160, 5, 1082),
    (1200, 5, 1082),
    (1240, 6, 1081),
    (1280, 7, 1080),
    (1320, 8, 1079),
    (1360, 12, 1073),
    (1396, 36, 1047),
    (1398, 39, 1045),
    (1400, 42, 1040),
    (1402, 45, 1038),
    (1404, 49, 1034),
    (1406, 53, 1028),
    (1408, 58, 1024),
    (1410, 64, 1018),
    (1412, 72, 1010),
    (1414, 87, 998),
    (1416, 131, 947),
    (1418, 194, 873),
    (1420, 288, 773),
    (1422, 495, 590),
    (1424, 496, 589),
    (1426, 496, 588),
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
    (24, 0xE4E5E6),
    (30, 0x6D7791),
    (36, 0x314262),
    (44, 0x5B6975),
    (52, 0x5F6E87),
    (70, 0x617089),
    (80, 0x62718A),
    (95, 0x5E6E87),
    (300, 0x5E6E87),
    (450, 0x5A6A83),
    (500, 0x586982),
    (650, 0x586982),
    (688, 0x556480),
    (696, 0x293654),
    (704, 0x2B3651),
    (712, 0x1E2944),
    (720, 0x565B75),
    (730, 0x2A3654),
    (740, 0x191C2F),
    (750, 0x030713),
    (756, 0x020614),
    (764, 0x2D334F),
    (772, 0x323954),
    (780, 0x2A3049),
    (790, 0x2B314A),
    (800, 0x2D344E),
    (900, 0x2D3551),
    (1000, 0x2C344F),
    (1100, 0x2A324D),
    (1200, 0x2A314C),
    (1300, 0x2B334D),
    (1360, 0x272F49),
    (1400, 0x232A45),
    (1416, 0x252A38),
    (1424, 0x3A3F4A),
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

/// Filled five-pointed star built from fan triangles.
fn star_fill(canvas: &mut Canvas, cx: i32, cy: i32, outer: i32, color: u32) {
    let inner = outer * 42 / 100;
    let mut points = [(0i32, 0i32); 10];
    for (index, slot) in points.iter_mut().enumerate() {
        let radius = if index % 2 == 0 { outer } else { inner };
        // Start at the top point and step clockwise.
        let angle = -std::f32::consts::FRAC_PI_2 + index as f32 * std::f32::consts::PI / 5.0;
        *slot = (
            cx + (radius as f32 * angle.cos()) as i32,
            cy + (radius as f32 * angle.sin()) as i32,
        );
    }
    for index in 0..10 {
        let (ax, ay) = points[index];
        let (bx, by) = points[(index + 1) % 10];
        for step in 0..=14 {
            let x = ax + (bx - ax) * step / 14;
            let y = ay + (by - ay) * step / 14;
            canvas.line(
                cx.max(0) as usize,
                cy.max(0) as usize,
                x.max(0) as usize,
                y.max(0) as usize,
                3,
                color,
            );
        }
    }
}

/// Outlined five-pointed star.
fn star_outline(canvas: &mut Canvas, cx: i32, cy: i32, outer: i32, thickness: usize, color: u32) {
    let inner = outer * 42 / 100;
    let mut points = [(0i32, 0i32); 10];
    for (index, slot) in points.iter_mut().enumerate() {
        let radius = if index % 2 == 0 { outer } else { inner };
        let angle = -std::f32::consts::FRAC_PI_2 + index as f32 * std::f32::consts::PI / 5.0;
        *slot = (
            cx + (radius as f32 * angle.cos()) as i32,
            cy + (radius as f32 * angle.sin()) as i32,
        );
    }
    for index in 0..10 {
        let (ax, ay) = points[index];
        let (bx, by) = points[(index + 1) % 10];
        canvas.line(
            ax.max(0) as usize,
            ay.max(0) as usize,
            bx.max(0) as usize,
            by.max(0) as usize,
            thickness,
            color,
        );
    }
}

/// Scanline-filled ellipse.
fn ellipse(canvas: &mut Canvas, cx: usize, cy: usize, rx: usize, ry: usize, color: u32) {
    for dy in 0..=ry {
        for sign in [0isize, 1] {
            let y = if sign == 0 {
                cy + dy
            } else {
                cy.saturating_sub(dy)
            };
            if dy == 0 && sign == 1 {
                continue;
            }
            let t = dy as f32 / ry as f32;
            if t > 1.0 {
                continue;
            }
            let half = (rx as f32 * (1.0 - t * t).sqrt()) as usize;
            if half == 0 {
                continue;
            }
            canvas.rounded_rect(
                Rect {
                    x: cx - half,
                    y,
                    width: half * 2,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 24..=1426usize {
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

    // Metallic latch clip on the top edge.
    canvas.gradient_rounded_rect(
        Rect {
            x: 505,
            y: 27,
            width: 80,
            height: 21,
        },
        6,
        0xA8A093,
        0x837E6E,
    );
    canvas.rounded_rect(
        Rect {
            x: 500,
            y: 48,
            width: 90,
            height: 3,
        },
        1,
        0x212329,
    );
}

pub(super) fn stars(canvas: &mut Canvas, color: u32) {
    for (x, y, r, w) in [
        (945, 194, 72, 5),
        (1003, 306, 50, 5),
        (940, 376, 52, 9),
        (886, 467, 50, 7),
        (816, 490, 48, 4),
        (722, 512, 32, 5),
    ] {
        star_outline(canvas, x, y, r, w, color);
    }
    for (x, y, r) in [(1008, 100, 32), (998, 449, 33), (614, 647, 24)] {
        star_fill(canvas, x, y, r, color);
    }
}

pub(super) fn grille(canvas: &mut Canvas, cy: usize) {
    for row in 0..8 {
        for col in 0..6 {
            let x = 845 + col * 36 + row % 2 * 17;
            let y = cy + row * 22;
            if (1060 - x) * (1060 - x) + (row * 22) * (row * 22) < 230 * 230 {
                canvas.circle(x, y, 8, 0x454957);
                canvas.circle(x, y - 1, 7, 0x0C0F19);
            }
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    super::pc500::stars(canvas, STAR);
    // Dark navy printed panel that carries the LCD window.
    canvas.rounded_rect(
        Rect {
            x: 47,
            y: 88,
            width: 836,
            height: 379,
        },
        22,
        PANEL,
    );

    // Weekday strip above the screen.
    for (index, cx) in [477usize, 518, 558, 600, 640, 681, 721]
        .into_iter()
        .enumerate()
    {
        let label = ["日", "一", "二", "三", "四", "五", "六"][index];
        canvas.text_centered(label, cx, 112, 20, INK_WHITE);
    }

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 130,
            y: 153,
            width: 668,
            height: 262,
        },
        4,
        0x252A29,
    );
    canvas.rounded_rect(screen, 3, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 18,
        },
        3,
        0x6E7E6C,
        GLASS,
    );

    // Number ruler under the screen.
    for (index, cx) in [271usize, 342, 413, 485, 556, 628, 700]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 437, 20, INK_WHITE);
    }

    // Three round function keys on the right of the panel.
    for (index, (cx, cy, label)) in [
        (860usize, 156usize, "同义"),
        (860, 238, "反义"),
        (860, 320, "时态"),
    ]
    .into_iter()
    .enumerate()
    {
        canvas.text_centered(label, 821, cy, 16, INK_WHITE);
        canvas.circle(cx, cy, 15, 0xFBFBF6);
        canvas.text_centered(&format!("F{}", index + 1), cx, cy, 16, INK_WHITE);
    }

    // Star print on the light-blue right side of the lid.
    // Brand block: cyan brush script plus the model digits.
    canvas.text_centered_italic("文曲星", 163, 578, 68, BRAND);
    canvas.text_centered("PC", 282, 580, 46, 0xF0F3F9);
    canvas.text_centered("500", 353, 587, 32, 0xE4E8F0);

    // Beige signature plate.
    ellipse(canvas, 788, 585, 222, 50, BEIGE);
    canvas.text_centered("签名档", 940, 585, 20, 0xFAFAF4);
}

fn draw_base(canvas: &mut Canvas) {
    super::pc500::grille(canvas, 785);
    // Feature labels under the lid edge: 汉英 / 记事 / ...
    for (label, cx) in [
        ("汉英", 113usize),
        ("记事", 224),
        ("换算", 334),
        ("测验", 445),
        ("游戏", 555),
        ("其它", 665),
    ] {
        canvas.text_centered(label, cx, 817, 16, 0xCBD1DF);
    }
    // Soft legend keycaps.
    for (label, cx) in [
        ("英汉", 113usize),
        ("名片", 224),
        ("计算", 334),
        ("提醒", 444),
        ("资料", 555),
        ("时间", 665),
    ] {
        canvas.rounded_rect(Rect::centered(cx, 856, 81, 37), 9, KEYCAP_TOP);
        canvas.gradient_rounded_rect(
            Rect::centered(cx, 857, 79, 34),
            8,
            KEYCAP_TOP,
            KEYCAP_BOTTOM,
        );
        canvas.text_centered(label, cx, 856, 20, KEYCAP_INK);
    }
    // Labels above the grey round function keys.
    for (label, cx) in [
        ("插入", 429usize),
        ("删除", 510),
        ("查找", 590),
        ("修改", 671),
    ] {
        canvas.text_centered(label, cx, 911, 16, 0xCBD1DF);
    }
    // Pink pill keys.
    for (label, cx) in [("发音", 113usize), ("报时", 224), ("快捷", 334)] {
        canvas.rounded_rect(Rect::centered(cx, 948, 81, 32), 16, 0x0F1220);
        canvas.gradient_rounded_rect(Rect::centered(cx, 948, 77, 28), 14, PINK_TOP, PINK_BOTTOM);
        canvas.text_centered(label, cx, 948, 16, INK_WHITE);
    }
    // Round function keys on the deck.
    for (index, cx) in [429usize, 510, 590, 671].into_iter().enumerate() {
        canvas.circle(cx, 948, 24, 0x1D2030);
        canvas.circle(cx, 948, 21, 0x969BA2);
        canvas.circle(cx, 946, 19, 0x53585F);
        canvas.text_centered(&format!("F{}", index + 1), cx, 948, 16, INK_WHITE);
    }
    // ON/OFF key and its printed caption.
    canvas.rounded_rect(Rect::centered(777, 908, 60, 30), 8, 0x1A1C22);
    canvas.gradient_rounded_rect(Rect::centered(777, 908, 56, 26), 7, ONOFF_TOP, ONOFF_BOTTOM);
    canvas.text_centered("ON/OFF", 777, 952, 16, INK_WHITE);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    canvas.rounded_rect(region, 13, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 11, KEY_TOP, KEY_BOTTOM);
    super::pc_keypad::draw(
        canvas,
        wqxemu_core::MachineModel::Pc500,
        region,
        def.drow,
        def.dcol,
    );
}
