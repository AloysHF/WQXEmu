//! PC700 code-drawn device skin (device-shell preview only).
//!
//! A silver clamshell framed in navy blue: the lid face carries the brand
//! line, the large LCD, the 1-9 ruler, www.ggv.com.tw, 真人發音 and two dotted
//! grille blocks, with four legend pills (同反義 / 變化 / 辨析 / 例句) on the
//! right. The grey keypad deck holds a dot-matrix grille, teal legend pills,
//! the yellow ON/OFF disc, three pink pills, four dark F keys and a 10x4 navy
//! keypad with teal number glyphs.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const NAVY: u32 = 0x48576E;
const GLASS: u32 = 0xA5B69B;
const INK: u32 = 0x22283A;
const CYAN: u32 = 0x8AE0D0;
const KEY_EDGE: u32 = 0x08080D;
const KEY_TOP: u32 = 0x4C5060;
const KEY_BOTTOM: u32 = 0x343745;
const TEAL_INK: u32 = 0x87E0CE;
const WHITE: u32 = 0xF2F4F8;
const TEAL_TOP: u32 = 0x93E4D8;
const TEAL_BOTTOM: u32 = 0x479D97;
const PINK_TOP: u32 = 0xEDA1B9;
const PINK_BOTTOM: u32 = 0xC77D98;
const FKEY_TOP: u32 = 0x636470;
const FKEY_BOTTOM: u32 = 0x3C404E;
const YELLOW_TOP: u32 = 0xFBE271;
const YELLOW_BOTTOM: u32 = 0xD8A542;
const SUP: u32 = 0x2A2F3E;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [82, 184, 286, 388, 490, 593, 695, 797, 900, 1002];
const ROWS: [usize; 4] = [1068, 1150, 1230, 1311];
const KEY_WIDTH: usize = 82;
const KEY_HEIGHT: usize = 56;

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
    (27, 473, 593),
    (30, 363, 705),
    (33, 301, 769),
    (36, 253, 818),
    (39, 212, 861),
    (42, 176, 898),
    (45, 143, 933),
    (48, 113, 965),
    (51, 85, 994),
    (54, 59, 1022),
    (57, 34, 1048),
    (60, 25, 1057),
    (63, 20, 1062),
    (66, 17, 1066),
    (69, 14, 1068),
    (72, 12, 1070),
    (75, 10, 1072),
    (78, 9, 1073),
    (81, 8, 1075),
    (84, 7, 1075),
    (87, 6, 1076),
    (90, 6, 1077),
    (93, 5, 1077),
    (96, 5, 1077),
    (99, 5, 1077),
    (102, 5, 1077),
    (105, 5, 1077),
    (108, 5, 1077),
    (111, 5, 1077),
    (114, 5, 1077),
    (117, 5, 1077),
    (120, 5, 1077),
    (140, 5, 1077),
    (160, 6, 1077),
    (180, 6, 1077),
    (200, 6, 1076),
    (220, 6, 1076),
    (240, 6, 1076),
    (260, 7, 1076),
    (280, 7, 1075),
    (300, 7, 1075),
    (320, 7, 1075),
    (340, 7, 1075),
    (360, 8, 1075),
    (380, 8, 1074),
    (400, 8, 1074),
    (420, 8, 1074),
    (440, 9, 1074),
    (460, 9, 1074),
    (480, 9, 1073),
    (500, 9, 1073),
    (520, 9, 1073),
    (540, 10, 1073),
    (560, 10, 1072),
    (580, 10, 1072),
    (600, 10, 1072),
    (620, 10, 1072),
    (640, 11, 1071),
    (660, 11, 1071),
    (680, 11, 1071),
    (700, 11, 1071),
    (703, 12, 1070),
    (706, 12, 1070),
    (709, 13, 1069),
    (712, 14, 1069),
    (715, 15, 1068),
    (718, 17, 1067),
    (721, 19, 1065),
    (724, 21, 1063),
    (727, 22, 1062),
    (730, 21, 1059),
    (733, 20, 1061),
    (736, 20, 1063),
    (739, 20, 1064),
    (742, 19, 1064),
    (745, 19, 1065),
    (748, 18, 1065),
    (751, 18, 1066),
    (754, 18, 1066),
    (757, 17, 1066),
    (760, 17, 1067),
    (763, 17, 1067),
    (766, 16, 1067),
    (769, 16, 1068),
    (772, 16, 1068),
    (775, 15, 1068),
    (778, 15, 1069),
    (781, 15, 1069),
    (784, 15, 1069),
    (787, 15, 1069),
    (790, 15, 1069),
    (793, 15, 1069),
    (796, 15, 1069),
    (799, 15, 1069),
    (800, 15, 1069),
    (840, 15, 1069),
    (880, 15, 1069),
    (920, 15, 1069),
    (960, 15, 1069),
    (1000, 15, 1069),
    (1040, 15, 1069),
    (1080, 15, 1069),
    (1120, 15, 1069),
    (1160, 15, 1069),
    (1200, 15, 1069),
    (1240, 15, 1069),
    (1280, 15, 1069),
    (1320, 15, 1069),
    (1360, 18, 1067),
    (1394, 51, 1032),
    (1396, 83, 996),
    (1398, 125, 949),
    (1400, 179, 891),
    (1402, 255, 810),
    (1404, 490, 583),
    (1406, 492, 582),
    (1408, 493, 580),
    (1410, 495, 579),
    (1412, 497, 577),
    (1414, 499, 576),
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

/// Body colour by row: silver lid, navy hinge and the grey deck.
const BODY_STOPS: &[(u16, u32)] = &[
    (27, 0xBBC0C7),
    (36, 0x596A82),
    (48, 0x4A5970),
    (60, 0x3C4C63),
    (66, 0x262F3F),
    (74, 0x1D222A),
    (80, 0x9FA0A2),
    (90, 0xB0B1B4),
    (110, 0xB8B9BC),
    (150, 0xBBBBBF),
    (300, 0xBDC0C5),
    (500, 0xBEBFC2),
    (600, 0xBDBEC1),
    (650, 0xC0C1C4),
    (690, 0xC0C1C4),
    (696, 0xE7E7E7),
    (702, 0x9B9B9B),
    (708, 0x606060),
    (714, 0x5B5B5B),
    (720, 0x474747),
    (726, 0x303030),
    (732, 0x606060),
    (738, 0x898989),
    (744, 0xACACAC),
    (750, 0xC6C6C6),
    (756, 0xA4A4A4),
    (762, 0x848484),
    (768, 0x727272),
    (774, 0x585858),
    (780, 0x575757),
    (784, 0x464646),
    (790, 0xA8A9AC),
    (800, 0xB2B3B6),
    (820, 0xB5B6B9),
    (850, 0xB7B8BB),
    (900, 0xB8B9BC),
    (1000, 0xB8B9BC),
    (1100, 0xB8B9BC),
    (1200, 0xB7B8BB),
    (1340, 0xB3B4B7),
    (1352, 0xAEAFB2),
    (1364, 0x8A8B8E),
    (1380, 0xA4A29B),
    (1396, 0xB1B0B2),
    (1406, 0xA8A7A6),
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
    for y in 27..=1414usize {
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

    // Navy frame around the lid face.
    for y in 27..=700usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        if right < left + 80 {
            canvas.rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: right - left + 1,
                    height: 1,
                },
                0,
                NAVY,
            );
            continue;
        }
        if y <= 78 {
            canvas.rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: right - left + 1,
                    height: 1,
                },
                0,
                NAVY,
            );
            continue;
        }
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: 26,
                height: 1,
            },
            0,
            NAVY,
        );
        canvas.rounded_rect(
            Rect {
                x: right - 25,
                y,
                width: 26,
                height: 1,
            },
            0,
            NAVY,
        );
    }

    // Latch clip in the middle of the top edge.
    canvas.rounded_rect(
        Rect {
            x: 500,
            y: 27,
            width: 86,
            height: 46,
        },
        10,
        0x5E6F8A,
    );
    canvas.rounded_rect(
        Rect {
            x: 510,
            y: 34,
            width: 66,
            height: 30,
        },
        8,
        0x71829E,
    );
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Brand line and divider rule.
    canvas.rounded_rect(
        Rect {
            x: 58,
            y: 108,
            width: 620,
            height: 4,
        },
        2,
        0x2A3448,
    );
    canvas.text_centered("哈電族", 148, 130, 34, 0x3A3F4C);
    canvas.text_centered("PC700", 350, 130, 40, 0xB9C2D2);

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 128,
            y: 122,
            width: 828,
            height: 446,
        },
        10,
        0x0E1412,
    );
    canvas.rounded_rect(screen, 6, GLASS);
    canvas.gradient_rounded_rect(
        Rect {
            x: screen.x,
            y: screen.y,
            width: screen.width,
            height: 30,
        },
        6,
        0x74806F,
        GLASS,
    );

    // Number ruler under the screen.
    for (index, cx) in [305usize, 365, 424, 484, 543, 603, 662, 721, 781]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 587, 20, INK);
    }

    // Web address and the voice plate.
    canvas.text_centered("www.ggv.com.tw", 191, 651, 20, INK);
    canvas.text_centered("真人發音", 912, 619, 28, CYAN);

    // Dotted grille blocks below the ruler.
    for row in 0..4usize {
        for column in 0..22usize {
            let x = 84 + column * 10;
            let y = 700 + row * 14;
            canvas.circle(x, y, 3, 0xECECEC);
        }
        for column in 0..25usize {
            let x = 690 + column * 10;
            let y = 700 + row * 14;
            canvas.circle(x, y, 3, 0xECECEC);
        }
    }

    // Legend pills on the right side of the panel.
    for (index, (label, cy)) in [
        ("同反義", 213usize),
        ("變化", 282),
        ("辨析", 351),
        ("例句", 420),
    ]
    .into_iter()
    .enumerate()
    {
        canvas.text_centered(label, 875, cy, 24, INK);
        canvas.triangle(930, cy, 12, (-1, 0), INK);
        canvas.rounded_rect(Rect::centered(1010, cy + 8, 76, 26), 12, 0xEFEFEF);
        canvas.text_centered(&format!("F{}", index + 1), 1010, cy + 8, 16, 0x2A3040);
    }
}

fn draw_base(canvas: &mut Canvas) {
    // Dot-matrix speaker grille in the top-left corner of the deck.
    for row in 0..9usize {
        for column in 0..12usize {
            let x = 52 + column * 19;
            let y = 836 + row * 18;
            canvas.circle(x, y, 6, 0x4C4C50);
            canvas.circle(x, y, 4, 0x1E1E22);
        }
    }

    // Feature labels above the teal legend keys.
    for (label, cx) in [
        ("漢英", 355usize),
        ("記事", 461),
        ("換算", 568),
        ("測驗", 675),
        ("遊戲", 782),
        ("其他", 889),
    ] {
        canvas.text_centered(label, cx, 836, 20, INK);
    }
    // Teal legend keys.
    for (label, cx) in [
        ("英漢", 355usize),
        ("名片", 461),
        ("計算", 568),
        ("提醒", 675),
        ("資料", 782),
        ("時間", 889),
    ] {
        canvas.rounded_rect(Rect::centered(cx, 878, 84, 40), 16, 0x0D0D13);
        canvas.gradient_rounded_rect(Rect::centered(cx, 878, 79, 35), 14, TEAL_TOP, TEAL_BOTTOM);
        canvas.text_centered(label, cx, 878, 20, WHITE);
    }
    // Captions above the dark function keys.
    for (label, cx) in [
        ("插入", 758usize),
        ("刪除", 844),
        ("查找", 930),
        ("修改", 1016),
    ] {
        canvas.text_centered(label, cx, 925, 20, INK);
    }
    // Pink pills.
    for (label, cx) in [("發音", 446usize), ("報時", 543), ("網路", 641)] {
        canvas.rounded_rect(Rect::centered(cx, 963, 78, 38), 16, 0x0D0D13);
        canvas.gradient_rounded_rect(Rect::centered(cx, 963, 73, 33), 14, PINK_TOP, PINK_BOTTOM);
        canvas.text_centered(label, cx, 963, 20, 0xFFF8FA);
    }
    // Dark function keys.
    for (index, cx) in [757usize, 843, 929, 1015].into_iter().enumerate() {
        canvas.rounded_rect(Rect::centered(cx, 962, 60, 48), 14, 0x0C0C12);
        canvas.gradient_rounded_rect(Rect::centered(cx, 962, 55, 43), 12, FKEY_TOP, FKEY_BOTTOM);
        canvas.text_centered(&format!("F{}", index + 1), cx, 962, 20, WHITE);
    }
    // ON/OFF caption and its yellow disc.
    canvas.text_centered("ON/OFF", 355, 909, 20, INK);
    canvas.circle(345, 963, 19, 0x16161D);
    canvas.circle(345, 962, 17, YELLOW_TOP);
    canvas.circle(345, 967, 12, YELLOW_BOTTOM);

    // Bottom latch plate.
    canvas.gradient_rounded_rect(
        Rect {
            x: 486,
            y: 1368,
            width: 116,
            height: 38,
        },
        8,
        0xC0BDB4,
        0x8E8A80,
    );
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 103usize),
        ("cos⁻¹", 203),
        ("tan⁻¹", 304),
        ("hyp", 406),
    ] {
        canvas.text_centered(text, cx, 1006, 16, SUP);
    }
    canvas.text_centered("#", 910, 1006, 16, SUP);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1010, 1004, 16, 7), 3, SUP);
    canvas.rounded_rect(Rect::centered(1003, 1008, 6, 9), 3, SUP);
    canvas.rounded_rect(Rect::centered(1017, 1008, 6, 9), 3, SUP);

    for (text, cx) in [("10ˣ", 103usize), ("eˣ", 203), ("y√x", 304), ("x²", 405)] {
        canvas.text_centered(text, cx, 1099, 16, SUP);
    }
    canvas.text_centered("*", 910, 1099, 16, SUP);
    canvas.text_centered("?", 1011, 1099, 16, SUP);

    for (text, cx) in [(")", 102usize), ("X!", 203), ("o'''", 304)] {
        canvas.text_centered(text, cx, 1182, 16, SUP);
    }
    canvas.text_centered("繼續", 794, 1182, 16, SUP);

    canvas.text_centered("SHIFT", 189, 1268, 16, SUP);
    canvas.text_centered("−", 593, 1268, 16, SUP);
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
        (0, 4) => number_key(canvas, region, "T", "7"),
        (0, 5) => number_key(canvas, region, "Y", "8"),
        (0, 6) => number_key(canvas, region, "U", "9"),
        (0, 7) => sub_legend(canvas, cx, cy, "I", "%"),
        (0, 8) => sub_legend(canvas, cx, cy, "O", "÷"),
        (0, 9) => sub_legend(canvas, cx, cy, "P", "MC"),
        (1, 0) => sub_legend(canvas, cx, cy, "A", "log"),
        (1, 1) => sub_legend(canvas, cx, cy, "S", "ln"),
        (1, 2) => sub_legend(canvas, cx, cy, "D", "xʸ"),
        (1, 3) => sub_legend(canvas, cx, cy, "F", "√"),
        (1, 4) => number_key(canvas, region, "G", "4"),
        (1, 5) => number_key(canvas, region, "H", "5"),
        (1, 6) => number_key(canvas, region, "J", "6"),
        (1, 7) => sub_legend(canvas, cx, cy, "K", "+/−"),
        (1, 8) => sub_legend(canvas, cx, cy, "L", "×"),
        (1, 9) => {
            canvas.rounded_rect(
                Rect::centered(cx, cy, region.width - 10, region.height - 12),
                12,
                PINK_TOP,
            );
            canvas.text_centered("輸入", cx, cy - 8, 16, WHITE);
            canvas.text_centered("MR", cx, cy + 10, 14, WHITE);
        }
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "℃"),
        (2, 4) => number_key(canvas, region, "B", "1"),
        (2, 5) => number_key(canvas, region, "N", "2"),
        (2, 6) => number_key(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx - 12, cy, 10, (0, -1), TEAL_INK);
            canvas.text_centered("稅", cx + 12, cy, 20, TEAL_INK);
        }
        (2, 8) => {
            canvas.triangle(cx - 12, cy, 10, (0, -1), TEAL_INK);
            canvas.text_centered("−", cx + 14, cy, 20, TEAL_INK);
        }
        (2, 9) => {
            canvas.triangle(cx - 12, cy, 10, (0, 1), TEAL_INK);
            canvas.text_centered("M−", cx + 14, cy, 14, TEAL_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 20, 0xE86A78),
        (3, 1) => canvas.text_centered("中英數", cx, cy, 16, WHITE),
        (3, 2) => canvas.text_centered("輸入法", cx, cy, 16, WHITE),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, WHITE);
            canvas.text_centered("AC", cx, cy + 10, 14, TEAL_INK);
        }
        (3, 4) => bubble_cjk(canvas, region, "符號", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 20, cy, 24, WHITE);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, WHITE);
            canvas.text_centered("=", cx, cy + 10, 16, TEAL_INK);
        }
        (3, 7) => {
            canvas.triangle(cx - 12, cy, 10, (-1, 0), TEAL_INK);
            canvas.text_centered("+", cx + 12, cy, 20, TEAL_INK);
        }
        (3, 8) => {
            canvas.triangle(cx - 12, cy - 2, 10, (0, 1), TEAL_INK);
            canvas.text_centered("+", cx + 12, cy, 20, TEAL_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 2, 10, (1, 0), TEAL_INK);
            canvas.text_centered("M+", cx + 14, cy, 14, TEAL_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, WHITE),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 16, cy, 32, WHITE);
    canvas.text_centered(sub, cx + 16, cy + 10, 20, TEAL_INK);
}

fn number_key(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 16, cy, 32, WHITE);
    canvas.text_centered(digit, cx + 18, cy, 28, TEAL_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 14, cy, 16, WHITE);
    canvas.text_centered(digit, cx + 20, cy, 28, TEAL_INK);
}

fn bubble_mark(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered("•", cx + 12, cy, 24, TEAL_INK);
}
