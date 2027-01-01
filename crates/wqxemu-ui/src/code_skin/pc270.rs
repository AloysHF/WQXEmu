//! PC270 code-drawn device skin (device-shell preview only).
//!
//! A periwinkle-blue clamshell: the inside of the lid carries the printed
//! function chart (light-blue section blocks with the 12万 / 600组 badges, a
//! tree of items, two columns of blue key-legend boxes and the warranty
//! line), a barrel hinge, then the silver base: a lavender panel holding the
//! brand title, the green LCD and the F1-F3 keys, a speaker grille on the
//! right, six coloured pill keys and four round F keys above a 10x4 navy
//! keypad with pale yellow number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK: u32 = 0xE9EDF7;
const INK_WHITE: u32 = 0xF7F9FD;
const HEADER_BG: u32 = 0x9FCFEF;
const HEADER_INK: u32 = 0x17305B;
const RULE: u32 = 0xB8D7F7;
const BOX_LINE: u32 = 0xA9C7E8;
const PLATE: u32 = 0xBEBDCD;
const GLASS: u32 = 0xA3B49A;
const TITLE: u32 = 0x1B1D28;
const SUBTITLE: u32 = 0x1B1D28;
const CAPTION: u32 = 0x8A2753;
const SUP: u32 = 0x1A1838;
const KEY_EDGE: u32 = 0x08080D;
const KEY_TOP: u32 = 0x2F2D54;
const KEY_BOTTOM: u32 = 0x100E28;
const PILL_TOP: u32 = 0x5FBFCC;
const PILL_BOTTOM: u32 = 0x095869;
const PILL_INK: u32 = 0xFFFFFF;
const ONOFF_TOP: u32 = 0xC55071;
const ONOFF_BOTTOM: u32 = 0x7A233D;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [88, 189, 290, 391, 492, 593, 694, 795, 896, 996];
const ROWS: [usize; 4] = [1146, 1210, 1273, 1336];
const KEY_WIDTH: usize = 74;
const KEY_HEIGHT: usize = 46;

/// Round function keys above the keypad, and the round LCD-side keys.
const ROUND_KEYS: [(usize, usize, &str); 4] = [
    (780, 1080, "F1"),
    (858, 1080, "F2"),
    (936, 1080, "F3"),
    (1014, 1080, "F4"),
];
const SIDE_KEYS: [(usize, usize, &str); 3] = [(677, 843, "F1"), (677, 886, "F2"), (677, 928, "F3")];
/// Pill keys beside the LCD: (cx, cy, label).
const PILLS: [(usize, usize, &str); 5] = [
    (84, 1080, "汉英"),
    (189, 1080, "名片"),
    (294, 1080, "计算"),
    (399, 1080, "提醒"),
    (504, 1080, "时间"),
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
    super::pc_keypad::captions(canvas, wqxemu_core::MachineModel::Pc270, COLUMNS, ROWS, SUP);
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
    (24, 418, 665),
    (27, 269, 815),
    (30, 174, 911),
    (33, 100, 985),
    (36, 79, 1007),
    (39, 67, 1018),
    (42, 59, 1026),
    (45, 52, 1033),
    (48, 47, 1038),
    (51, 42, 1043),
    (54, 38, 1047),
    (57, 35, 1051),
    (60, 32, 1054),
    (63, 29, 1057),
    (66, 26, 1059),
    (69, 24, 1061),
    (72, 22, 1063),
    (75, 20, 1065),
    (78, 19, 1067),
    (81, 17, 1068),
    (84, 16, 1070),
    (87, 15, 1071),
    (90, 14, 1072),
    (93, 13, 1073),
    (96, 12, 1074),
    (99, 11, 1075),
    (102, 11, 1075),
    (105, 10, 1076),
    (108, 10, 1077),
    (111, 9, 1077),
    (114, 9, 1077),
    (117, 9, 1078),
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
    (660, 9, 1078),
    (663, 9, 1077),
    (666, 9, 1077),
    (669, 9, 1077),
    (672, 10, 1076),
    (675, 11, 1075),
    (678, 11, 1075),
    (681, 12, 1074),
    (684, 13, 1073),
    (687, 14, 1072),
    (690, 16, 1071),
    (693, 17, 1069),
    (696, 19, 1068),
    (699, 21, 1066),
    (702, 23, 1064),
    (705, 26, 1061),
    (708, 30, 1059),
    (711, 34, 1055),
    (714, 39, 1051),
    (717, 47, 1046),
    (720, 59, 1040),
    (723, 131, 1032),
    (726, 135, 950),
    (729, 68, 1035),
    (732, 140, 1044),
    (735, 38, 1050),
    (738, 33, 1055),
    (741, 29, 1058),
    (744, 25, 1061),
    (747, 23, 1064),
    (750, 20, 1066),
    (753, 18, 1068),
    (756, 17, 1070),
    (759, 15, 1071),
    (760, 15, 1072),
    (800, 8, 1078),
    (840, 7, 1079),
    (880, 6, 1081),
    (920, 5, 1081),
    (960, 5, 1082),
    (1000, 4, 1082),
    (1040, 4, 1083),
    (1080, 4, 1083),
    (1120, 4, 1083),
    (1160, 5, 1082),
    (1200, 5, 1081),
    (1240, 6, 1081),
    (1280, 7, 1080),
    (1320, 8, 1078),
    (1360, 13, 1073),
    (1396, 38, 1046),
    (1398, 40, 1043),
    (1400, 43, 1040),
    (1402, 47, 1037),
    (1404, 51, 1032),
    (1406, 55, 1028),
    (1408, 60, 1022),
    (1410, 67, 1015),
    (1412, 76, 1006),
    (1414, 93, 992),
    (1416, 153, 921),
    (1418, 224, 841),
    (1420, 334, 728),
    (1422, 496, 589),
    (1424, 496, 589),
    (1426, 497, 588),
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
    (24, 0xE4E6EC),
    (26, 0x7B93D4),
    (30, 0x9EB0E3),
    (33, 0x798ECA),
    (36, 0x7D92CF),
    (40, 0x536BAB),
    (44, 0x1F3162),
    (50, 0x465587),
    (56, 0x5C70A8),
    (62, 0x677CB6),
    (70, 0x6E82BC),
    (80, 0x7186C0),
    (90, 0x7287C2),
    (100, 0x7388C3),
    (105, 0x26242A),
    (110, 0x7388C3),
    (596, 0x7388C3),
    (600, 0x2F303D),
    (604, 0x7288C5),
    (620, 0x7188C5),
    (640, 0x7087C5),
    (660, 0x7188C7),
    (680, 0x768DCC),
    (686, 0x8B9DD7),
    (690, 0x6D87CA),
    (696, 0x8CA0DA),
    (702, 0x667DBD),
    (710, 0x495F93),
    (718, 0x8296D1),
    (726, 0xECEAE8),
    (740, 0xECE8E3),
    (748, 0xD0CAC2),
    (755, 0xEDEAE5),
    (770, 0xF0EDE9),
    (790, 0xEAE7E3),
    (1040, 0xE9E6E1),
    (1300, 0xEAE7E2),
    (1360, 0xF4F1EC),
    (1400, 0xE2DDD3),
    (1404, 0xBCB5A6),
    (1408, 0xECE8E3),
    (1412, 0xE8E3DB),
    (1416, 0xA89E8C),
    (1420, 0xBFB7A6),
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

    // Dark navy printed panel inset into the lid.
    canvas.rounded_rect(
        Rect {
            x: 104,
            y: 106,
            width: 878,
            height: 491,
        },
        18,
        0x17366D,
    );

    // Barrel hinge across the middle.
    for y in 700..=760usize {
        let color = match y {
            700..=707 => 0x667DBD,
            708..=715 => 0x495F93,
            716..=724 => 0x8296D1,
            725..=732 => 0x768CC7,
            733..=740 => 0x596EA8,
            741..=749 => 0x4C5C8B,
            750..=752 => 0x191921,
            _ => 0xE6E3DF,
        };
        let inset = if (706..=756).contains(&y) { 0 } else { 24 };
        canvas.rounded_rect(
            Rect {
                x: 141 + inset,
                y,
                width: 803 - inset * 2,
                height: 1,
            },
            0,
            color,
        );
    }

    // Recessed latch tab at the bottom centre.
    canvas.rounded_rect(
        Rect {
            x: 500,
            y: 1368,
            width: 94,
            height: 38,
        },
        10,
        0x727579,
    );
    canvas.rounded_rect(
        Rect {
            x: 540,
            y: 1370,
            width: 4,
            height: 34,
        },
        2,
        0x5A5D62,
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

/// Blue legend box on the lower half of the lid, with one or two lines.
fn legend_box(canvas: &mut Canvas, x: usize, y: usize, lines: [&str; 2], _filled: bool) {
    let width = 58usize;
    let height = 40usize;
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
        0x183669,
    );
    if lines[1].is_empty() {
        canvas.text_centered(lines[0], x + width / 2, y + height / 2, 16, INK_WHITE);
    } else {
        canvas.text_centered(lines[0], x + width / 2, y + 12, 16, INK_WHITE);
        canvas.text_centered(lines[1], x + width / 2, y + 29, 16, INK_WHITE);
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
    ("智能单词训练", 298, 237, 137, 27),
];

/// Item rows under the section blocks: (text, x, centre y).
const ITEMS: &[(&str, i32, i32)] = &[
    ("英汉字典", 154, 166),
    ("汉英字典", 154, 193),
    ("生字库", 154, 220),
    ("同义词", 154, 247),
    ("反义词", 154, 274),
    ("不规则动词", 154, 301),
    ("备忘录", 310, 166),
    ("帐本", 310, 193),
    ("储蓄", 310, 220),
    ("单词测验", 310, 280),
    ("记忆曲线背单词", 310, 307),
    ("约会提醒", 473, 224),
    ("纪念日提醒", 473, 251),
    ("每日定时提醒", 473, 279),
    ("看上次提醒", 473, 306),
    ("商用计算", 644, 224),
    ("科学计算", 644, 251),
    ("单位换算", 644, 279),
    ("汇率换算", 644, 306),
    ("课程表", 803, 166),
    ("备份", 803, 193),
    ("定时器", 803, 220),
    ("秒表", 803, 247),
    ("资料类", 803, 274),
    ("系统设置", 803, 301),
];

/// Left column of boxed legends: (box lines, text lines, top).
const LEGEND_LEFT: &[([&str; 2], [&str; 3], usize)] = &[
    (["ON/", "OFF"], ["系统开关", "", ""], 335),
    (["求助", ""], ["当前功能联机求助", "", ""], 380),
    (["输入", "M-"], ["输入认可; 存储器 “-” 操作", "", ""], 424),
    (
        ["跳出", "AC"],
        ["计算时清除; 其它状态跳出当前功能", "", ""],
        468,
    ),
    (
        ["继续", "增值税"],
        ["继续查找； 商用计算器中计算增值税", "", ""],
        513,
    ),
];

/// Right column of boxed legends.
const LEGEND_RIGHT: &[([&str; 2], [&str; 2], usize)] = &[
    (
        ["Shift", "中英数"],
        ["全拼、五笔、双拼、英文或数字间切换", "特殊功能"],
        343,
    ),
    (
        ["符号", "0"],
        ["中文或英文状态下, 输入符号;", "数字状态下, 输入数字 “0”"],
        401,
    ),
    (
        ["空格", "="],
        [
            "输入空格; 计算器中作 “=”;",
            "查看记录数、剩余空间或收支情况",
        ],
        460,
    ),
    (
        ["P MC", ""],
        ["计算器存储器清除; 五种电话符号切换", ""],
        516,
    ),
];

fn draw_lid_print(canvas: &mut Canvas) {
    for (label, x, y, width, height) in SECTION_BLOCKS {
        header_block(canvas, *x, *y, *width, *height, label);
    }
    for &(text, x, y) in ITEMS {
        let left = x as usize - 16;
        let top = match x {
            327 if y >= 275 => 265,
            490 | 661 => 208,
            _ => 150,
        };
        canvas.line(left, top, left, y as usize, 1, RULE);
        canvas.line(left, y as usize, left + 11, y as usize, 1, RULE);
        text_left(canvas, text, x, y, 20, INK);
    }

    // Quantity badges beside the first two headings.
    text_left(canvas, "12万", 232, 135, 16, INK_WHITE);
    text_left(canvas, "600组", 552, 135, 16, INK_WHITE);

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
            [354, 400, 444, 488, 532][index],
            16,
            INK,
        );
    }
    for (index, (frame, lines, top)) in LEGEND_RIGHT.iter().enumerate() {
        legend_box(canvas, 548, *top, *frame, false);
        match index {
            0 => {
                text_left(canvas, lines[0], 616, 351, 16, INK);
                text_left(canvas, lines[1], 616, 372, 16, INK);
            }
            1 => {
                text_left(canvas, lines[0], 616, 410, 16, INK);
                text_left(canvas, lines[1], 616, 431, 16, INK);
            }
            2 => {
                text_left(canvas, lines[0], 616, 469, 16, INK);
                text_left(canvas, lines[1], 616, 490, 16, INK);
            }
            _ => text_left(canvas, lines[0], 616, 535, 16, INK),
        }
    }
    // Warranty notice printed along the bottom of the lid.
    text_left(
        canvas,
        "凭盖有售点印章的质保卡方可享受质保",
        348,
        571,
        22,
        INK,
    );
    canvas.rounded_rect(
        Rect {
            x: 826,
            y: 570,
            width: 132,
            height: 3,
        },
        0,
        0xB8D7F7,
    );
}

fn draw_base(canvas: &mut Canvas, screen: Rect) {
    // Lavender panel carrying the title row, the LCD and the F1-F3 keys.
    canvas.rounded_rect(
        Rect {
            x: 51,
            y: 788,
            width: 672,
            height: 226,
        },
        16,
        PLATE,
    );

    canvas.text_centered_bold("PC270", 650, 801, 16, TITLE);
    // Gray bezel inside the panel.
    canvas.rounded_rect(
        Rect {
            x: 85,
            y: 826,
            width: 618,
            height: 154,
        },
        10,
        0x898B95,
    );

    // Title row.
    canvas.text_centered("文曲星", 160, 802, 34, TITLE);
    canvas.text_centered("电子字典", 279, 802, 20, SUBTITLE);
    for (index, text) in ["日", "一", "二", "三", "四", "五", "六"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(
            text,
            [391usize, 421, 451, 481, 511, 540, 570][index],
            802,
            16,
            0x1B1D28,
        );
    }
    canvas.text_centered("PC270", 649, 802, 20, 0x1B1D28);

    // Screen recess and green glass.
    canvas.rounded_rect(
        Rect {
            x: 104,
            y: 823,
            width: 514,
            height: 159,
        },
        6,
        0x070909,
    );
    canvas.rounded_rect(screen, 4, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 14,
        },
        4,
        0x707F6C,
        GLASS,
    );

    // Round F keys beside the screen with their captions.
    for (index, (cx, cy, label)) in SIDE_KEYS.iter().enumerate() {
        canvas.circle(*cx, *cy, 15, 0x4C5367);
        canvas.text_centered(label, *cx, *cy, 14, 0xE4E7F0);
        canvas.text_centered(["同义", "反义", "时态"][index], 640, *cy, 16, 0x1B1D28);
    }

    // Number ruler under the screen.
    for (index, x) in [209usize, 264, 320, 377, 432, 489, 545]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 995, 14, 0x1B1D28);
    }

    // Speaker grille on the right of the panel.
    for row in 0..12usize {
        for column in 0..12usize {
            let cx = 773 + column * 20;
            let cy = 791 + row * 17;
            canvas.circle(cx, cy, 6, 0xF6FAFB);
            canvas.circle(cx, cy - 1, 5, 0x4D4646);
            canvas.line(cx - 2, cy, cx + 2, cy, 1, 0xD0C5BC);
        }
    }

    // Pill captions above the key cluster.
    for (text, cx) in [
        ("汉英", 84usize),
        ("记事", 189),
        ("换算", 294),
        ("测验", 399),
        ("其他", 504),
    ] {
        canvas.text_centered(text, cx, 1042, 16, CAPTION);
    }
    for (index, text) in ["插入", "删除", "查找", "修改"].into_iter().enumerate() {
        canvas.text_centered(text, ROUND_KEYS[index].0, 1042, 16, CAPTION);
    }

    // Coloured pill keys.
    for (cx, cy, label) in PILLS {
        canvas.rounded_rect(Rect::centered(cx, cy, 76, 42), 10, 0x0A0A0F);
        canvas.gradient_rounded_rect(Rect::centered(cx, cy, 70, 36), 8, PILL_TOP, PILL_BOTTOM);
        canvas.text_centered(label, cx, cy, 20, PILL_INK);
    }
    canvas.rounded_rect(Rect::centered(636, 1080, 76, 42), 10, 0x0A0A0F);
    canvas.gradient_rounded_rect(Rect::centered(636, 1080, 70, 36), 8, 0xEFB96E, 0xBF7420);
    canvas.text_centered("发音", 636, 1080, 20, 0xFFFFFF);

    // Square function keys on the right.
    for (cx, cy, label) in ROUND_KEYS {
        canvas.rounded_rect(Rect::centered(cx, cy, 41, 41), 6, 0x0C0C12);
        canvas.gradient_rounded_rect(Rect::centered(cx, cy, 35, 35), 4, KEY_TOP, KEY_BOTTOM);
        canvas.text_centered(label, cx, cy, 16, INK_WHITE);
    }
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match (def.drow, def.dcol) {
        (3, 0) => {
            canvas.rounded_rect(region, 7, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 3), 5, ONOFF_TOP, ONOFF_BOTTOM);
            canvas.text_centered("ON/", cx, cy - 8, 14, 0xFFFFFF);
            canvas.text_centered("OFF", cx, cy + 8, 14, 0xFFFFFF);
        }
        (2, 9) => {
            canvas.rounded_rect(region, 7, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 3), 5, 0xFFC771, 0x8B5A24);
            canvas.text_centered("输入", cx, cy - 8, 16, 0xFFFFFF);
            canvas.text_centered("M−", cx, cy + 9, 14, 0x3A2008);
        }
        _ => {
            canvas.rounded_rect(region, 7, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 3), 5, KEY_TOP, KEY_BOTTOM);
            super::pc_keypad::draw(
                canvas,
                wqxemu_core::MachineModel::Pc270,
                region,
                def.drow,
                def.dcol,
            );
        }
    }
}
