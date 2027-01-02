//! PC120 code-drawn device skin (device-shell preview only).
//!
//! A tall clamshell: the inside of the lid carries the printed PC-120
//! function chart (blue section blocks, a tree diagram on the left and five
//! paragraphs on the right), a barrel hinge, then the base with the brand
//! title, the gold-framed green LCD, four diagonal capsule keys, the GLOBAL
//! VIEW wordmark and a 9x4 navy keypad with teal numeric bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK: u32 = 0xD6D9DB;
const INK_WHITE: u32 = 0xF2F4F4;
const INK_TITLE: u32 = 0xFFEDC5;
const INK_GREEN: u32 = 0x8BE0AC;
const INK_CYAN: u32 = 0x5CE8DC;
const INK_PINK: u32 = 0xC25A76;
const CAPTION: u32 = 0x7AF8D2;
const BLUE_BOX: u32 = 0x6884AC;
const TREE_LINE: u32 = 0x7C8488;
const LCD_FRAME: u32 = 0xF8E7B8;
const GLASS: u32 = 0xA3B49A;
const KEY_EDGE: u32 = 0x0A0A0F;
const KEY_TOP: u32 = 0x404049;
const KEY_BOTTOM: u32 = 0x19191E;
const PINK_TOP: u32 = 0xCE748A;
const PINK_BOTTOM: u32 = 0x76334A;
const BUBBLE: u32 = 0x35C8C0;
const BUBBLE_INK: u32 = 0x0E3532;
const CAPSULE: u32 = 0x86A9D2;
const CAPSULE_LIGHT: u32 = 0xB9D6F7;
const CAPSULE_INK: u32 = 0x16324E;

/// Keypad grid: nine columns and four rows.
const COLUMNS: [usize; 9] = [97, 209, 320, 431, 543, 654, 765, 877, 988];
const ROWS: [usize; 4] = [1108, 1184, 1260, 1336];
const KEY_WIDTH: usize = 86;
const KEY_HEIGHT: usize = 60;

/// Four diagonal capsule keys beside the LCD.
const DIAMONDS: [(usize, usize); 4] = [(825, 855), (951, 855), (825, 944), (951, 944)];
const DIAMOND_LABELS: [(&str, &str); 4] = [
    ("換算", "計算"),
    ("漢英", "英漢"),
    ("其他", "時間"),
    ("遊戲", "電話"),
];
const DIAMOND_ANGLE: f32 = -31.0;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid_print(canvas);
    draw_base(canvas, screen);
    draw_captions(canvas);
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
    (23, 452, 634),
    (24, 387, 702),
    (25, 343, 747),
    (26, 307, 783),
    (28, 246, 846),
    (30, 196, 897),
    (31, 175, 919),
    (32, 154, 950),
    (33, 134, 958),
    (34, 125, 967),
    (36, 113, 979),
    (40, 97, 995),
    (46, 80, 1010),
    (52, 71, 1022),
    (59, 61, 1032),
    (69, 50, 1043),
    (81, 40, 1052),
    (103, 29, 1064),
    (125, 21, 1070),
    (135, 20, 1073),
    (152, 17, 1074),
    (162, 18, 1074),
    (168, 16, 1075),
    (232, 14, 1077),
    (241, 12, 1079),
    (336, 9, 1080),
    (453, 9, 1080),
    (519, 12, 1079),
    (569, 13, 1075),
    (624, 17, 1073),
    (646, 19, 1070),
    (659, 24, 1066),
    (674, 33, 1057),
    (680, 39, 1052),
    (686, 46, 1045),
    (693, 56, 1033),
    (697, 68, 1022),
    (699, 79, 1015),
    (700, 82, 1007),
    (701, 155, 939),
    (719, 155, 939),
    (720, 152, 943),
    (721, 92, 1008),
    (722, 82, 1017),
    (724, 71, 1028),
    (728, 59, 1038),
    (735, 46, 1048),
    (739, 40, 1052),
    (749, 31, 1061),
    (762, 23, 1066),
    (779, 18, 1071),
    (790, 18, 1073),
    (838, 13, 1075),
    (929, 8, 1079),
    (943, 9, 1079),
    (952, 7, 1080),
    (1024, 6, 1082),
    (1155, 6, 1081),
    (1254, 7, 1076),
    (1327, 12, 1071),
    (1344, 17, 1068),
    (1364, 25, 1059),
    (1377, 35, 1050),
    (1385, 42, 1041),
    (1392, 52, 1032),
    (1399, 65, 1017),
    (1402, 73, 1007),
    (1403, 76, 1006),
    (1405, 82, 995),
    (1406, 86, 986),
    (1407, 92, 962),
    (1408, 99, 934),
    (1409, 117, 906),
    (1410, 155, 876),
    (1414, 289, 763),
    (1416, 360, 703),
    (1419, 461, 620),
    (1420, 484, 598),
    (1425, 485, 598),
    (1426, 490, 590),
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

/// Body colour by row (rim, bevels, hinge barrel and base shading).
const BODY_STOPS: &[(u16, u32)] = &[
    (23, 0xB3B5B7),
    (25, 0x767A7F),
    (28, 0x5C5F64),
    (31, 0x282A2D),
    (33, 0x0E1010),
    (46, 0x101112),
    (48, 0x252526),
    (52, 0x2C2F30),
    (60, 0x373B3D),
    (70, 0x414548),
    (80, 0x494D50),
    (90, 0x4F5256),
    (100, 0x525759),
    (104, 0x4E5054),
    (105, 0x262429),
    (110, 0x4C5054),
    (596, 0x4D5154),
    (598, 0x2A292E),
    (602, 0x4E5256),
    (615, 0x505458),
    (624, 0x565A5D),
    (632, 0x606367),
    (642, 0x64696D),
    (651, 0x64686D),
    (655, 0x676B6E),
    (658, 0x060808),
    (662, 0x191C1D),
    (666, 0x3E4144),
    (670, 0x505356),
    (674, 0x96999D),
    (677, 0x9B9EA2),
    (679, 0x66686E),
    (682, 0x3B3D40),
    (685, 0x1E2122),
    (690, 0x1C1E1F),
    (696, 0x202425),
    (700, 0x252829),
    (703, 0x2A2D2E),
    (706, 0x313435),
    (710, 0x323739),
    (715, 0x4A4E4F),
    (720, 0x707176),
    (723, 0x8C9091),
    (726, 0x8F9194),
    (730, 0x7F8285),
    (738, 0x3C4044),
    (745, 0x4D5154),
    (758, 0x4D5154),
    (762, 0x6E7276),
    (768, 0x4B4F53),
    (771, 0x383C3E),
    (777, 0x42464A),
    (783, 0x4C5054),
    (787, 0x323437),
    (790, 0x202226),
    (800, 0x1E2026),
    (815, 0x16191D),
    (835, 0x111418),
    (860, 0x14171B),
    (880, 0x15171B),
    (900, 0x181A1E),
    (920, 0x16181C),
    (940, 0x191A1E),
    (960, 0x1A1B1F),
    (980, 0x1D1D22),
    (1000, 0x1F1F24),
    (1020, 0x222126),
    (1034, 0x242328),
    (1037, 0x131318),
    (1041, 0x464A4E),
    (1050, 0x494D51),
    (1100, 0x494D51),
    (1200, 0x484C50),
    (1300, 0x464A4E),
    (1360, 0x474B4E),
    (1370, 0x464A4D),
    (1380, 0x4A4E51),
    (1383, 0x525759),
    (1386, 0x2D3032),
    (1389, 0x484C4E),
    (1392, 0x606466),
    (1396, 0x414446),
    (1400, 0x24282A),
    (1404, 0x2B2F2F),
    (1406, 0x474B4D),
    (1410, 0x34373A),
    (1414, 0x313336),
    (1420, 0x303233),
    (1426, 0x2E3031),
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

fn draw_shell(canvas: &mut Canvas) {
    for y in 23..=1426usize {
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

    // Top latch tab on the lid edge.
    canvas.rounded_rect(
        Rect {
            x: 527,
            y: 27,
            width: 58,
            height: 22,
        },
        7,
        0x5F6468,
    );

    // Dark panel of the lid.
    canvas.rounded_rect(
        Rect {
            x: 105,
            y: 106,
            width: 878,
            height: 492,
        },
        20,
        0x383D42,
    );
}

fn ink_top(text: &str, size: u8) -> Option<i32> {
    text.chars()
        .filter_map(|ch| super::font::glyph(ch, size))
        .map(|glyph| glyph.y_offset)
        .min()
}

fn ink_bottom(text: &str, size: u8) -> i32 {
    text.chars()
        .filter_map(|ch| super::font::glyph(ch, size))
        .map(|glyph| glyph.y_offset + glyph.height as i32)
        .max()
        .unwrap_or(0)
}

/// Draw `text` with its left edge at `x`, vertically centred on `center_y`.
fn text_left(canvas: &mut Canvas, text: &str, x: i32, center_y: i32, size: u8, color: u32) {
    let Some(top) = ink_top(text, size) else {
        return;
    };
    let bottom = ink_bottom(text, size);
    let baseline = center_y - (top + bottom) / 2;
    let mut pen = x;
    for ch in text.chars() {
        if matches!(ch, '◀' | '▶' | '▲' | '▼') {
            let dir = match ch {
                '◀' => (-1, 0),
                '▶' => (1, 0),
                '▲' => (0, -1),
                _ => (0, 1),
            };
            canvas.triangle((pen + 8) as usize, center_y as usize, 7, dir, color);
            pen += 16;
        } else {
            canvas.draw_text(&ch.to_string(), pen, baseline, size, color);
            pen += super::text_width(&ch.to_string(), size);
        }
    }
}

/// Horizontal rule used as a section divider on the lid print.
fn divider(canvas: &mut Canvas, y: usize) {
    canvas.rounded_rect(
        Rect {
            x: 558,
            y,
            width: 406,
            height: 4,
        },
        0,
        BLUE_BOX,
    );
}

fn blue_box(canvas: &mut Canvas, x: usize, y: usize, width: usize, height: usize, label: &str) {
    canvas.rounded_rect(
        Rect {
            x,
            y,
            width,
            height,
        },
        4,
        BLUE_BOX,
    );
    canvas.text_centered(label, x + width / 2, y + height / 2, 20, INK_WHITE);
}

/// Tree boxes on the left half of the lid: (label, top, bottom).
const TREE_BOXES: &[(&str, usize, usize)] = &[
    ("计 算", 174, 201),
    ("字 典", 225, 251),
    ("时间及杂项", 261, 287),
    ("电话及游戏", 296, 322),
    ("英文单字练习", 375, 401),
    ("唐诗宋词", 420, 446),
    ("系统设置", 464, 490),
    ("电话区号和邮编", 508, 535),
    ("杂项子功能", 552, 578),
];

/// Leaf rows of the chart: (text, centre y).
const LEAVES: &[(&str, usize)] = &[
    ("计算器", 165),
    ("进制换算", 180),
    ("单位换算", 195),
    ("汇率换算", 211),
    ("英汉字典", 231),
    ("汉英字典", 246),
    ("时间显示", 267),
    ("杂项", 282),
    ("电话簿", 301),
    ("游戏", 317),
    ("闹钟设置", 388),
    ("时间设置", 408),
    ("日期设置", 428),
    ("时区设置", 448),
    ("按键声音设置", 468),
    ("整点报时设置", 487),
    ("电话密码设置", 507),
    ("自动关机时间设置", 527),
    ("测验音量设置", 547),
    ("时间格式设置", 567),
];

/// Span of the leaf rows attached to each tree box: (top index, bottom index).
const LEAF_GROUPS: &[(usize, usize)] = &[(0, 3), (4, 5), (6, 7), (8, 9), (10, 19)];

fn draw_lid_print(canvas: &mut Canvas) {
    // Section headings and dividers on the right half.
    blue_box(canvas, 405, 126, 143, 27, "英汉字典功能");
    blue_box(canvas, 405, 205, 143, 28, "汉英字典功能");
    blue_box(canvas, 405, 309, 143, 28, "计算功能");
    blue_box(canvas, 405, 367, 143, 28, "换算功能");
    blue_box(canvas, 405, 471, 143, 28, "电话功能");
    for y in [202, 305, 362, 467, 524] {
        divider(canvas, y);
    }

    for (text, y) in [
        ("按 ON/OFF 键，然后按 英汉 键。", 139),
        ("输入一个单字（按 ◀= 键消除输错字符）。", 162),
        ("按 输入 键，即可看到该单字的释义。", 186),
        ("按 ON/OFF 键，然后按 英汉 键两次。", 218),
        ("输入一个汉字的拼音，按 输入 键，再按数字键从", 242),
        ("所显示的一排字中选择所需的字。", 266),
        ("按 输入 键，即可找到相应的英文单字。", 289),
        ("按 ON/OFF 键，然后按 计算 键。", 323),
        ("输入一个计算公式后按 ◀= 键或 输入 键。", 346),
        ("按 ON/OFF 键，然后按 计算 键两次。", 381),
        ("选择单位换算或汇率换算。", 404),
        ("按 ◀=、▶M+ 键或 输入 键选择换算方向。", 428),
        ("按 ▼+ 或 ▲− 键选择换算单位。", 451),
        ("按 ON/OFF 键，然后按 电话 键。", 485),
        ("输入名字和电话，按 输入 键确认。", 508),
    ] {
        if text.starts_with('所') {
            text_left(canvas, text, 576, y, 16, INK);
        } else {
            canvas.circle(568, y as usize, 7, INK_WHITE);
            text_left(canvas, text, 580, y, 16, INK);
        }
    }
    text_left(
        canvas,
        "〈查找〉状态下，按 输入 键浏览，之后按 Z 键增加记录，按 S 键删除记录。",
        427,
        555,
        16,
        INK,
    );

    canvas.circle(412, 555, 7, INK_WHITE);
    // Tree headings.
    blue_box(canvas, 120, 127, 144, 27, "PC-120功能");
    blue_box(canvas, 120, 332, 144, 28, "杂 项");

    // Trunk and the horizontal arms from the trunk to each box.
    canvas.rounded_rect(
        Rect {
            x: 135,
            y: 154,
            width: 2,
            height: 412,
        },
        0,
        TREE_LINE,
    );
    for (_, top, bottom) in TREE_BOXES {
        let center = (top + bottom) / 2;
        canvas.rounded_rect(
            Rect {
                x: 136,
                y: center,
                width: 14,
                height: 2,
            },
            0,
            TREE_LINE,
        );
    }

    // Boxes with their captions.
    for (label, top, bottom) in TREE_BOXES {
        let height = bottom - top + 2;
        canvas.rounded_rect(
            Rect {
                x: 149,
                y: *top,
                width: 108,
                height,
            },
            0,
            TREE_LINE,
        );
        canvas.rounded_rect(
            Rect {
                x: 151,
                y: *top + 2,
                width: 104,
                height: height - 4,
            },
            0,
            0x383D42,
        );
        canvas.text_centered(label, 203, (*top + *bottom) / 2, 14, INK);
    }

    // Leaf rows and their brackets.
    for (index, (text, y)) in LEAVES.iter().enumerate() {
        text_left(canvas, text, 282, *y as i32, 12, INK);
        canvas.rounded_rect(
            Rect {
                x: 270,
                y: *y,
                width: 10,
                height: 1,
            },
            0,
            TREE_LINE,
        );
        let _ = index;
    }
    for (first, last) in LEAF_GROUPS {
        let top = LEAVES[*first].1;
        let bottom = LEAVES[*last].1;
        canvas.rounded_rect(
            Rect {
                x: 269,
                y: top,
                width: 2,
                height: bottom - top + 1,
            },
            0,
            TREE_LINE,
        );
        // Arm from the box to the bracket, at the box's centre row.
        let center = (top + bottom) / 2;
        canvas.rounded_rect(
            Rect {
                x: 256,
                y: center,
                width: 14,
                height: 2,
            },
            0,
            TREE_LINE,
        );
    }

    // Title bar of the base: brand, sub-title, weekday strip.
    canvas.text_centered("文曲星", 166, 805, 34, INK_TITLE);
    canvas.text_centered("電子字典", 291, 807, 24, INK_GREEN);
    for (index, text) in ["日", "一", "二", "三", "四", "五", "六"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(
            text,
            [410, 455, 500, 545, 591, 636, 681][index],
            810,
            16,
            INK_WHITE,
        );
    }
}

fn draw_base(canvas: &mut Canvas, screen: Rect) {
    // Pinstripes across the black control panel.
    let mut index = 0usize;
    loop {
        let y = 792 + (index as f64 * 10.62) as usize;
        if y > 1024 {
            break;
        }
        canvas.rounded_rect(
            Rect {
                x: 52,
                y,
                width: 983,
                height: 1,
            },
            0,
            0x343439,
        );
        index += 1;
    }

    // Gold hairline frame, the dark recess and the green glass.
    canvas.rounded_rect(
        Rect {
            x: 70,
            y: 824,
            width: 678,
            height: 187,
        },
        12,
        LCD_FRAME,
    );
    canvas.rounded_rect(
        Rect {
            x: 73,
            y: 827,
            width: 672,
            height: 181,
        },
        9,
        0x1A1C20,
    );
    canvas.rounded_rect(
        Rect {
            x: 82,
            y: 825,
            width: 641,
            height: 184,
        },
        6,
        0x090A0B,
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
        0x383E3C,
        GLASS,
    );

    // Number ruler under the screen bezel.
    for (index, x) in [150usize, 224, 298, 372, 446, 521, 595]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 1019, 14, INK_WHITE);
    }

    // GLOBAL VIEW and the model plate.
    canvas.text_centered("GLOBAL VIEW", 857, 1016, 20, INK_WHITE);
    canvas.text_centered("PC-120", 970, 1016, 20, INK_TITLE);

    // Four diagonal capsule keys with their captions.
    for (index, (cx, cy)) in DIAMONDS.into_iter().enumerate() {
        let (caption, label) = DIAMOND_LABELS[index];
        let theta = DIAMOND_ANGLE.to_radians();
        let (sin, cos) = (theta.sin(), theta.cos());
        let half = 52.0f32;
        let (x0, y0) = (
            (cx as f32 - cos * half) as usize,
            (cy as f32 - sin * half) as usize,
        );
        let (x1, y1) = (
            (cx as f32 + cos * half) as usize,
            (cy as f32 + sin * half) as usize,
        );
        canvas.line(x0, y0, x1, y1, 34, 0x0D1014);
        canvas.line(x0, y0, x1, y1, 28, CAPSULE);
        let (ox, oy) = (cx as f32 + sin * 5.0, cy as f32 - cos * 5.0);
        let (hx0, hy0) = (
            (ox - cos * (half - 6.0)) as usize,
            (oy - sin * (half - 6.0)) as usize,
        );
        let (hx1, hy1) = (
            (ox + cos * (half - 6.0)) as usize,
            (oy + sin * (half - 6.0)) as usize,
        );
        canvas.line(hx0, hy0, hx1, hy1, 10, CAPSULE_LIGHT);
        rotated_text(canvas, label, cx as f32, cy as f32, 20, CAPSULE_INK, theta);
        rotated_text(
            canvas,
            caption,
            cx as f32 - 15.0,
            cy as f32 - 27.0,
            16,
            INK_WHITE,
            theta,
        );
    }
}

/// Draw `text` rotated by `angle` radians around (cx, cy).
fn rotated_text(
    canvas: &mut Canvas,
    text: &str,
    cx: f32,
    cy: f32,
    size: u8,
    color: u32,
    angle: f32,
) {
    let glyphs: Vec<&super::font::Glyph> = text
        .chars()
        .filter_map(|ch| super::font::glyph(ch, size))
        .collect();
    if glyphs.is_empty() {
        return;
    }
    let total: f32 = glyphs.iter().map(|glyph| glyph.advance as f32).sum();
    let mut pen = -total / 2.0;
    for glyph in glyphs {
        let offset = pen + glyph.advance as f32 / 2.0;
        let px = cx + offset * angle.cos();
        let py = cy + offset * angle.sin();
        canvas.draw_glyph_at_angle(glyph, px, py, color, angle);
        pen += glyph.advance as f32;
    }
}

fn draw_captions(canvas: &mut Canvas) {
    let row_one: [(&str, usize); 5] = [
        ("sin⁻¹", 0),
        ("cos⁻¹", 1),
        ("tan⁻¹", 2),
        ("hyp", 3),
        ("#", 7),
    ];
    for (text, column) in row_one {
        canvas.text_centered(text, COLUMNS[column] + 14, 1070, 16, CAPTION);
    }
    let x = COLUMNS[8] + 14;
    let y = ROWS[0] - 43;
    canvas.ellipse(x, y + 3, 8, 4, CAPTION);
    canvas.circle(x, y + 3, 2, KEY_TOP);
    canvas.line(x - 9, y - 3, x - 4, y - 6, 3, CAPTION);
    canvas.line(x - 4, y - 6, x + 4, y - 6, 3, CAPTION);
    canvas.line(x + 4, y - 6, x + 9, y - 3, 3, CAPTION);
    let row_two: [(&str, usize); 6] = [
        ("10ˣ", 0),
        ("eˣ", 1),
        ("x²", 2),
        ("1/X", 3),
        ("*", 7),
        ("?", 8),
    ];
    for (text, column) in row_two {
        canvas.text_centered(text, COLUMNS[column] + 14, 1146, 16, CAPTION);
    }
    let row_three: [(&str, usize); 3] = [("ʸ√x", 0), ("X!", 1), ("°'''", 2)];
    for (text, column) in row_three {
        canvas.text_centered(text, COLUMNS[column] + 14, 1221, 16, CAPTION);
    }
    canvas.text_centered("SHIFT", COLUMNS[2], 1297, 14, CAPTION);
    canvas.text_centered("-", COLUMNS[5], 1297, 16, CAPTION);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match (def.drow, def.dcol) {
        (3, 0) => {
            canvas.rounded_rect(region, 14, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 4), 11, PINK_TOP, PINK_BOTTOM);
            canvas.text_centered("ON/OFF", cx, cy, 16, 0xFFF3F5);
        }
        _ => {
            canvas.rounded_rect(region, 14, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 4), 11, KEY_TOP, KEY_BOTTOM);
            draw_legend(canvas, def, region, cx, cy);
        }
    }
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, cx: usize, cy: usize) {
    match (def.drow, def.dcol) {
        (0, 0) => sub_legend(canvas, cx, cy, "Q", "sin", INK_CYAN),
        (0, 1) => sub_legend(canvas, cx, cy, "W", "cos", INK_CYAN),
        (0, 2) => sub_legend(canvas, cx, cy, "E", "tan", INK_CYAN),
        (0, 3) => sub_legend(canvas, cx, cy, "R", "%", INK_CYAN),
        (0, 4) => bubble(canvas, region, "T", "7"),
        (0, 5) => bubble(canvas, region, "Y", "8"),
        (0, 6) => bubble(canvas, region, "U", "9"),
        (0, 7) => sub_legend(canvas, cx, cy, "I", "÷", INK_CYAN),
        (0, 8) => sub_legend(canvas, cx, cy, "O", "MC", INK_CYAN),
        (1, 0) => sub_legend(canvas, cx, cy, "A", "log", INK_CYAN),
        (1, 1) => sub_legend(canvas, cx, cy, "S", "ln", INK_CYAN),
        (1, 2) => sub_legend(canvas, cx, cy, "D", "√x", INK_CYAN),
        (1, 3) => {
            canvas.text_centered("F", cx - 19, cy, 28, INK_WHITE);
            canvas.text_centered("+", cx + 4, cy - 5, 16, INK_CYAN);
            canvas.line(cx + 4, cy + 9, cx + 23, cy - 10, 1, INK_CYAN);
            canvas.text_centered("−", cx + 23, cy + 6, 16, INK_CYAN);
        }
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => sub_legend(canvas, cx, cy, "K", "×", INK_CYAN),
        (1, 8) => sub_legend(canvas, cx, cy, "L", "MR", INK_CYAN),
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "xʸ", INK_CYAN),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π", INK_CYAN),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP", INK_CYAN),
        (2, 3) => {
            canvas.text_centered("V", cx - 16, cy, 28, INK_WHITE);
            canvas.text_centered("C", cx + 14, cy + 8, 16, INK_PINK);
        }
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx - 17, cy, 9, (0, -1), INK_PINK);
            canvas.text_centered("−", cx + 16, cy + 3, 20, INK_CYAN);
        }
        (2, 8) => {
            canvas.text_centered("輸入", cx - 16, cy, 16, INK_WHITE);
            canvas.text_centered("M−", cx + 17, cy, 16, INK_CYAN);
        }
        (3, 1) => canvas.text_centered("求助", cx, cy, 20, INK_WHITE),
        (3, 2) => {
            canvas.text_centered("中英", cx - 12, cy, 20, INK_WHITE);
            canvas.text_centered("數", cx + 22, cy, 20, INK_CYAN);
        }
        (3, 3) => {
            canvas.text_centered("AC", cx, cy - 9, 20, INK_PINK);
            canvas.text_centered("跳出", cx, cy + 10, 16, INK_WHITE);
        }
        (3, 4) => bubble(canvas, region, "P", "0"),
        (3, 5) => canvas.circle(cx + 17, cy, 3, INK_CYAN),
        (3, 6) => {
            canvas.triangle(cx - 18, cy, 11, (-1, 0), INK_PINK);
            canvas.text_centered("=", cx + 15, cy, 20, INK_CYAN);
        }
        (3, 7) => {
            canvas.triangle(cx - 15, cy, 11, (0, 1), INK_PINK);
            canvas.text_centered("+", cx + 15, cy, 20, INK_CYAN);
        }
        (3, 8) => {
            canvas.triangle(cx - 22, cy, 11, (1, 0), INK_PINK);
            canvas.text_centered("M+", cx + 11, cy + 2, 16, INK_CYAN);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, INK_WHITE),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str, color: u32) {
    canvas.text_centered(letter, cx - 16, cy, 28, INK_WHITE);
    canvas.text_centered(sub, cx + 13, cy + 8, 16, color);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 16, cy, 28, INK_WHITE);
    let bx = cx + 17;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 27, 40), 8, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}
