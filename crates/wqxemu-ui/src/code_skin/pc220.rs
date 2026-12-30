//! PC220 code-drawn device skin (device-shell preview only).
//!
//! The same clamshell family as PC200: the inside of the lid carries the
//! printed function chart (lavender section blocks, a divider and two columns
//! of boxed key legends), a barrel hinge, then the base: brand title, green
//! LCD inside a gold corner frame, round and pill keys beside it, GLOBAL VIEW
//! / PC-220 plate, four round function keys and a 10x4 navy keypad with teal
//! number bubbles, all on a warm grey-brown deck.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK: u32 = 0xC4C2C6;
const INK_WHITE: u32 = 0xF2F4F4;
const HEADER_BG: u32 = 0x9487AD;
const HEADER_INK: u32 = 0xF6F4FA;
const RULE: u32 = 0xD2C1DF;
const BOX_LINE: u32 = 0xB2ADAD;
const PLATE: u32 = 0x211E22;
const DECK: u32 = 0x544847;
const GLASS: u32 = 0xA6B79C;
const TITLE: u32 = 0xFFE4A4;
const SUBTITLE: u32 = 0x90C2E8;
const GOLD: u32 = 0xF5DE9C;
const CAPTION: u32 = 0xF0DE96;
const SUP: u32 = 0xF2DF7E;
const KEY_EDGE: u32 = 0x08080C;
const KEY_TOP: u32 = 0x4A4A55;
const KEY_BOTTOM: u32 = 0x19181D;
const BUBBLE: u32 = 0x36D1C8;
const BUBBLE_INK: u32 = 0x0E3532;
const PILL_TOP: u32 = 0x8A9098;
const PILL_BOTTOM: u32 = 0x464A52;
const PILL_INK: u32 = 0xFFFFFF;
const CIRCLE: u32 = 0xF1EBE0;
const ONOFF_TOP: u32 = 0xA1C6ED;
const ONOFF_BOTTOM: u32 = 0x5D81AD;
const CYAN: u32 = 0x5CE8DC;
const FRAME_GOLD: u32 = 0xEBD29A;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [88, 189, 290, 391, 492, 593, 694, 795, 896, 996];
const ROWS: [usize; 4] = [1110, 1186, 1262, 1338];
const KEY_WIDTH: usize = 74;
const KEY_HEIGHT: usize = 56;

/// Round function keys above the keypad, and the round LCD-side keys.
const ROUND_KEYS: [(usize, usize, &str); 4] = [
    (785, 1038, "F1"),
    (863, 1038, "F2"),
    (942, 1038, "F3"),
    (1021, 1038, "F4"),
];
const SIDE_KEYS: [(usize, usize, &str); 3] = [(671, 860, "F1"), (671, 911, "F2"), (671, 962, "F3")];
/// Pill keys beside the LCD: (cx, cy, label).
const PILLS: [(usize, usize, &str); 5] = [
    (773, 842, "计算"),
    (773, 922, "时间"),
    (866, 883, "提醒"),
    (959, 842, "英汉"),
    (959, 922, "名片"),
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
    (23, 455, 634),
    (26, 307, 783),
    (29, 221, 872),
    (32, 154, 941),
    (35, 118, 973),
    (38, 104, 988),
    (41, 94, 998),
    (44, 86, 1006),
    (47, 79, 1012),
    (50, 74, 1018),
    (53, 69, 1023),
    (56, 65, 1027),
    (59, 61, 1031),
    (62, 57, 1035),
    (65, 54, 1038),
    (68, 51, 1041),
    (71, 48, 1044),
    (74, 46, 1046),
    (77, 43, 1049),
    (80, 41, 1051),
    (83, 39, 1053),
    (86, 37, 1055),
    (89, 35, 1057),
    (92, 34, 1058),
    (95, 32, 1060),
    (98, 31, 1061),
    (101, 30, 1063),
    (104, 28, 1064),
    (107, 27, 1065),
    (110, 26, 1066),
    (113, 25, 1067),
    (116, 24, 1068),
    (119, 24, 1069),
    (122, 23, 1069),
    (125, 22, 1070),
    (128, 22, 1071),
    (131, 21, 1071),
    (134, 20, 1072),
    (137, 20, 1072),
    (140, 19, 1073),
    (146, 19, 1073),
    (152, 18, 1074),
    (164, 17, 1074),
    (170, 17, 1075),
    (179, 16, 1075),
    (200, 15, 1076),
    (220, 14, 1077),
    (260, 12, 1078),
    (280, 12, 1079),
    (300, 11, 1080),
    (340, 10, 1080),
    (400, 10, 1080),
    (440, 9, 1081),
    (460, 10, 1080),
    (480, 11, 1079),
    (500, 11, 1078),
    (540, 13, 1078),
    (580, 15, 1075),
    (600, 16, 1073),
    (620, 17, 1072),
    (640, 19, 1071),
    (660, 24, 1065),
    (680, 37, 1052),
    (690, 50, 1039),
    (696, 64, 1025),
    (699, 75, 1015),
    (702, 155, 939),
    (720, 155, 940),
    (723, 76, 1022),
    (726, 64, 1032),
    (732, 50, 1043),
    (738, 42, 1051),
    (744, 35, 1056),
    (750, 31, 1060),
    (756, 27, 1064),
    (762, 24, 1066),
    (768, 22, 1068),
    (774, 20, 1070),
    (783, 18, 1071),
    (798, 17, 1072),
    (840, 13, 1075),
    (880, 12, 1077),
    (920, 9, 1078),
    (960, 8, 1080),
    (1000, 7, 1080),
    (1040, 5, 1082),
    (1080, 5, 1082),
    (1120, 5, 1081),
    (1160, 6, 1080),
    (1200, 7, 1078),
    (1240, 8, 1077),
    (1280, 9, 1074),
    (1320, 12, 1071),
    (1360, 24, 1061),
    (1396, 59, 1024),
    (1400, 68, 1014),
    (1404, 80, 997),
    (1408, 99, 932),
    (1410, 160, 871),
    (1414, 303, 753),
    (1418, 429, 646),
    (1420, 484, 598),
    (1424, 484, 598),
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
    (23, 0xEFEEEE),
    (26, 0x7B6F6F),
    (30, 0x5D5050),
    (33, 0x28201E),
    (36, 0x17120F),
    (40, 0x16110D),
    (44, 0x15100E),
    (50, 0x2D2624),
    (56, 0x3C3332),
    (62, 0x463D3C),
    (70, 0x4E4444),
    (80, 0x554B4A),
    (90, 0x5A504F),
    (100, 0x5D5252),
    (105, 0x262429),
    (110, 0x44383D),
    (596, 0x44383D),
    (600, 0x2D292E),
    (604, 0x574B4B),
    (620, 0x5B4F4F),
    (630, 0x655958),
    (640, 0x736767),
    (646, 0x786C6C),
    (652, 0x3D3130),
    (658, 0x2D2624),
    (662, 0x0B0706),
    (666, 0x4D3F3B),
    (674, 0x7D7170),
    (678, 0x8D807F),
    (682, 0x4C403F),
    (686, 0x2F2523),
    (694, 0x2D2321),
    (702, 0x382D2B),
    (712, 0x4A3F3C),
    (718, 0x635656),
    (724, 0x8C807F),
    (730, 0x958A89),
    (736, 0x4B403F),
    (742, 0x332927),
    (748, 0x170F0D),
    (754, 0x120908),
    (760, 0x988D8C),
    (766, 0x5F5453),
    (772, 0x554A49),
    (784, 0x151316),
    (790, 0x201D21),
    (796, 0x211E22),
    (1060, 0x221E21),
    (1063, 0x544847),
    (1100, 0x564948),
    (1200, 0x564948),
    (1300, 0x574947),
    (1360, 0x52463F),
    (1396, 0x3A312C),
    (1400, 0x322726),
    (1404, 0x443A38),
    (1408, 0x554A49),
    (1412, 0x453A38),
    (1416, 0x595150),
    (1420, 0xF0F0F0),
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

fn gold_arc(canvas: &mut Canvas, cx: usize, cy: usize, r: usize, from: f32, to: f32) {
    let steps = 18;
    for index in 0..=steps {
        let t = (from + (to - from) * index as f32 / steps as f32).to_radians();
        let x = (cx as f32 + r as f32 * t.cos()).round() as usize;
        let y = (cy as f32 + r as f32 * t.sin()).round() as usize;
        canvas.rounded_rect(
            Rect {
                x: x.saturating_sub(1),
                y,
                width: 3,
                height: 2,
            },
            0,
            FRAME_GOLD,
        );
    }
}

fn draw_base(canvas: &mut Canvas, screen: Rect) {
    // Dark control plate around the screen.
    canvas.rounded_rect(
        Rect {
            x: 35,
            y: 792,
            width: 1015,
            height: 271,
        },
        24,
        PLATE,
    );

    // Warm deck shoulder that curves up around the round function keys.
    for y in 985..=1060usize {
        let left = if y < 1009 {
            781 - (y - 985) * 29 / 24
        } else if y < 1029 {
            752 - (y - 1009) * 10 / 20
        } else if y < 1049 {
            742 - (y - 1029) * 15 / 20
        } else {
            727 - (y.min(1060) - 1049) * 27 / 11
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: 1049 - left,
                height: 1,
            },
            0,
            DECK,
        );
    }

    // Title bar: brand, sub-title and the weekday strip.
    canvas.text_centered("文曲星", 147, 805, 34, TITLE);
    canvas.text_centered("电子字典", 279, 808, 20, SUBTITLE);
    for (index, text) in ["日", "一", "二", "三", "四", "五", "六"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(
            text,
            [375usize, 409, 443, 477, 512, 546, 581][index],
            811,
            16,
            INK_WHITE,
        );
    }

    // Screen recess and green glass.
    canvas.rounded_rect(
        Rect {
            x: 100,
            y: 836,
            width: 505,
            height: 181,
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

    // Gold hairline frame drawn in the corners of the plate.
    for y in 826..=1024usize {
        canvas.rounded_rect(
            Rect {
                x: 71,
                y,
                width: 3,
                height: 1,
            },
            0,
            FRAME_GOLD,
        );
        canvas.rounded_rect(
            Rect {
                x: 653,
                y,
                width: 3,
                height: 1,
            },
            0,
            FRAME_GOLD,
        );
    }
    canvas.rounded_rect(
        Rect {
            x: 85,
            y: 1036,
            width: 86,
            height: 2,
        },
        0,
        FRAME_GOLD,
    );
    canvas.rounded_rect(
        Rect {
            x: 556,
            y: 1036,
            width: 86,
            height: 2,
        },
        0,
        FRAME_GOLD,
    );
    canvas.rounded_rect(
        Rect {
            x: 598,
            y: 814,
            width: 45,
            height: 3,
        },
        0,
        FRAME_GOLD,
    );
    gold_arc(canvas, 85, 1024, 12, 180.0, 90.0);
    gold_arc(canvas, 84, 827, 11, 180.0, 270.0);
    gold_arc(canvas, 642, 827, 12, 270.0, 360.0);
    gold_arc(canvas, 642, 1024, 12, 0.0, 90.0);

    // Number ruler under the screen.
    for (index, x) in [202usize, 257, 312, 368, 423, 478, 533]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 1035, 14, 0xF0F0F0);
    }

    // GLOBAL VIEW and the model plate.
    canvas.text_centered("GLOBAL VIEW", 824, 998, 20, GOLD);
    canvas.text_centered("PC-220", 982, 998, 20, GOLD);

    // Captions and labels around the key cluster.
    for (text, cx, cy) in [
        ("换算", 773, 809),
        ("汉英", 959, 809),
        ("测验", 866, 850),
        ("其他", 773, 885),
        ("记事", 959, 889),
        ("同义", 627, 860),
        ("反义", 627, 911),
        ("时态", 627, 961),
    ] {
        canvas.text_centered(text, cx, cy, 16, INK_WHITE);
    }

    // Pill keys.
    for (cx, cy, label) in PILLS {
        canvas.rounded_rect(Rect::centered(cx, cy, 72, 40), 20, 0x0A0A0F);
        canvas.gradient_rounded_rect(Rect::centered(cx, cy, 66, 34), 17, PILL_TOP, PILL_BOTTOM);
        canvas.text_centered(label, cx, cy, 20, PILL_INK);
    }

    // Round LCD-side keys.
    for (cx, cy, label) in SIDE_KEYS {
        canvas.circle(cx, cy, 16, CIRCLE);
        canvas.text_centered(label, cx, cy, 14, 0x2A2A30);
    }

    // Round function keys on the deck and their captions.
    for (cx, cy, label) in ROUND_KEYS {
        canvas.circle(cx, cy, 23, 0x0A0A0D);
        canvas.circle(cx, cy, 20, 0x2E2E37);
        canvas.circle(cx, cy - 2, 17, 0x3F3F49);
        canvas.text_centered(label, cx, cy, 20, INK_WHITE);
    }
    for (index, text) in ["插入", "删除", "查找", "修改"].into_iter().enumerate() {
        canvas.text_centered(text, ROUND_KEYS[index].0, 997, 16, CAPTION);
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
        canvas.text_centered(text, cx, 1070, 14, SUP);
    }
    for (text, cx) in [
        ("10ˣ", 103usize),
        ("eˣ", 203),
        ("y√x", 304),
        ("x²", 405),
        ("*", 910),
        ("?", 1011),
    ] {
        canvas.text_centered(text, cx, 1145, 14, SUP);
    }
    for (text, cx) in [(")", 102usize), ("X!", 203), ("orr", 304)] {
        canvas.text_centered(text, cx, 1220, 14, SUP);
    }
    canvas.text_centered("继续", 794, 1220, 16, SUP);
    canvas.text_centered("SHIFT", 290, 1297, 14, SUP);
    canvas.text_centered("-", 593, 1297, 14, SUP);
    for (cx, up) in [(978usize, true), (978, false)] {
        let cy = if up { 1140 } else { 1216 };
        canvas.triangle(cx, cy, 8, if up { (0, -1) } else { (0, 1) }, SUP);
    }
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
