//! PC530 code-drawn device skin (device-shell preview only).
//!
//! A gold-rimmed silver clamshell: the lid carries the printed frame, brand
//! line, weekday strip, the large LCD with its 1-9 ruler, the 真人发音 plate
//! and two dictionary captions, plus four legend pills on the right. Below
//! the gold barrel hinge sits the grey keypad deck with a dot-matrix speaker
//! grille, olive-green legend keys, orange pronunciation pills, the pink
//! ON/OFF button, four grey function keys and a 10x4 keypad with dark blue
//! number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const GLASS: u32 = 0xA5B69B;
const LINE: u32 = 0x272638;
const INK: u32 = 0x14141C;
const BLUE_INK: u32 = 0x11225A;
const GREY_BRAND: u32 = 0x6E6E78;
const SMALL_INK: u32 = 0x3F4859;
const FRAME: u32 = 0x1E2222;
const DECK_INK: u32 = 0x3F2B3C;
const KEY_EDGE: u32 = 0x05060B;
const KEY_TOP: u32 = 0x8E949C;
const KEY_BOTTOM: u32 = 0x42444E;
const BUBBLE: u32 = 0x304674;
const BUBBLE_INK: u32 = 0xF8FAFF;
const CYAN: u32 = 0x7BE7D8;
const RED: u32 = 0x843443;
const SUP: u32 = 0x181A24;
const GREEN_TOP: u32 = 0x84A55C;
const GREEN_BOTTOM: u32 = 0x47612E;
const ORANGE_TOP: u32 = 0xE8A750;
const ORANGE_BOTTOM: u32 = 0xC47822;
const PINK_TOP: u32 = 0xF8B6CC;
const PINK_BOTTOM: u32 = 0xC47B96;
const FPILL_TOP: u32 = 0x8A8F97;
const FPILL_BOTTOM: u32 = 0x484951;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [82, 184, 286, 388, 491, 593, 695, 797, 900, 1002];
const ROWS: [usize; 4] = [1069, 1150, 1230, 1310];
const KEY_WIDTH: usize = 83;
const KEY_HEIGHT: usize = 55;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        let x = *[355, 462, 568, 675, 782, 889].get(def.dcol as usize)?;
        return Some(Rect::centered(x, 878, 85, 41));
    }
    if def.drow == 5 {
        let x = *[345, 446, 543, 641, 757, 843, 929, 1015].get(def.dcol as usize)?;
        return Some(Rect::centered(x, 963, 60, 42));
    }
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
    draw_captions(canvas);
    for def in layout.iter().filter(|def| def.drow < 4) {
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
    (34, 457, 608),
    (37, 338, 730),
    (40, 269, 802),
    (43, 215, 857),
    (46, 168, 906),
    (49, 124, 954),
    (52, 90, 990),
    (55, 60, 1020),
    (58, 38, 1044),
    (61, 25, 1057),
    (64, 19, 1063),
    (67, 15, 1067),
    (70, 13, 1069),
    (73, 11, 1071),
    (76, 10, 1072),
    (79, 9, 1073),
    (82, 8, 1075),
    (85, 7, 1076),
    (88, 7, 1076),
    (91, 6, 1076),
    (94, 5, 1077),
    (97, 5, 1077),
    (100, 5, 1077),
    (120, 5, 1077),
    (140, 6, 1077),
    (160, 6, 1077),
    (180, 6, 1076),
    (200, 6, 1076),
    (220, 6, 1076),
    (240, 7, 1076),
    (260, 7, 1076),
    (280, 7, 1075),
    (300, 7, 1075),
    (320, 7, 1075),
    (340, 8, 1075),
    (360, 8, 1074),
    (380, 8, 1074),
    (400, 8, 1074),
    (420, 9, 1074),
    (440, 9, 1074),
    (460, 9, 1073),
    (480, 9, 1073),
    (500, 9, 1073),
    (520, 10, 1073),
    (540, 10, 1073),
    (560, 10, 1072),
    (580, 10, 1072),
    (600, 10, 1072),
    (620, 11, 1072),
    (640, 11, 1071),
    (660, 11, 1071),
    (680, 11, 1071),
    (694, 11, 1071),
    (700, 12, 1071),
    (706, 12, 1070),
    (712, 14, 1069),
    (718, 17, 1067),
    (724, 21, 1062),
    (730, 21, 1062),
    (736, 20, 1064),
    (742, 19, 1064),
    (748, 18, 1065),
    (754, 18, 1066),
    (760, 17, 1067),
    (766, 16, 1068),
    (772, 16, 1068),
    (778, 15, 1069),
    (784, 15, 1069),
    (800, 15, 1069),
    (820, 15, 1069),
    (900, 15, 1069),
    (1000, 15, 1069),
    (1100, 15, 1069),
    (1200, 15, 1069),
    (1300, 15, 1069),
    (1340, 15, 1069),
    (1348, 16, 1069),
    (1356, 17, 1068),
    (1364, 19, 1066),
    (1372, 22, 1062),
    (1380, 27, 1057),
    (1388, 35, 1049),
    (1392, 44, 1040),
    (1396, 83, 998),
    (1400, 179, 892),
    (1404, 490, 583),
    (1408, 493, 580),
    (1412, 497, 577),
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

/// Body colour by row: gold rim, silver lid, gold hinge and the grey deck.
const BODY_STOPS: &[(u16, u32)] = &[
    (34, 0xECE7D0),
    (38, 0xE0D6A3),
    (44, 0xDAD09C),
    (52, 0xB0A165),
    (60, 0x8B824A),
    (68, 0xB4AC78),
    (76, 0xCEC594),
    (82, 0x9A9271),
    (86, 0xC6C7CB),
    (92, 0xB5B6B9),
    (120, 0xB7B8BC),
    (300, 0xBDC0C4),
    (500, 0xBEBFC2),
    (600, 0xC0C0C3),
    (680, 0xC6C6C8),
    (700, 0xC7C7C9),
    (706, 0xF2ECC4),
    (712, 0xDDD5A7),
    (718, 0x9D8F57),
    (724, 0xC7BF8D),
    (730, 0xDED4A7),
    (736, 0xE9E0BA),
    (742, 0xF0E9C9),
    (748, 0xECE5C7),
    (754, 0xDED5AB),
    (760, 0xD1C697),
    (766, 0xC2B887),
    (772, 0xAEA574),
    (778, 0x938A57),
    (784, 0x1B170D),
    (790, 0xA9A29B),
    (800, 0xA8A29B),
    (808, 0xBBB6B1),
    (820, 0xC0BAB7),
    (860, 0xC4C0BD),
    (1000, 0xC4C1BE),
    (1100, 0xC4C0BD),
    (1200, 0xC2BEBB),
    (1300, 0xC2BEBB),
    (1360, 0xC2BCB9),
    (1380, 0xC5BEBB),
    (1390, 0xD6D0CC),
    (1398, 0xB2ACA6),
    (1406, 0x8A7F76),
    (1412, 0x6E645C),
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
    for y in 34..=1414usize {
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

    // Shaded ends of the barrel hinge.
    for y in 716..=748usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let dark = if y <= 742 {
            mix(body_color(y), 0x282218, 1, 1)
        } else {
            mix(body_color(y), 0x8A837B, 1, 3)
        };
        if left + 2 < 122 {
            canvas.rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: 122 - left,
                    height: 1,
                },
                0,
                dark,
            );
        }
        if right > 956 {
            canvas.rounded_rect(
                Rect {
                    x: 956,
                    y,
                    width: right - 956,
                    height: 1,
                },
                0,
                dark,
            );
        }
    }

    // Silver lid plate inset inside the gold rim.
    canvas.gradient_rounded_rect(
        Rect {
            x: 32,
            y: 84,
            width: 1017,
            height: 616,
        },
        26,
        0xB6B7BB,
        0xC8C8CA,
    );
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Printed frame line around the whole lid face.
    canvas.rounded_rect(
        Rect {
            x: 76,
            y: 123,
            width: 929,
            height: 446,
        },
        46,
        LINE,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 79,
            y: 126,
            width: 923,
            height: 440,
        },
        43,
        0xB7B8BC,
        0xC7C7C9,
    );

    // Brand line, printed over the frame.
    canvas.rounded_rect(
        Rect {
            x: 150,
            y: 96,
            width: 360,
            height: 36,
        },
        4,
        0xB8B9BD,
    );
    canvas.text_centered("文曲星", 215, 126, 34, GREY_BRAND);
    canvas.text_centered("PC530", 406, 127, 46, BLUE_INK);
    canvas.text_centered("> www.ggv.com.cn", 809, 110, 20, SMALL_INK);

    // Weekday strip above the screen.
    for (index, cx) in [553usize, 594, 635, 675, 716, 757, 798]
        .into_iter()
        .enumerate()
    {
        let label = ["日", "一", "二", "三", "四", "五", "六"][index];
        canvas.text_centered(label, cx, 140, 20, INK);
    }

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 176,
            y: 161,
            width: 747,
            height: 365,
        },
        8,
        FRAME,
    );
    canvas.rounded_rect(screen, 4, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 44,
        },
        4,
        0x4B574A,
        GLASS,
    );

    // Number ruler under the screen.
    for (index, cx) in [350usize, 399, 449, 499, 548, 598, 648, 698, 747]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 538, 20, INK);
    }

    // 真人发音 plate interrupting the frame's bottom edge.
    canvas.rounded_rect(
        Rect {
            x: 750,
            y: 548,
            width: 146,
            height: 40,
        },
        2,
        0xC1C1C4,
    );
    canvas.text_centered("真人发音", 820, 568, 28, INK);

    // Dictionary captions along the bottom of the lid.
    canvas.text_centered("精选新世纪经典美语大辞典", 300, 655, 28, INK);
    canvas.text_centered("The American Heritage Dictionary", 773, 655, 24, INK);

    // Four legend pills on the right of the panel.
    for (label, cy) in [
        ("同义", 252usize),
        ("反义", 291),
        ("时态", 331),
        ("例句", 372),
    ] {
        canvas.rounded_rect(Rect::centered(960, cy, 90, 37), 10, 0x2E313B);
        canvas.gradient_rounded_rect(Rect::centered(960, cy, 85, 32), 8, 0x939AA4, 0x7E838C);
        canvas.text_centered(label, 941, cy, 16, 0x14161F);
        canvas.triangle(988, cy, 10, (1, 0), 0xF4F6FA);
    }
}

fn draw_base(canvas: &mut Canvas) {
    // Dot-matrix speaker grille in the top-left corner of the deck.
    for row in 0..9usize {
        for column in 0..12usize {
            let x = 52 + column * 19;
            let y = 836 + row * 19;
            canvas.circle(x, y, 7, 0xEAEAE6);
            canvas.circle(x, y, 6, 0x4C4A54);
            canvas.circle(x, y, 5, 0x2A2832);
        }
    }

    // Feature labels above the green legend keys.
    for (label, cx) in [
        ("汉英", 355usize),
        ("记事", 462),
        ("换算", 568),
        ("测验", 675),
        ("游戏", 782),
        ("其它", 889),
    ] {
        canvas.text_centered(label, cx, 836, 20, DECK_INK);
    }
    // Olive-green legend keys.
    for (label, cx) in [
        ("英汉", 355usize),
        ("名片", 462),
        ("计算", 568),
        ("提醒", 675),
        ("资料", 782),
        ("时间", 889),
    ] {
        canvas.rounded_rect(Rect::centered(cx, 878, 85, 41), 17, 0x0D0D13);
        canvas.gradient_rounded_rect(Rect::centered(cx, 878, 80, 36), 15, GREEN_TOP, GREEN_BOTTOM);
        canvas.text_centered(label, cx, 878, 20, 0xF4F6EE);
    }
    // Captions above the grey function keys.
    for (label, cx) in [
        ("插入", 758usize),
        ("删除", 844),
        ("查找", 930),
        ("修改", 1016),
    ] {
        canvas.text_centered(label, cx, 925, 20, DECK_INK);
    }
    // Orange pronunciation pills.
    for (label, cx) in [("发音", 446usize), ("报时", 543), ("网络", 641)] {
        canvas.rounded_rect(Rect::centered(cx, 963, 76, 37), 15, 0x0D0D13);
        canvas.gradient_rounded_rect(
            Rect::centered(cx, 963, 71, 32),
            13,
            ORANGE_TOP,
            ORANGE_BOTTOM,
        );
        canvas.text_centered(label, cx, 963, 20, 0xFFF9F0);
    }
    // Grey round-topped function keys.
    for (index, cx) in [757usize, 843, 929, 1015].into_iter().enumerate() {
        canvas.rounded_rect(Rect::centered(cx, 964, 60, 47), 14, 0x0C0C12);
        canvas.gradient_rounded_rect(Rect::centered(cx, 964, 55, 42), 12, FPILL_TOP, FPILL_BOTTOM);
        canvas.text_centered(&format!("F{}", index + 1), cx, 964, 16, 0xF2F4F8);
    }
    // Bottom latch: a dark slot above a shaded recess.
    canvas.gradient_rounded_rect(
        Rect {
            x: 486,
            y: 1362,
            width: 116,
            height: 42,
        },
        8,
        0xC0B6AC,
        0x7C7266,
    );
    canvas.rounded_rect(
        Rect {
            x: 502,
            y: 1350,
            width: 80,
            height: 14,
        },
        3,
        0x1A130B,
    );

    // ON/OFF caption and its pink round key.
    canvas.text_centered("ON/OFF", 355, 909, 20, DECK_INK);
    canvas.circle(345, 963, 18, 0x16161D);
    canvas.circle(345, 963, 15, 0xE79DB8);
    canvas.circle(345, 969, 10, PINK_BOTTOM);
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 82usize),
        ("cos⁻¹", 184),
        ("tan⁻¹", 286),
        ("hyp", 388),
    ] {
        canvas.text_centered(text, cx, 1026, 16, SUP);
    }
    canvas.text_centered("#", 900, 1026, 16, SUP);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1002, 1024, 18, 7), 3, SUP);
    canvas.rounded_rect(Rect::centered(994, 1028, 7, 10), 3, SUP);
    canvas.rounded_rect(Rect::centered(1010, 1028, 7, 10), 3, SUP);

    for (text, cx) in [("10ˣ", 94usize), ("eˣ", 196), ("y√x", 298), ("x²", 400)] {
        canvas.text_centered(text, cx, 1108, 16, SUP);
    }
    canvas.text_centered("?", 810, 1108, 16, SUP);
    canvas.text_centered("*", 911, 1108, 16, SUP);
    canvas.text_centered("输入", 1014, 1108, 16, SUP);

    for (text, cx) in [(")", 82usize), ("X!", 184), ("o'''", 286)] {
        canvas.text_centered(text, cx, 1189, 16, SUP);
    }

    canvas.text_centered("SHIFT", 184, 1269, 16, SUP);
    canvas.text_centered("CAPS", 286, 1269, 16, SUP);
    canvas.text_centered("继续", 593, 1269, 16, SUP);
    canvas.text_centered("−", 695, 1269, 16, SUP);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 14, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 12, KEY_TOP, KEY_BOTTOM);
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
                Rect::centered(cx, cy, region.width - 10, region.height - 10),
                10,
                PINK_TOP,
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
            canvas.triangle(cx - 12, cy, 9, (0, -1), CYAN);
            canvas.text_centered("税", cx + 12, cy, 20, RED);
        }
        (2, 8) => {
            canvas.triangle(cx - 12, cy, 9, (0, -1), CYAN);
            canvas.text_centered("−", cx + 14, cy, 20, INK);
        }
        (2, 9) => {
            canvas.triangle(cx - 12, cy, 9, (0, 1), CYAN);
            canvas.text_centered("M−", cx + 14, cy, 14, CYAN);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 16, RED),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 16, INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 16, INK),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, INK);
            canvas.text_centered("AC", cx, cy + 10, 14, CYAN);
        }
        (3, 4) => bubble_cjk(canvas, region, "符号", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 20, cy, 24, INK);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, INK);
            canvas.text_centered("=", cx, cy + 10, 16, CYAN);
        }
        (3, 7) => {
            canvas.triangle(cx - 12, cy, 10, (-1, 0), CYAN);
            canvas.text_centered("+", cx + 12, cy, 20, CYAN);
        }
        (3, 8) => {
            canvas.triangle(cx - 12, cy - 2, 10, (0, 1), CYAN);
            canvas.text_centered("+", cx + 12, cy, 20, CYAN);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 2, 10, (1, 0), CYAN);
            canvas.text_centered("M+", cx + 14, cy, 14, CYAN);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, 0xF4F6FA),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 16, cy, 32, 0xF4F6FA);
    canvas.text_centered(sub, cx + 16, cy + 10, 20, 0xE4E8EE);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 18, cy, 32, 0xF4F6FA);
    let bx = cx + 18;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 27, 34), 6, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 28, BUBBLE_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 14, cy, 16, 0xF4F6FA);
    let bx = cx + 20;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 26, 34), 6, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_mark(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    let bx = cx + 12;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 26, 34), 6, BUBBLE);
    canvas.text_centered("•", bx, cy + 1, 20, BUBBLE_INK);
}
