//! PC1300 code-drawn device skin (device-shell preview only).
//!
//! A black-framed clamshell: the light lid panel carries the brand line,
//! the tall green LCD with the 1-9 ruler and four F labels on its right
//! edge. The deck holds a dot-matrix speaker grille, green F1-F4 pills, the
//! ON/OFF and right-hand blue legend pills, then a 10x4 cream keypad with
//! blue number bubbles and a green MR key.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const PANEL: u32 = 0xB8B9BC;
const DECK: u32 = 0xB2ADA4;
const GLASS: u32 = 0xA3B49A;
const BRAND: u32 = 0x27497F;
const MODEL_INK: u32 = 0x1B1B1B;
const CAPTION_INK: u32 = 0x2A2A2A;
const KEY_EDGE: u32 = 0x20202A;
const KEY_TOP: u32 = 0xD9D3B4;
const KEY_BOTTOM: u32 = 0xC4BB9D;
const KEY_INK: u32 = 0x1B1E2A;
const SUB_INK: u32 = 0x2A4E8C;
const BUBBLE: u32 = 0x3C70AE;
const BUBBLE_INK: u32 = 0xF6F8FF;
const GREEN_TOP: u32 = 0xC9DE65;
const GREEN_BOTTOM: u32 = 0x768F1D;
const PILL_TOP: u32 = 0xCDD0DE;
const PILL_BOTTOM: u32 = 0x969DB6;
const SUP: u32 = 0x2C2C30;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [86, 188, 289, 390, 482, 583, 685, 795, 897, 997];
const ROWS: [usize; 4] = [1022, 1114, 1205, 1296];
const KEY_WIDTH: usize = 78;
const KEY_HEIGHT: usize = 52;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        let (x, y) = [
            (85, 828),
            (167, 828),
            (85, 921),
            (167, 921),
            (256, 823),
            (723, 828),
            (256, 926),
            (722, 925),
            (828, 823),
            (917, 823),
            (1006, 823),
            (828, 916),
            (916, 916),
            (1005, 916),
        ]
        .get(def.dcol as usize)
        .copied()?;
        return Some(Rect::centered(x, y, 56, 44));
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
    for def in layout.iter().filter(|key| key.drow < 4) {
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
    (20, 87, 996),
    (24, 59, 1024),
    (28, 48, 1036),
    (32, 40, 1044),
    (36, 34, 1050),
    (40, 30, 1055),
    (44, 26, 1058),
    (48, 23, 1062),
    (52, 20, 1065),
    (56, 17, 1067),
    (60, 15, 1070),
    (64, 13, 1072),
    (68, 11, 1073),
    (72, 10, 1075),
    (76, 8, 1077),
    (80, 7, 1078),
    (84, 6, 1079),
    (88, 5, 1080),
    (92, 4, 1081),
    (96, 4, 1081),
    (100, 3, 1082),
    (104, 3, 1082),
    (108, 3, 1082),
    (112, 2, 1083),
    (116, 2, 1083),
    (120, 2, 1083),
    (160, 2, 1083),
    (200, 2, 1083),
    (240, 2, 1083),
    (280, 2, 1083),
    (320, 2, 1083),
    (360, 2, 1083),
    (400, 2, 1083),
    (440, 2, 1083),
    (480, 2, 1083),
    (520, 2, 1083),
    (560, 2, 1083),
    (600, 2, 1083),
    (640, 2, 1082),
    (680, 3, 1080),
    (700, 7, 1077),
    (706, 8, 1075),
    (712, 9, 1075),
    (718, 11, 1074),
    (724, 12, 1073),
    (730, 14, 1071),
    (736, 12, 1073),
    (742, 12, 1073),
    (748, 11, 1074),
    (754, 10, 1075),
    (760, 9, 1075),
    (766, 8, 1077),
    (772, 7, 1078),
    (778, 6, 1079),
    (784, 5, 1080),
    (790, 5, 1080),
    (796, 4, 1081),
    (802, 3, 1082),
    (808, 2, 1083),
    (814, 2, 1083),
    (820, 2, 1083),
    (860, 2, 1083),
    (900, 2, 1083),
    (940, 2, 1083),
    (980, 2, 1083),
    (1020, 2, 1083),
    (1060, 2, 1083),
    (1100, 2, 1083),
    (1140, 2, 1083),
    (1180, 2, 1083),
    (1220, 2, 1083),
    (1260, 2, 1083),
    (1300, 2, 1083),
    (1340, 2, 1083),
    (1380, 10, 1075),
    (1396, 19, 1066),
    (1398, 20, 1065),
    (1400, 23, 1062),
    (1402, 24, 1061),
    (1404, 26, 1059),
    (1406, 29, 1056),
    (1408, 31, 1054),
    (1410, 33, 1052),
    (1412, 35, 1050),
    (1414, 40, 1045),
    (1416, 42, 1043),
    (1418, 46, 1039),
    (1420, 51, 1034),
    (1422, 57, 1028),
    (1424, 66, 1019),
    (1426, 84, 1001),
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
    (20, 0x2A2A2A),
    (30, 0x262626),
    (60, 0x242424),
    (200, 0x262626),
    (600, 0x262626),
    (700, 0x1A1A1A),
    (780, 0x232323),
    (900, 0x242424),
    (1200, 0x262626),
    (1400, 0x1E1E1E),
    (1426, 0x202020),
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
    for y in 20..=1426usize {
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

    // Light latch tab at the top centre.
    canvas.gradient_rounded_rect(Rect::centered(550, 44, 74, 26), 6, 0xF0F0EE, 0xB8B8B4);
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Light lid panel.
    canvas.rounded_rect(
        Rect {
            x: 26,
            y: 56,
            width: 1028,
            height: 616,
        },
        40,
        PANEL,
    );

    // Brand line along the top of the lid.
    canvas.text_centered("文曲星", 200, 88, 48, BRAND);
    canvas.text_centered("PC1300", 385, 88, 46, MODEL_INK);
    canvas.text_centered("www.ggv.com.cn", 915, 92, 20, MODEL_INK);

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 93,
            y: 140,
            width: 886,
            height: 412,
        },
        12,
        0x121310,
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
        0x707E6D,
        GLASS,
    );

    // Four F labels on the right edge of the panel.
    for (index, cy) in [180usize, 250, 320, 390].into_iter().enumerate() {
        canvas.text_centered(&format!("F{}", index + 1), 1008, cy, 20, 0x3A3E46);
    }

    // 1-9 ruler numbers under the screen.
    for (index, cx) in [312usize, 371, 431, 490, 550, 610, 670, 730, 789]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 582, 20, 0x33363C);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pill(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    w: usize,
    h: usize,
    top: u32,
    bottom: u32,
    label: &str,
    ink: u32,
) {
    canvas.rounded_rect(Rect::centered(cx, cy, w + 4, h + 4), h / 2 + 2, 0x1D1C24);
    canvas.gradient_rounded_rect(Rect::centered(cx, cy, w, h), h / 2, top, bottom);
    canvas.text_centered(label, cx, cy, 20, ink);
}

fn draw_base(canvas: &mut Canvas) {
    // Light deck panel.
    canvas.rounded_rect(
        Rect {
            x: 16,
            y: 768,
            width: 1051,
            height: 634,
        },
        30,
        DECK,
    );

    // Dark latch block at the bottom centre.
    canvas.rounded_rect(Rect::centered(545, 1382, 104, 40), 8, 0x222222);

    // Dot-matrix speaker grille in the middle of the deck.
    for row in 0..8usize {
        let shift = if row % 2 == 0 { 0 } else { 21 };
        for column in 0..8usize {
            canvas.circle(360 + shift + column * 42, 800 + row * 21, 6, 0x2C2A2A);
        }
    }

    // Captions above the left pill cluster.
    canvas.text_centered("插入", 85, 790, 16, CAPTION_INK);
    canvas.text_centered("删除", 167, 790, 16, CAPTION_INK);
    canvas.text_centered("查找", 85, 884, 16, CAPTION_INK);
    canvas.text_centered("修改", 167, 884, 16, CAPTION_INK);

    // F1-F4 green pills.
    for (index, (cx, cy)) in [(85usize, 828usize), (167, 828), (85, 921), (167, 921)]
        .into_iter()
        .enumerate()
    {
        draw_pill(
            canvas,
            cx,
            cy,
            54,
            44,
            GREEN_TOP,
            GREEN_BOTTOM,
            &format!("F{}", index + 1),
            0x2A3210,
        );
    }
    draw_pill(
        canvas,
        256,
        823,
        62,
        44,
        PILL_TOP,
        PILL_BOTTOM,
        "ON/OFF",
        0x1B2434,
    );
    draw_pill(
        canvas, 256, 926, 54, 44, KEY_TOP, KEY_BOTTOM, "房间", KEY_INK,
    );
    draw_pill(
        canvas,
        723,
        828,
        54,
        44,
        GREEN_TOP,
        GREEN_BOTTOM,
        "网络",
        0x2A3210,
    );
    draw_pill(
        canvas, 722, 925, 54, 44, KEY_TOP, KEY_BOTTOM, "发音", KEY_INK,
    );

    // Right-hand blue legend pills and their captions.
    for (label, cx) in [("汉英", 828usize), ("学习", 917), ("成语", 1006)] {
        canvas.text_centered(label, cx, 790, 16, CAPTION_INK);
    }
    for (label, cx) in [("记事", 828usize), ("换算", 916), ("其它", 1005)] {
        canvas.text_centered(label, cx, 884, 16, CAPTION_INK);
    }
    for (label, cx, cy) in [
        ("英汉", 828usize, 823usize),
        ("剑桥", 917, 823),
        ("新华", 1006, 823),
        ("名片", 828, 916),
        ("计算", 916, 916),
        ("时间", 1005, 916),
    ] {
        draw_pill(
            canvas,
            cx,
            cy,
            62,
            44,
            PILL_TOP,
            PILL_BOTTOM,
            label,
            0x1D2436,
        );
    }
}

fn draw_captions(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 97usize),
        ("cos⁻¹", 198),
        ("tan⁻¹", 300),
        ("hyp", 402),
    ] {
        canvas.text_centered(text, cx, 982, 16, SUP);
    }
    canvas.text_centered("#", 909, 982, 16, SUP);
    // Telephone icon: handset silhouette.
    canvas.rounded_rect(Rect::centered(1010, 978, 16, 7), 3, SUP);
    canvas.rounded_rect(Rect::centered(1003, 982, 6, 9), 3, SUP);
    canvas.rounded_rect(Rect::centered(1017, 982, 6, 9), 3, SUP);

    for (text, cx) in [("10ˣ", 98usize), ("eˣ", 200), ("y√x", 300), ("x²", 402)] {
        canvas.text_centered(text, cx, 1072, 16, SUP);
    }
    canvas.text_centered("?", 808, 1072, 16, SUP);
    canvas.text_centered("*", 909, 1072, 16, SUP);
    canvas.text_centered("输入", 1010, 1072, 14, SUP);

    for (text, cx) in [(")", 98usize), ("X!", 199), ("o'''", 300)] {
        canvas.text_centered(text, cx, 1163, 16, SUP);
    }

    canvas.text_centered("SHIFT", 188, 1256, 16, SUP);
    canvas.text_centered("反查 CAPS", 289, 1256, 14, SUP);
    canvas.text_centered("续查", 492, 1256, 16, SUP);
    canvas.text_centered("−", 593, 1256, 16, SUP);
    canvas.text_centered("√", 694, 1256, 16, SUP);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 13, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 11, KEY_TOP, KEY_BOTTOM);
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
            canvas.gradient_rounded_rect(inset(region, 3), 11, GREEN_TOP, GREEN_BOTTOM);
            canvas.text_centered("输入", cx, cy - 8, 16, 0x2A3210);
            canvas.text_centered("MR", cx, cy + 10, 18, 0x2A3210);
        }
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "℃"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => canvas.text_centered("增值税", cx, cy, 16, KEY_INK),
        (2, 8) => {
            canvas.triangle(cx - 8, cy, 9, (0, -1), SUB_INK);
            canvas.text_centered("−", cx + 14, cy, 20, SUB_INK);
        }
        (2, 9) => {
            canvas.text_centered("输入", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("M−", cx, cy + 10, 14, SUB_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 16, SUB_INK),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 16, KEY_INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 16, KEY_INK),
        (3, 3) => {
            canvas.text_centered("跳出", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("AC", cx, cy + 10, 14, SUB_INK);
        }
        (3, 4) => bubble_cjk(canvas, region, "符号", "0"),
        (3, 5) => {
            canvas.text_centered("·", cx - 20, cy, 24, KEY_INK);
            bubble_mark(canvas, region);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 16, KEY_INK);
            canvas.text_centered("=", cx, cy + 10, 16, SUB_INK);
        }
        (3, 7) => {
            canvas.triangle(cx, cy, 10, (-1, 0), SUB_INK);
        }
        (3, 8) => {
            canvas.triangle(cx - 12, cy - 2, 10, (0, 1), SUB_INK);
            canvas.text_centered("+", cx + 12, cy, 20, SUB_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 2, 10, (1, 0), SUB_INK);
            canvas.text_centered("M+", cx + 14, cy, 14, SUB_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, KEY_INK),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 14, cy, 28, KEY_INK);
    canvas.text_centered(sub, cx + 14, cy + 10, 14, SUB_INK);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 16, cy, 28, KEY_INK);
    let bx = cx + 16;
    canvas.rounded_rect(Rect::centered(bx, cy + 1, 27, 36), 7, BUBBLE);
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}

fn bubble_cjk(canvas: &mut Canvas, region: Rect, label: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(label, cx - 14, cy, 16, KEY_INK);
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
