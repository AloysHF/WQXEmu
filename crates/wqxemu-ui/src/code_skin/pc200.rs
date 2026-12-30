//! PC200 code-drawn device skin (device-shell preview only).
//!
//! A clamshell with the printed function chart on the inside of the lid
//! (lavender section blocks, a divider and two columns of boxed key legends),
//! a barrel hinge, then the base: brand title, green LCD, a cluster of round
//! and pill keys beside it, GLOBAL VIEW / PC-200 plate, a light key deck with
//! four round function keys and a 10x4 navy keypad with teal number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK: u32 = 0xC4C2C6;
const INK_WHITE: u32 = 0xF2F4F4;
const HEADER_BG: u32 = 0x8D82A9;
const HEADER_INK: u32 = 0xF6F4FA;
const RULE: u32 = 0xCDBBD8;
const BOX_LINE: u32 = 0xE0E0E0;
const PLATE: u32 = 0x211E22;
const DECK: u32 = 0xA7A6A2;
const GLASS: u32 = 0xA6B79C;
const TITLE: u32 = 0xFFE6A5;
const SUBTITLE: u32 = 0x91C3EB;
const GOLD: u32 = 0xFAD99D;
const CAPTION: u32 = 0xE8DFA8;
const SUP: u32 = 0xF5E882;
const KEY_EDGE: u32 = 0x08080C;
const KEY_TOP: u32 = 0x53535D;
const KEY_BOTTOM: u32 = 0x1A1A1E;
const BUBBLE: u32 = 0x36D1C8;
const BUBBLE_INK: u32 = 0x0E3532;
const PILL_TOP: u32 = 0xAACBF0;
const PILL_BOTTOM: u32 = 0x5B7FAA;
const PILL_INK: u32 = 0x16324E;
const CIRCLE: u32 = 0xF1EBE0;
const ONOFF_TOP: u32 = 0xA1C6ED;
const ONOFF_BOTTOM: u32 = 0x5D81AD;
const CYAN: u32 = 0x5CE8DC;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [88, 189, 290, 391, 492, 593, 694, 795, 896, 996];
const ROWS: [usize; 4] = [1117, 1191, 1265, 1339];
const KEY_WIDTH: usize = 74;
const KEY_HEIGHT: usize = 57;

/// Round function keys above the keypad, and the round LCD-side keys.
const ROUND_KEYS: [(usize, usize, &str); 4] = [
    (785, 1045, "F1"),
    (863, 1045, "F2"),
    (942, 1045, "F3"),
    (1021, 1045, "F4"),
];
const SIDE_KEYS: [(usize, usize, &str); 3] = [(671, 867, "F1"), (671, 917, "F2"), (671, 968, "F3")];
/// Pill keys beside the LCD: (cx, cy, label).
const PILLS: [(usize, usize, &str); 5] = [
    (773, 853, "计算"),
    (773, 933, "时间"),
    (866, 894, "提醒"),
    (959, 853, "英汉"),
    (959, 933, "名片"),
];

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
    (24, 416, 667),
    (25, 353, 731),
    (26, 285, 799),
    (27, 268, 816),
    (28, 232, 853),
    (29, 202, 883),
    (30, 174, 912),
    (31, 148, 937),
    (32, 124, 962),
    (33, 100, 986),
    (34, 90, 995),
    (35, 84, 1002),
    (36, 79, 1007),
    (37, 74, 1011),
    (38, 71, 1015),
    (39, 67, 1018),
    (40, 64, 1021),
    (41, 61, 1024),
    (42, 59, 1026),
    (43, 57, 1029),
    (44, 54, 1031),
    (45, 52, 1033),
    (46, 50, 1035),
    (47, 49, 1037),
    (48, 47, 1038),
    (49, 45, 1040),
    (50, 44, 1042),
    (51, 42, 1043),
    (52, 41, 1044),
    (53, 40, 1046),
    (60, 32, 1054),
    (70, 23, 1062),
    (80, 18, 1068),
    (90, 14, 1072),
    (100, 11, 1075),
    (110, 9, 1077),
    (130, 8, 1078),
    (160, 8, 1078),
    (200, 8, 1078),
    (300, 8, 1078),
    (400, 8, 1078),
    (500, 8, 1078),
    (600, 8, 1078),
    (640, 8, 1078),
    (660, 9, 1078),
    (680, 12, 1074),
    (690, 16, 1071),
    (695, 18, 1068),
    (700, 22, 1065),
    (705, 26, 1061),
    (710, 32, 1056),
    (715, 41, 1051),
    (720, 55, 1040),
    (725, 130, 1021),
    (730, 48, 1040),
    (735, 37, 1051),
    (740, 29, 1058),
    (745, 24, 1063),
    (750, 20, 1067),
    (760, 14, 1072),
    (780, 9, 1077),
    (800, 8, 1078),
    (850, 7, 1080),
    (900, 6, 1081),
    (950, 5, 1082),
    (1000, 4, 1083),
    (1050, 4, 1083),
    (1100, 4, 1083),
    (1150, 5, 1082),
    (1200, 5, 1082),
    (1250, 6, 1080),
    (1300, 8, 1079),
    (1320, 8, 1078),
    (1340, 9, 1077),
    (1350, 11, 1076),
    (1360, 13, 1073),
    (1370, 17, 1069),
    (1380, 23, 1063),
    (1390, 31, 1054),
    (1400, 43, 1040),
    (1405, 53, 1030),
    (1410, 67, 1015),
    (1415, 108, 975),
    (1420, 298, 763),
    (1421, 367, 698),
    (1422, 495, 589),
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

/// Body colour by row: lid bevel, hinge barrel and the light lower shell.
const BODY_STOPS: &[(u16, u32)] = &[
    (24, 0x9A9A9A),
    (30, 0x707070),
    (34, 0x2A2A28),
    (38, 0x050504),
    (44, 0x181817),
    (50, 0x2B2B2B),
    (56, 0x3A3A39),
    (64, 0x424244),
    (72, 0x4F4F4F),
    (80, 0x585858),
    (88, 0x5E605E),
    (96, 0x666665),
    (104, 0x59595B),
    (112, 0x606463),
    (596, 0x606463),
    (600, 0x2D2B30),
    (604, 0x5F5F5F),
    (660, 0x5B5B5C),
    (672, 0x747374),
    (676, 0xA7A6A6),
    (680, 0x6C6C6C),
    (684, 0x3E3E40),
    (690, 0x5C5B5A),
    (694, 0x504F52),
    (698, 0x939292),
    (702, 0x9A9A9A),
    (706, 0x5A5A5A),
    (710, 0x312F2E),
    (714, 0x1F1E1C),
    (718, 0x1F1E1C),
    (724, 0x2F2E2B),
    (728, 0x363635),
    (732, 0x424342),
    (736, 0x525355),
    (740, 0x909191),
    (744, 0x9F9F9F),
    (748, 0xB1B1B0),
    (752, 0x504E53),
    (756, 0x383837),
    (760, 0x292928),
    (764, 0x1A1B19),
    (768, 0x050504),
    (772, 0xB3B3B2),
    (776, 0xDADADA),
    (780, 0xB3B3B2),
    (784, 0xB1B0B1),
    (788, 0x373638),
    (790, 0xA7A6A2),
    (1100, 0xA7A6A2),
    (1300, 0xA9A8A4),
    (1360, 0xAAAAA6),
    (1396, 0xACABA8),
    (1400, 0x59544B),
    (1404, 0xA6A39F),
    (1410, 0x9E9B95),
    (1416, 0x5C5444),
    (1420, 0xFBFCFD),
    (1423, 0xE6E4E0),
    (1426, 0xC8C6C2),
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

    // Light shell flanking the hinge barrel on the base's top shoulders.
    for y in 730..=789usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: 130 - left,
                height: 1,
            },
            0,
            DECK,
        );
        canvas.rounded_rect(
            Rect {
                x: 952,
                y,
                width: right - 951,
                height: 1,
            },
            0,
            DECK,
        );
        canvas.rounded_rect(
            Rect {
                x: 128,
                y,
                width: 3,
                height: 1,
            },
            0,
            0x4A4A4A,
        );
        canvas.rounded_rect(
            Rect {
                x: 952,
                y,
                width: 3,
                height: 1,
            },
            0,
            0x4A4A4A,
        );
    }

    // Recessed latch tab at the bottom centre.
    canvas.rounded_rect(
        Rect {
            x: 508,
            y: 1366,
            width: 74,
            height: 42,
        },
        10,
        0x373634,
    );
    canvas.rounded_rect(
        Rect {
            x: 578,
            y: 1370,
            width: 4,
            height: 34,
        },
        2,
        0x0C0C0A,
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
    canvas.draw_text(text, x, center_y - (top + bottom) / 2, size, color);
}

fn header_block(canvas: &mut Canvas, x: usize, y: usize, width: usize, height: usize, label: &str) {
    canvas.rounded_rect(
        Rect {
            x,
            y,
            width,
            height,
        },
        4,
        HEADER_BG,
    );
    canvas.text_centered(label, x + width / 2, y + height / 2, 20, HEADER_INK);
}

/// Outlined legend box on the lower half of the lid, with one or two lines.
fn legend_box(canvas: &mut Canvas, x: usize, y: usize, lines: [&str; 2], filled: bool) {
    let width = 58usize;
    let height = 40usize;
    if filled {
        canvas.rounded_rect(
            Rect {
                x,
                y,
                width,
                height,
            },
            7,
            HEADER_BG,
        );
    } else {
        canvas.rounded_rect(
            Rect {
                x,
                y,
                width,
                height,
            },
            7,
            BOX_LINE,
        );
        canvas.rounded_rect(
            Rect {
                x: x + 2,
                y: y + 2,
                width: width - 4,
                height: height - 4,
            },
            6,
            0x606463,
        );
    }
    let color = if filled { HEADER_INK } else { INK_WHITE };
    if lines[1].is_empty() {
        canvas.text_centered(lines[0], x + width / 2, y + height / 2, 16, color);
    } else {
        canvas.text_centered(lines[0], x + width / 2, y + 12, 16, color);
        canvas.text_centered(lines[1], x + width / 2, y + 29, 16, color);
    }
}

const SECTION_BLOCKS: &[(&str, usize, usize, usize, usize)] = &[
    ("字典", 143, 122, 78, 27),
    ("记事", 299, 122, 77, 27),
    ("名片", 462, 122, 77, 27),
    ("电子台历", 633, 122, 104, 27),
    ("其它功能", 792, 122, 104, 27),
    ("提醒", 462, 181, 77, 27),
    ("计算", 633, 181, 77, 27),
    ("单词训练", 299, 237, 104, 28),
];

/// Item rows under the section blocks: (text, x, centre y).
const ITEMS: &[(&str, i32, i32)] = &[
    ("英汉字典", 154, 166),
    ("汉英字典", 154, 193),
    ("生字库", 154, 220),
    ("同义词", 154, 247),
    ("反义词", 154, 274),
    ("不规则动词", 154, 301),
    ("备忘录", 309, 166),
    ("帐本", 309, 193),
    ("储蓄", 309, 220),
    ("单词测验", 309, 280),
    ("背单词", 309, 307),
    ("约会提醒", 472, 224),
    ("纪念日提醒", 472, 251),
    ("每日定时提醒", 472, 279),
    ("看上次提醒", 472, 306),
    ("商用计算", 643, 224),
    ("科学计算", 643, 251),
    ("单位换算", 643, 279),
    ("汇率换算", 643, 306),
    ("课程表", 803, 166),
    ("备份", 803, 193),
    ("定时器", 803, 220),
    ("秒表", 803, 247),
    ("资料类", 803, 274),
    ("系统设置", 803, 301),
];

/// Left column of boxed legends: (box lines, text lines, top).
const LEGEND_LEFT: &[([&str; 2], [&str; 3], usize)] = &[
    (["ON/OFF", ""], ["系统开关", "", ""], 335),
    (["求助", ""], ["当前功能联机求助", "", ""], 386),
    (["输入", "M-"], ["输入认可; 存储器 “-” 操作", "", ""], 437),
    (
        ["跳出", "AC"],
        ["计算时清除; 其它状态跳出当前功能", "", ""],
        487,
    ),
    (
        ["继续", "增值税"],
        ["继续查找; 商用计算器中计算增值税", "", ""],
        538,
    ),
];

/// Right column of boxed legends.
const LEGEND_RIGHT: &[([&str; 2], [&str; 2], usize)] = &[
    (
        ["Shift", "中英数"],
        ["全拼、五笔、双拼、英文或数字间切换", "特殊功能"],
        342,
    ),
    (
        ["符号", "0"],
        ["中文或英文状态下, 输入符号;", "数字状态下, 输入数字 “0”"],
        409,
    ),
    (
        ["空格", "="],
        [
            "输入空格; 计算器中作 “=”;",
            "查看记录数、剩余空间或收支情况",
        ],
        476,
    ),
    (
        ["P", "M/C"],
        ["计算器存储器清除; 五种电话符号切换", ""],
        540,
    ),
];

fn draw_lid_print(canvas: &mut Canvas) {
    for (label, x, y, width, height) in SECTION_BLOCKS {
        header_block(canvas, *x, *y, *width, *height, label);
    }
    for (text, x, y) in ITEMS {
        text_left(canvas, text, *x, *y, 20, INK);
    }

    // Hairline rule under the chart.
    canvas.rounded_rect(
        Rect {
            x: 125,
            y: 325,
            width: 835,
            height: 2,
        },
        0,
        RULE,
    );

    for (index, (frame, lines, top)) in LEGEND_LEFT.iter().enumerate() {
        legend_box(canvas, 134, *top, *frame, index == 0);
        text_left(
            canvas,
            lines[0],
            202,
            [354, 405, 456, 506, 557][index],
            16,
            INK,
        );
    }
    for (index, (frame, lines, top)) in LEGEND_RIGHT.iter().enumerate() {
        legend_box(canvas, 548, *top, *frame, index == 0);
        match index {
            0 => {
                text_left(canvas, lines[0], 616, 351, 16, INK);
                text_left(canvas, lines[1], 616, 373, 16, INK);
            }
            1 => {
                text_left(canvas, lines[0], 616, 418, 16, INK);
                text_left(canvas, lines[1], 616, 439, 16, INK);
            }
            2 => {
                text_left(canvas, lines[0], 616, 485, 16, INK);
                text_left(canvas, lines[1], 616, 506, 16, INK);
            }
            _ => text_left(canvas, lines[0], 616, 559, 16, INK),
        }
    }
}

fn draw_base(canvas: &mut Canvas, screen: Rect) {
    // Dark control plate around the screen.
    canvas.rounded_rect(
        Rect {
            x: 37,
            y: 792,
            width: 1013,
            height: 271,
        },
        22,
        PLATE,
    );

    // Light deck shoulder carrying the four round function keys.
    for y in 995..=1066usize {
        let left = 775 - (y - 995) * 75 / 72;
        let right = if y < 1002 {
            1046 - (1002 - y) * 6
        } else {
            1046
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: right - left,
                height: 1,
            },
            0,
            DECK,
        );
    }

    // Title bar: brand, sub-title and the weekday strip.
    canvas.text_centered("文曲星", 146, 811, 34, TITLE);
    canvas.text_centered("電子字典", 279, 815, 24, SUBTITLE);
    for (index, text) in ["日", "一", "二", "三", "四", "五"].into_iter().enumerate() {
        canvas.text_centered(
            text,
            [408, 443, 478, 512, 546, 580][index],
            818,
            16,
            INK_WHITE,
        );
    }

    // Screen recess and green glass.
    canvas.rounded_rect(
        Rect {
            x: 100,
            y: 838,
            width: 505,
            height: 184,
        },
        6,
        0x0A0A0A,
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
        0x737F71,
        GLASS,
    );

    // Number ruler under the screen.
    for (index, x) in [202usize, 257, 312, 367, 422, 478, 533]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 1042, 14, 0xBFBAB4);
    }

    // GLOBAL VIEW and the model plate.
    canvas.text_centered("GLOBAL VIEW", 823, 969, 20, GOLD);
    canvas.text_centered("PC-200", 951, 969, 20, GOLD);

    // Captions and labels around the key cluster.
    for (text, cx, cy) in [
        ("换算", 773, 817),
        ("汉英", 960, 817),
        ("测验", 867, 855),
        ("其他", 773, 886),
        ("记事", 960, 886),
        ("同义", 626, 855),
        ("反义", 626, 886),
        ("时态", 626, 969),
    ] {
        canvas.text_centered(text, cx, cy, 20, INK_WHITE);
    }

    // Pill keys.
    for (cx, cy, label) in PILLS {
        canvas.rounded_rect(Rect::centered(cx, cy, 72, 34), 17, 0x0D0D12);
        canvas.gradient_rounded_rect(Rect::centered(cx, cy, 68, 30), 15, PILL_TOP, PILL_BOTTOM);
        canvas.text_centered(label, cx, cy, 20, PILL_INK);
    }

    // Round LCD-side keys.
    for (cx, cy, label) in SIDE_KEYS {
        canvas.circle(cx, cy, 16, CIRCLE);
        canvas.text_centered(label, cx, cy, 14, 0x2A2A30);
    }

    // Round function keys on the deck and their captions.
    for (cx, cy, label) in ROUND_KEYS {
        canvas.circle(cx, cy, 24, 0x0D0D11);
        canvas.circle(cx, cy, 21, 0x2B2B33);
        canvas.circle(cx, cy - 2, 18, 0x3D3D46);
        canvas.text_centered(label, cx, cy, 20, INK_WHITE);
    }
    for (index, text) in ["插入", "删除", "查找", "修改"].into_iter().enumerate() {
        canvas.text_centered(text, ROUND_KEYS[index].0, 1006, 16, CAPTION);
    }
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 102usize),
        ("cos⁻¹", 203),
        ("tan⁻¹", 303),
        ("hyp", 406),
        ("#", 910),
    ] {
        canvas.text_centered(text, cx, 1078, 14, SUP);
    }
    for (text, cx) in [
        ("10ˣ", 103usize),
        ("eˣ", 203),
        ("y√x", 304),
        ("x²", 405),
        ("*", 910),
        ("?", 978),
    ] {
        canvas.text_centered(text, cx, 1153, 14, SUP);
    }
    for (text, cx) in [(")", 102usize), ("X!", 203), ("orr", 304)] {
        canvas.text_centered(text, cx, 1227, 14, SUP);
    }
    canvas.text_centered("继续", 794, 1227, 16, SUP);
    canvas.text_centered("SHIFT", 290, 1300, 14, SUP);
    canvas.text_centered("-", 593, 1300, 14, SUP);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match (def.drow, def.dcol) {
        (3, 0) => {
            canvas.rounded_rect(region, 14, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 4), 11, ONOFF_TOP, ONOFF_BOTTOM);
            canvas.text_centered("ON/", cx, cy - 8, 14, 0x1A2C42);
            canvas.text_centered("OFF", cx, cy + 8, 14, 0x1A2C42);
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
        (0, 0) => sub_legend(canvas, cx, cy, "Q", "sin"),
        (0, 1) => sub_legend(canvas, cx, cy, "W", "cos"),
        (0, 2) => sub_legend(canvas, cx, cy, "E", "tan"),
        (0, 3) => sub_legend(canvas, cx, cy, "R", "1/X"),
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
        (1, 7) => sub_legend(canvas, cx, cy, "K", "+/-"),
        (1, 8) => sub_legend(canvas, cx, cy, "L", "×"),
        (1, 9) => canvas.text_centered("MR", cx, cy, 20, CYAN),
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "c"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => canvas.text_centered("增值税", cx, cy, 16, INK_WHITE),
        (2, 8) => {
            canvas.triangle(cx - 8, cy, 9, (0, -1), INK_WHITE);
            canvas.text_centered("−", cx + 16, cy, 20, CYAN);
        }
        (2, 9) => {
            canvas.text_centered("输入", cx, cy - 8, 16, INK_WHITE);
            canvas.text_centered("M−", cx, cy + 10, 14, CYAN);
        }
        (3, 1) => canvas.text_centered("求助", cx, cy, 20, INK_WHITE),
        (3, 2) => canvas.text_centered("中英数", cx, cy, 16, INK_WHITE),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, INK_WHITE);
            canvas.text_centered("AC", cx, cy + 10, 14, CYAN);
        }
        (3, 4) => bubble_cjk(canvas, region, "符号", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 20, cy, 24, INK_WHITE);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, INK_WHITE);
            canvas.text_centered("=", cx, cy + 10, 16, CYAN);
        }
        (3, 7) => canvas.triangle(cx, cy, 11, (-1, 0), INK_WHITE),
        (3, 8) => {
            canvas.triangle(cx - 12, cy - 2, 10, (0, 1), INK_WHITE);
            canvas.text_centered("+", cx + 12, cy, 20, CYAN);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 2, 10, (1, 0), INK_WHITE);
            canvas.text_centered("M+", cx + 14, cy, 14, CYAN);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, INK_WHITE),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 14, cy, 28, INK_WHITE);
    canvas.text_centered(sub, cx + 14, cy + 10, 14, CYAN);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 16, cy, 28, INK_WHITE);
    let bx = cx + 16;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 27, 36), 7, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 14, cy, 16, INK_WHITE);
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
