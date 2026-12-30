//! PC560 code-drawn device skin (device-shell preview only).
//!
//! A silver wide clamshell with the LCD on the inside of the lid. The lid
//! carries the brand line, weekday strip, the LCD ringed by white dots, the
//! 1-9 ruler in yellow discs, four pale legend pills with caret buttons on
//! the right and a large honeycomb speaker grille. The grey keypad deck holds
//! yellow legend keys, four lime function keys, a pink 时间 pill and a 10x4
//! keypad with dark blue number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const GLASS: u32 = 0xA5B69B;
const BRAND_INK: u32 = 0x11184E;
const MODEL_INK: u32 = 0x0B0A24;
const SMALL_INK: u32 = 0x2C3038;
const DECK_INK: u32 = 0x5A2A3C;
const SUP: u32 = 0x8A2E4C;
const SUB_INK: u32 = 0xE2E6EE;
const KEY_EDGE: u32 = 0x05050A;
const KEY_TOP: u32 = 0xEFEFEF;
const KEY_BOTTOM: u32 = 0xCFCFD4;
const BUBBLE: u32 = 0x2C2D83;
const BUBBLE_INK: u32 = 0xF4F6FF;
const YELLOW_TOP: u32 = 0xFBE06E;
const YELLOW_BOTTOM: u32 = 0xD39E40;
const LIME_TOP: u32 = 0xBCD452;
const LIME_BOTTOM: u32 = 0x9AB52C;
const PINK_TOP: u32 = 0xC05E78;
const PINK_BOTTOM: u32 = 0xA94B68;
const CREAM_TOP: u32 = 0xD8DE9F;
const CREAM_BOTTOM: u32 = 0xCFD596;
const RULER_DISC: u32 = 0xEED85A;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [82, 184, 286, 388, 491, 593, 695, 797, 900, 1002];
const ROWS: [usize; 4] = [970, 1082, 1194, 1306];
const KEY_WIDTH: usize = 82;
const KEY_HEIGHT: usize = 60;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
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
    (23, 31, 1037),
    (26, 22, 1050),
    (29, 19, 1053),
    (32, 17, 1055),
    (35, 15, 1057),
    (38, 14, 1058),
    (41, 13, 1059),
    (44, 12, 1060),
    (47, 12, 1061),
    (50, 11, 1061),
    (53, 10, 1062),
    (56, 10, 1062),
    (59, 10, 1063),
    (62, 9, 1063),
    (65, 9, 1063),
    (68, 9, 1063),
    (71, 9, 1063),
    (74, 9, 1064),
    (77, 9, 1064),
    (80, 9, 1064),
    (83, 9, 1064),
    (86, 9, 1064),
    (89, 9, 1064),
    (92, 9, 1064),
    (95, 9, 1064),
    (98, 9, 1064),
    (101, 9, 1064),
    (104, 9, 1064),
    (107, 9, 1064),
    (110, 9, 1063),
    (113, 9, 1063),
    (116, 9, 1063),
    (119, 9, 1063),
    (120, 9, 1063),
    (140, 9, 1063),
    (160, 9, 1063),
    (180, 9, 1063),
    (200, 9, 1063),
    (220, 10, 1063),
    (240, 10, 1062),
    (260, 10, 1062),
    (280, 10, 1062),
    (300, 10, 1062),
    (320, 10, 1062),
    (340, 11, 1061),
    (360, 11, 1061),
    (380, 11, 1061),
    (400, 11, 1061),
    (420, 11, 1061),
    (440, 11, 1061),
    (460, 11, 1060),
    (480, 12, 1060),
    (500, 12, 1060),
    (520, 12, 1060),
    (540, 12, 1060),
    (560, 12, 1059),
    (580, 12, 1059),
    (600, 12, 1059),
    (620, 13, 1059),
    (640, 13, 1059),
    (660, 13, 1059),
    (680, 13, 1058),
    (700, 13, 1058),
    (703, 12, 1058),
    (706, 12, 1057),
    (709, 11, 1056),
    (712, 11, 1055),
    (715, 10, 1055),
    (718, 10, 1054),
    (721, 13, 1053),
    (724, 14, 1052),
    (727, 14, 1051),
    (730, 12, 1052),
    (733, 12, 1053),
    (736, 12, 1053),
    (739, 12, 1054),
    (742, 13, 1055),
    (745, 13, 1056),
    (748, 14, 1057),
    (751, 15, 1058),
    (754, 16, 1059),
    (757, 15, 1059),
    (760, 14, 1059),
    (763, 13, 1059),
    (766, 12, 1059),
    (769, 12, 1059),
    (772, 11, 1059),
    (775, 11, 1059),
    (778, 11, 1059),
    (781, 11, 1059),
    (784, 11, 1059),
    (787, 11, 1059),
    (790, 11, 1059),
    (793, 11, 1059),
    (796, 11, 1059),
    (799, 11, 1059),
    (800, 11, 1059),
    (840, 10, 1059),
    (880, 11, 1059),
    (920, 10, 1059),
    (960, 10, 1059),
    (1000, 10, 1059),
    (1040, 10, 1059),
    (1080, 10, 1059),
    (1120, 10, 1059),
    (1160, 10, 1059),
    (1200, 10, 1059),
    (1240, 10, 1059),
    (1280, 11, 1059),
    (1320, 10, 1059),
    (1360, 11, 1059),
    (1394, 19, 1053),
    (1396, 20, 1051),
    (1398, 21, 1050),
    (1400, 23, 1048),
    (1402, 25, 1046),
    (1404, 29, 1043),
    (1406, 55, 865),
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

/// Body colour by row: silver lid, groove, hinge, grey deck and dark base.
const BODY_STOPS: &[(u16, u32)] = &[
    (23, 0xE2E2E2),
    (26, 0x8C8C8D),
    (30, 0x848485),
    (36, 0x8C8B8D),
    (44, 0xA8A9AB),
    (52, 0xBCBCBE),
    (60, 0xD3D3D5),
    (70, 0xE7E6E7),
    (80, 0xF6F6F6),
    (90, 0xF9F9FA),
    (100, 0xF6F6F6),
    (110, 0xE8E9E9),
    (120, 0xD7D8DA),
    (128, 0xD0D0D1),
    (136, 0x706F6F),
    (144, 0x666566),
    (152, 0x5D5D5D),
    (160, 0x4F5050),
    (170, 0x454646),
    (180, 0x424343),
    (190, 0x424242),
    (200, 0x434343),
    (210, 0x21201F),
    (218, 0xA6A7AA),
    (240, 0xAFAFB2),
    (300, 0xB3B3B8),
    (400, 0xB2B3B5),
    (500, 0xB4B4B9),
    (600, 0xB5B6BA),
    (640, 0xB4B4B8),
    (660, 0xB2B2B6),
    (680, 0xB4B5B8),
    (700, 0xB5B6BA),
    (710, 0xB7B8BB),
    (720, 0xCECFD2),
    (730, 0x545455),
    (740, 0xF7F6F5),
    (750, 0x818183),
    (760, 0x4F5050),
    (770, 0x434547),
    (780, 0xB0B0B4),
    (790, 0xA6A6AA),
    (800, 0xB0B0B4),
    (830, 0xB5B6BA),
    (860, 0xBABBBE),
    (900, 0xBEBFC2),
    (960, 0xB8B8BB),
    (1050, 0xB9B9BD),
    (1150, 0xB8B9BD),
    (1250, 0xB8B8BC),
    (1330, 0xB3B4B8),
    (1350, 0xB1B1B4),
    (1360, 0x959598),
    (1370, 0x757577),
    (1380, 0x515153),
    (1390, 0x5F6061),
    (1400, 0x787877),
    (1410, 0x7C7D7C),
];

fn body_color(y: usize) -> u32 {
    if y <= BODY_STOPS[0].0 as usize {
        return BODY_STOPS[0].1;
    }
    for pair in BODY_STOPS.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let span_rows = (y1 - y0).max(1) as u32;
            let t = (y - y0 as usize) as u32;
            return mix(c0, c1, span_rows - t, t);
        }
    }
    BODY_STOPS[BODY_STOPS.len() - 1].1
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 23..=1406usize {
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

    // Recessed latch slot on the top edge of the lid.
    canvas.rounded_rect(
        Rect {
            x: 514,
            y: 214,
            width: 54,
            height: 30,
        },
        7,
        0x56565C,
    );
    canvas.rounded_rect(
        Rect {
            x: 516,
            y: 240,
            width: 50,
            height: 8,
        },
        4,
        0xA2A2A6,
    );
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Brand line and the model plate.
    canvas.text_centered("文曲星", 136, 239, 40, BRAND_INK);
    canvas.text_centered("PC560", 653, 240, 46, MODEL_INK);
    canvas.text_centered("> www.ggv.com.cn", 606, 678, 20, SMALL_INK);

    // Weekday strip above the screen.
    for (index, cx) in [409usize, 450, 491, 532, 572, 613, 653]
        .into_iter()
        .enumerate()
    {
        let label = ["日", "一", "二", "三", "四", "五", "六"][index];
        canvas.text_centered(label, cx, 274, 20, 0x14161C);
    }

    // Ring of white dots around the screen bezel.
    for i in 0..25usize {
        let x = 56 + i * 28;
        if x > 752 {
            break;
        }
        canvas.circle(x, 289, 8, 0xF4F4F4);
        canvas.circle(x, 592, 8, 0xF4F4F4);
    }
    for i in 0..11usize {
        let y = 297 + i * 28;
        if y > 588 {
            break;
        }
        canvas.circle(52, y, 8, 0xF4F4F4);
        canvas.circle(758, y, 8, 0xF4F4F4);
    }

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 61,
            y: 300,
            width: 690,
            height: 284,
        },
        12,
        0x101210,
    );
    canvas.rounded_rect(screen, 6, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 26,
        },
        6,
        0x74806F,
        GLASS,
    );

    // Number ruler in yellow discs under the screen.
    for (index, cx) in [206usize, 255, 305, 355, 404, 454, 504, 554, 604]
        .into_iter()
        .enumerate()
    {
        canvas.circle(cx, 605, 18, RULER_DISC);
        canvas.text_centered(&(index + 1).to_string(), cx, 605, 20, 0x2A2A3C);
    }

    // Four pale legend pills with their caret buttons beside the screen.
    for (label, cy) in [
        ("同义", 348usize),
        ("反义", 389),
        ("时态", 430),
        ("例句", 471),
    ] {
        canvas.rounded_rect(Rect::centered(730, cy, 78, 38), 19, 0x2A2A2E);
        canvas.gradient_rounded_rect(Rect::centered(730, cy, 72, 32), 16, CREAM_TOP, CREAM_BOTTOM);
        canvas.text_centered(label, 722, cy, 16, 0x1A1A22);
        canvas.circle(764, cy, 14, 0x1A1A22);
        canvas.triangle(760, cy, 9, (-1, 0), 0xF2F2F2);
    }

    // Honeycomb speaker grille on the right of the lid.
    for column in 0..21usize {
        let x = 843 + column * 19 / 2;
        let start = if column % 2 == 0 { 251usize } else { 232 };
        let mut y = start;
        while y <= 700 {
            canvas.circle(x, y, 8, 0xE6E6E4);
            canvas.circle(x, y, 6, 0x2B2B2D);
            y += 38;
        }
    }
}

fn draw_base(canvas: &mut Canvas) {
    // Captions above the coloured keys.
    for (label, cx) in [
        ("自建", 83usize),
        ("记忆", 168),
        ("学习", 254),
        ("秘书", 340),
        ("换算", 426),
        ("插入", 515),
        ("删除", 599),
        ("查找", 684),
        ("修改", 768),
        ("其他", 988),
    ] {
        canvas.text_centered(label, cx, 826, 20, DECK_INK);
    }

    // Yellow legend pills.
    for (label, cx) in [
        ("英汉", 83usize),
        ("剑桥", 169),
        ("汉语", 255),
        ("成语", 341),
        ("计算", 427),
    ] {
        canvas.rounded_rect(Rect::centered(cx, 870, 72, 42), 18, 0x15151C);
        canvas.gradient_rounded_rect(
            Rect::centered(cx, 870, 67, 36),
            16,
            YELLOW_TOP,
            YELLOW_BOTTOM,
        );
        canvas.text_centered(label, cx, 870, 20, 0x241C24);
    }

    // Lime round function keys.
    for (index, cx) in [515usize, 599, 684, 768].into_iter().enumerate() {
        canvas.circle(cx, 869, 21, 0x15151C);
        canvas.circle(cx, 868, 19, LIME_TOP);
        canvas.circle(cx, 871, 15, LIME_BOTTOM);
        canvas.text_centered(&format!("F{}", index + 1), cx, 869, 16, 0xF8FAF0);
    }

    // ON/OFF caption and the pink pill.
    canvas.text_centered("ON/OFF", 902, 866, 20, DECK_INK);
    canvas.rounded_rect(Rect::centered(988, 869, 84, 42), 18, 0x15151C);
    canvas.gradient_rounded_rect(Rect::centered(988, 869, 79, 36), 16, 0xBC5B75, 0x8B3B56);
    canvas.text_centered("时间", 988, 869, 16, 0x1D2032);

    // Bright latch strips in the dark bottom band.
    canvas.rounded_rect(
        Rect {
            x: 504,
            y: 1360,
            width: 76,
            height: 12,
        },
        3,
        0xB6B6B8,
    );
    canvas.rounded_rect(
        Rect {
            x: 504,
            y: 1378,
            width: 76,
            height: 8,
        },
        3,
        0xBEBEC0,
    );
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 93usize),
        ("cos⁻¹", 195),
        ("tan⁻¹", 297),
        ("hyp", 400),
    ] {
        canvas.text_centered(text, cx, 923, 16, SUP);
    }
    canvas.text_centered("#", 912, 923, 16, SUP);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1014, 921, 18, 7), 3, SUP);
    canvas.rounded_rect(Rect::centered(1006, 925, 7, 10), 3, SUP);
    canvas.rounded_rect(Rect::centered(1022, 925, 7, 10), 3, SUP);

    for (text, cx) in [("10ˣ", 94usize), ("eˣ", 196), ("y√x", 298), ("x²", 400)] {
        canvas.text_centered(text, cx, 1036, 16, SUP);
    }
    canvas.text_centered("?", 809, 1036, 16, SUP);
    canvas.text_centered("*", 911, 1036, 16, SUP);

    for (text, cx) in [(")", 93usize), ("X!", 195), ("o'''", 298)] {
        canvas.text_centered(text, cx, 1148, 16, SUP);
    }

    canvas.text_centered("SHIFT", 184, 1260, 16, SUP);
    canvas.text_centered("CAPS", 286, 1260, 16, SUP);
    canvas.text_centered("继续", 490, 1260, 16, SUP);
    canvas.text_centered("−", 593, 1260, 16, SUP);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 16, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 4), 13, KEY_TOP, KEY_BOTTOM);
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
        (1, 9) => {
            canvas.rounded_rect(
                Rect::centered(cx, cy, region.width - 8, region.height - 10),
                12,
                LIME_BOTTOM,
            );
            canvas.text_centered("输入", cx, cy - 8, 16, 0xFFFFFF);
            canvas.text_centered("MR", cx, cy + 10, 14, 0xFFFFFF);
        }
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "℃"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx - 10, cy, 10, (0, -1), PINK_TOP);
            canvas.text_centered("税", cx + 12, cy, 16, 0x1A1A22);
        }
        (2, 8) => {
            canvas.triangle(cx - 12, cy, 10, (0, -1), PINK_TOP);
            canvas.text_centered("−", cx + 12, cy, 20, 0x1A1A22);
        }
        (2, 9) => {
            canvas.triangle(cx - 14, cy, 10, (0, 1), PINK_TOP);
            canvas.text_centered("M−", cx + 12, cy, 14, 0x1A1A22);
        }
        (3, 0) => {
            canvas.rounded_rect(
                Rect::centered(cx, cy, region.width - 10, region.height - 14),
                12,
                PINK_BOTTOM,
            );
            canvas.text_centered("求助", cx, cy, 20, 0x1E1620);
        }
        (3, 1) => canvas.text_centered("中英数", cx, cy, 16, 0x1A1A22),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 16, 0x1A1A22),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, 0x1A1A22);
            canvas.text_centered("AC", cx, cy + 10, 14, 0x1A1A22);
        }
        (3, 4) => bubble_cjk(canvas, region, "符号", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 16, cy, 24, 0x1A1A22);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, 0x1A1A22);
            canvas.text_centered("=", cx, cy + 10, 16, 0x1A1A22);
        }
        (3, 7) => {
            canvas.triangle(cx - 2, cy, 12, (-1, 0), PINK_TOP);
        }
        (3, 8) => {
            canvas.triangle(cx - 10, cy - 2, 11, (0, 1), PINK_TOP);
            canvas.text_centered("+", cx + 14, cy, 20, 0x1A1A22);
        }
        (3, 9) => {
            canvas.triangle(cx - 14, cy - 2, 11, (1, 0), PINK_TOP);
            canvas.text_centered("M+", cx + 12, cy, 14, 0x1A1A22);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, 0x1A1A22),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 12, cy, 28, 0x16161E);
    canvas.text_centered(sub, cx + 12, cy + 10, 14, SUB_INK);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 14, cy, 28, 0x16161E);
    let bx = cx + 14;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 26, 32), 5, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 12, cy - 8, 16, 0x1A1A22);
    canvas.text_centered(label, cx - 12, cy + 10, 16, 0x1A1A22);
    let bx = cx + 16;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 24, 32), 5, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_mark(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    let bx = cx + 12;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 24, 32), 5, BUBBLE);
    canvas.text_centered("•", bx, cy + 1, 20, BUBBLE_INK);
}
