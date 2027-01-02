//! PC1300 code-drawn device skin.
//!
//! A black-framed clamshell: the light lid panel carries the brand line,
//! the tall green LCD with the 1-9 ruler and four F labels on its right
//! edge. The deck holds a dot-matrix speaker grille, green F1-F4 pills, the
//! ON/OFF and right-hand blue legend pills, then a 10x4 cream keypad with
//! blue number bubbles and a green MR key.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const PANEL: u32 = 0xB8B9BC;
const DECK: u32 = 0xB2ABA3;
const GLASS: u32 = 0xA3B49A;
const BRAND: u32 = 0x145170;
const MODEL_INK: u32 = 0x192355;
const CAPTION_INK: u32 = 0x1F334F;
const KEY_EDGE: u32 = 0x20202A;
const KEY_TOP: u32 = 0xD9D3B4;
const KEY_BOTTOM: u32 = 0xC4BB9D;
const KEY_INK: u32 = 0x1B1E2A;
const GREEN_TOP: u32 = 0xC9DE65;
const GREEN_BOTTOM: u32 = 0x768F1D;
const PILL_TOP: u32 = 0xCDD0DE;
const PILL_BOTTOM: u32 = 0x969DB6;
const SUP: u32 = 0x70213C;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [86, 188, 289, 390, 492, 593, 695, 795, 897, 997];
const ROWS: [usize; 4] = [1023, 1114, 1205, 1297];
const KEY_WIDTH: usize = 81;
const KEY_HEIGHT: usize = 58;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        let (x, y) = [
            (85, 824),
            (167, 824),
            (85, 916),
            (167, 916),
            (256, 823),
            (723, 824),
            (256, 917),
            (722, 917),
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
    super::pc_keypad::captions(
        canvas,
        wqxemu_core::MachineModel::Pc1300,
        COLUMNS,
        ROWS,
        SUP,
    );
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
    (20, 0x1F334F),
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
            width: 1031,
            height: 620,
        },
        40,
        PANEL,
    );

    // Brand line along the top of the lid.
    canvas.text_centered_bold("文曲星", 194, 110, 40, BRAND);
    canvas.text_centered_bold("PC1300", 376, 111, 36, MODEL_INK);
    canvas.text_centered_bold("www.ggv.com.cn", 877, 111, 24, MODEL_INK);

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
    for (i, label) in ["同反义", "相关字", "辨析", "例句"].iter().enumerate() {
        let cy = 175 + i * 75;
        canvas.text_centered_bold(label, 918, cy, 20, KEY_INK);
        canvas.ring(1009, cy, 20, 1, 0x949598);
        canvas.text_centered_bold(&format!("F{}", i + 1), 1009, cy, 16, KEY_INK);
    }
    canvas.ellipse(536, 584, 427, 9, 0xA7A8AB);
    for (index, cx) in [272usize, 334, 397, 459, 522, 585, 647, 710, 772]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered_bold(&(index + 1).to_string(), cx, 582, 20, 0x33363C);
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
    canvas.text_centered_bold(label, cx, cy, 20, ink);
}

fn draw_base(canvas: &mut Canvas) {
    super::barrel(
        canvas,
        Rect::centered(543, 721, 1051, 69),
        6,
        0x08080A,
        0x292929,
    );
    for x in [162, 231, 850, 921] {
        super::barrel(
            canvas,
            Rect::centered(x, 721, 71, 70),
            5,
            0x08080A,
            0x363636,
        );
    }
    // Light deck panel.
    canvas.rounded_rect(
        Rect {
            x: 16,
            y: 762,
            width: 1051,
            height: 640,
        },
        55,
        DECK,
    );

    // Dark latch block at the bottom centre.
    super::barrel(
        canvas,
        Rect::centered(546, 1387, 980, 25),
        12,
        0xA39E99,
        0xE1DAD3,
    );
    canvas.rounded_rect(Rect::centered(545, 1382, 104, 40), 8, 0x222222);

    // Dot-matrix speaker grille in the middle of the deck.
    for row in 0..9usize {
        let n = [9, 10, 9, 10, 9, 10, 9, 8, 5][row];
        for col in 0..n {
            let x = 492 + col * 37 - (n - 1) * 37 / 2;
            let y = 784 + row * 21;
            canvas.circle(x, y - 1, 8, 0xF3EAE0);
            canvas.circle(x, y, 7, 0x17161A);
        }
    }
    canvas.text_centered_bold("插入", 85, 783, 20, CAPTION_INK);
    canvas.text_centered_bold("删除", 167, 783, 20, CAPTION_INK);
    canvas.text_centered_bold("查找", 85, 875, 20, CAPTION_INK);
    canvas.text_centered_bold("修改", 167, 875, 20, CAPTION_INK);

    // F1-F4 green pills.
    for (index, (cx, cy)) in [(85usize, 824usize), (167, 824), (85, 916), (167, 916)]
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
    for (x, top, bottom) in [(256, PILL_TOP, PILL_BOTTOM), (723, GREEN_TOP, GREEN_BOTTOM)] {
        draw_pill(
            canvas,
            x,
            825,
            56,
            56,
            top,
            bottom,
            if x == 723 { "网络" } else { "" },
            KEY_INK,
        );
    }
    canvas.text_centered_bold("ON", 256, 814, 16, KEY_INK);
    canvas.text_centered_bold("OFF", 256, 834, 16, KEY_INK);
    for (cx, label, dy) in [(262, "报时", 10), (716, "发音", -10)] {
        for n in 0..35 {
            let x = cx + n - 17;
            let y = (917 + (n as i32 - 17) * dy / 17) as usize;
            canvas.circle(x, y, 22, KEY_EDGE);
        }
        for n in 0..35 {
            let x = cx + n - 17;
            let y = (917 + (n as i32 - 17) * dy / 17) as usize;
            canvas.circle(x, y, 19, KEY_TOP);
        }
        super::pc110::rotated_text(
            canvas,
            label,
            cx as f32,
            917.,
            20,
            KEY_INK,
            dy as f32 * 0.052,
        );
    }
    for (label, cx) in [("汉英", 824usize), ("学习", 917), ("成语", 1006)] {
        canvas.text_centered_bold(label, cx, 783, 20, CAPTION_INK);
    }
    for (label, cx) in [("记事", 824usize), ("换算", 916), ("其它", 1005)] {
        canvas.text_centered_bold(label, cx, 875, 20, CAPTION_INK);
    }
    for (label, cx, cy) in [
        ("英汉", 824usize, 823usize),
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
            66,
            44,
            PILL_TOP,
            PILL_BOTTOM,
            label,
            0x1D2436,
        );
    }
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    canvas.rounded_rect(region, 29, KEY_EDGE);
    canvas.gradient_rounded_rect(
        inset(region, 3),
        26,
        if (def.drow, def.dcol) == (1, 9) {
            GREEN_TOP
        } else {
            KEY_TOP
        },
        if (def.drow, def.dcol) == (1, 9) {
            GREEN_BOTTOM
        } else {
            KEY_BOTTOM
        },
    );
    super::pc_keypad::draw(
        canvas,
        wqxemu_core::MachineModel::Pc1300,
        region,
        def.drow,
        def.dcol,
    );
}
