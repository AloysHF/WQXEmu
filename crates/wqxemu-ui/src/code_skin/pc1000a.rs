//! PC1000A code-drawn device skin (device-shell preview only).
//!
//! Silver clamshell: a navy top band over the brushed lid, the wide green
//! LCD with its number ruler, the cyan model wordmark, F1-F4 tab buttons
//! beside the screen, a dark hinge band, a dot speaker grille, six teal
//! hotkeys, three pink pills and four round keys over a 10x4 navy keypad.

use wqxemu_core::KeyDef;

use super::{Canvas, Rect};

const INK: u32 = 0x2C2E32;
const NAVY: u32 = 0x2A2B34;
const CYAN: u32 = 0xA4F6E9;
const KEY_EDGE: u32 = 0x0C0C12;
const KEY_TOP: u32 = 0x6A6C79;
const KEY_BOTTOM: u32 = 0x383C4B;
const KEY_INK: u32 = 0xF6F6F6;
const KEY_SUB: u32 = 0x8CEDD8;
const BUBBLE_TOP: u32 = 0x9AEBD9;
const BUBBLE_BOTTOM: u32 = 0x7BD3BE;
const HOT_EDGE: u32 = 0x0E0E13;
const HOT_TOP: u32 = 0x83D4C9;
const HOT_BOTTOM: u32 = 0x459993;
const HOT_INK: u32 = 0xFFFFFF;
const PINK_TOP: u32 = 0xEB9DB5;
const PINK_BOTTOM: u32 = 0xC37A96;
const F_TOP: u32 = 0x5D6070;
const F_BOTTOM: u32 = 0x373C4A;
const YELLOW_TOP: u32 = 0xFCE578;
const YELLOW_BOTTOM: u32 = 0xD8A146;

/// Keypad column and row centres plus the keycap width and row heights.
const COLUMNS: [usize; 10] = [82, 184, 287, 389, 491, 593, 696, 798, 900, 1002];
const ROWS: [usize; 4] = [1069, 1150, 1230, 1311];
const ROW_HEIGHT: usize = 57;
const KEY_WIDTH: usize = 83;

/// Row of teal hotkeys, each with the caption printed above it.
const HOTKEYS: [usize; 6] = [356, 463, 569, 676, 783, 890];
const HOTKEY_Y: usize = 879;
const HOTKEY_WIDTH: usize = 86;
const HOTKEY_HEIGHT: usize = 44;
const HOTKEY_LABELS: [(&str, &str); 6] = [
    ("汉英", "英汉"),
    ("记事", "名片"),
    ("换算", "计算"),
    ("测验", "提醒"),
    ("游戏", "资料"),
    ("其他", "时间"),
];

/// Three pink pills and four dark round function keys.
const PILLS: [usize; 3] = [447, 544, 642];
const PILL_Y: usize = 964;
const PILL_LABELS: [&str; 3] = ["发音", "报时", "网络"];
const FKEYS: [usize; 4] = [758, 844, 930, 1016];
const FKEY_Y: usize = 964;
const FKEY_LABELS: [&str; 4] = ["插入", "删除", "查找", "修改"];
const POWER: (usize, usize) = (345, 963);

/// Speaker grille: eleven columns and nine rows of round dots.
const GRILLE_ORIGIN: (usize, usize) = (72, 837);
const GRILLE_COLS: usize = 11;
const GRILLE_ROWS: usize = 9;
const GRILLE_DX: usize = 19;
const GRILLE_DY: usize = 18;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match def.drow {
        0..=3 => {
            let column = *COLUMNS.get(def.dcol as usize)?;
            Some(Rect::centered(
                column,
                ROWS[def.drow as usize],
                KEY_WIDTH,
                ROW_HEIGHT,
            ))
        }
        4 => {
            let column = *HOTKEYS.get(def.dcol as usize)?;
            Some(Rect::centered(
                column,
                HOTKEY_Y,
                HOTKEY_WIDTH,
                HOTKEY_HEIGHT,
            ))
        }
        5 => match def.dcol {
            0..=2 => Some(Rect::centered(PILLS[def.dcol as usize], PILL_Y, 72, 34)),
            3..=6 => Some(Rect::centered(
                FKEYS[(def.dcol - 3) as usize],
                FKEY_Y,
                56,
                56,
            )),
            _ => None,
        },
        6 => match def.dcol {
            0 => Some(Rect::centered(POWER.0, POWER.1, 34, 34)),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_top_band(canvas);
    draw_rims(canvas);
    draw_lid(canvas, screen);
    draw_hinge(canvas);
    draw_deck(canvas);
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

fn grey(level: u32) -> u32 {
    (level.min(255) << 16) | (level.min(255) << 8) | (level + 3).min(255)
}

/// Silhouette half-arc of the rounded top edge: row -> half width.
const TOP_ARC: &[(usize, usize)] = &[
    (26, 0),
    (28, 112),
    (32, 224),
    (36, 291),
    (40, 345),
    (44, 391),
    (48, 426),
    (52, 464),
    (56, 501),
    (60, 516),
    (64, 522),
    (68, 526),
    (72, 529),
    (76, 531),
    (80, 533),
    (84, 534),
    (88, 535),
    (92, 536),
    (96, 537),
];

/// Bottom edge sweep: row -> (left, right).
const BOTTOM_ARC: &[(usize, (usize, usize)); 12] = &[
    (1355, (15, 1069)),
    (1360, (18, 1067)),
    (1372, (22, 1062)),
    (1381, (28, 1057)),
    (1387, (34, 1050)),
    (1390, (39, 1045)),
    (1393, (47, 1037)),
    (1396, (83, 997)),
    (1399, (149, 922)),
    (1402, (254, 811)),
    (1404, (491, 582)),
    (1415, (499, 576)),
];

/// Horizontal extent of the body at row `y`.
fn span(y: usize) -> Option<(usize, usize)> {
    if !(26..=1415).contains(&y) {
        return None;
    }
    if y < 96 {
        let mut half = 0usize;
        for pair in TOP_ARC.windows(2) {
            let (y0, h0) = pair[0];
            let (y1, h1) = pair[1];
            if y >= y0 && y <= y1 {
                half = h0 + (h1.saturating_sub(h0)) * (y - y0) / (y1 - y0).max(1);
                break;
            }
        }
        return Some((541usize.saturating_sub(half), 541 + half));
    }
    if y <= 700 {
        let half = 537 - 7 * (y - 96) / 604;
        return Some((541 - half, 541 + half));
    }
    if y < 760 {
        let t = y - 700;
        return Some((11 + 4 * t / 60, 1071 - 2 * t / 60));
    }
    if y <= 1355 {
        return Some((15, 1069));
    }
    for pair in BOTTOM_ARC.windows(2) {
        let (y0, (l0, r0)) = pair[0];
        let (y1, (l1, r1)) = pair[1];
        if y >= y0 && y <= y1 {
            let t = y - y0;
            let d = (y1 - y0).max(1);
            return Some((l0 + (l1 - l0) * t / d, r0 - (r0 - r1) * t / d));
        }
    }
    None
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 26..=1415 {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let level = if y < 100 {
            197
        } else if y < 140 {
            197 - (y - 100) as u32 * 14 / 40
        } else {
            184
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: right - left + 1,
                height: 1,
            },
            0,
            grey(level),
        );
    }
}

/// Row -> colour of the glossy navy band capping the lid.
const TOP_BAND: &[(usize, u32)] = &[
    (26, 0x4E5B72),
    (30, 0x5D6A82),
    (36, 0x44536A),
    (44, 0x515F76),
    (52, 0x788295),
    (60, 0x394B63),
    (68, 0x222B38),
    (76, 0x3D3D3C),
    (79, 0x6A6A6C),
];

fn draw_top_band(canvas: &mut Canvas) {
    // Screen edge of the navy band sags towards the corners.
    let bottom = |x: usize| -> usize {
        let dx = (x as isize - 541).unsigned_abs();
        76 + 20 * dx * dx / (541 * 541)
    };
    for y in 26..=110usize {
        let mut color = TOP_BAND[0].1;
        for (row, value) in TOP_BAND {
            if y >= *row {
                color = *value;
            }
        }
        let Some((left, right)) = span(y) else {
            continue;
        };
        for x in left..=right {
            if y <= bottom(x) {
                canvas.rounded_rect(
                    Rect {
                        x,
                        y,
                        width: 1,
                        height: 1,
                    },
                    0,
                    color,
                );
            }
        }
    }
}

fn draw_rims(canvas: &mut Canvas) {
    // Navy side rims run down both edges of the silver lid.
    for y in 97..=700usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        if left < 33 {
            canvas.rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: 33 - left,
                    height: 1,
                },
                0,
                0x4E5C72,
            );
        }
        if right + 1 > 1048 {
            canvas.rounded_rect(
                Rect {
                    x: 1048,
                    y,
                    width: right + 1 - 1048,
                    height: 1,
                },
                0,
                0x4E5C72,
            );
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // Brand wordmark with the cyan model name beside it.
    for dx in [-1isize, 0, 1] {
        canvas.text_centered("文曲星", (157 + dx) as usize, 140, 52, NAVY);
    }
    canvas.text_centered("PC1000a", 385, 139, 36, CYAN);

    // LCD: dark bezel, then the green glass.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 6,
            y: screen.y - 7,
            width: screen.width + 12,
            height: screen.height + 14,
        },
        6,
        0x363C3B,
    );
    canvas.gradient_rounded_rect(screen, 3, 0xA4B69B, 0xA0B199);

    // Number ruler under the screen.
    for (index, x) in [306, 364, 422, 481, 540, 599, 658, 717, 776]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 587, 24, 0x2A2C2A);
    }

    // Cyan "spoken pronunciation" caption at the lower right of the lid.
    canvas.text_centered("真人发音", 912, 618, 28, CYAN);

    // Navy web address at the lower left of the lid.
    canvas.text_centered("www.ggv.com.cn", 191, 653, 28, NAVY);

    // White F-key tabs beside the screen.
    for (index, y) in [221usize, 290, 359, 428].into_iter().enumerate() {
        canvas.rounded_rect(Rect::centered(987, y, 54, 27), 12, 0xECEDEE);
        canvas.text_centered(&format!("F{}", index + 1), 987, y, 20, 0x24262A);
    }
}

/// Brightness of the silver bay beside the hinge (outer columns) and of
/// the blue barrel across it, one entry per row starting at HINGE_TOP.
const HINGE_TOP: usize = 698;
const HINGE_OUTER: [u32; 114] = [
    225, 228, 231, 236, 220, 182, 135, 73, 63, 106, 125, 128, 120, 100, 91, 94, 94, 91, 89, 86, 83,
    82, 77, 69, 59, 45, 35, 28, 27, 33, 40, 52, 63, 74, 86, 100, 113, 123, 133, 143, 152, 159, 167,
    175, 182, 187, 193, 200, 206, 210, 214, 218, 221, 222, 223, 223, 221, 217, 214, 210, 207, 204,
    201, 200, 196, 192, 186, 180, 174, 166, 159, 153, 147, 142, 138, 135, 133, 131, 129, 129, 128,
    127, 127, 128, 128, 128, 128, 130, 131, 130, 131, 132, 133, 133, 134, 135, 136, 137, 138, 140,
    141, 143, 145, 149, 152, 154, 159, 167, 178, 198, 209, 209, 204, 192,
];
const HINGE_BAR: [u32; 114] = [
    233, 238, 231, 217, 167, 74, 49, 84, 109, 134, 134, 110, 99, 99, 96, 91, 86, 82, 74, 63, 50,
    35, 32, 43, 55, 70, 78, 78, 87, 103, 110, 108, 104, 97, 95, 100, 104, 107, 110, 112, 115, 118,
    123, 131, 141, 154, 162, 167, 165, 157, 148, 139, 129, 120, 113, 108, 103, 98, 94, 91, 88, 86,
    83, 80, 80, 82, 83, 83, 82, 79, 76, 75, 72, 69, 66, 62, 59, 56, 54, 55, 57, 62, 62, 55, 44, 26,
    15, 13, 11, 6, 24, 72, 119, 174, 196, 172, 156, 141, 134, 136, 138, 139, 141, 145, 151, 157,
    167, 182, 198, 214, 218, 204, 192, 184,
];
const HINGE_BAR_LEFT: usize = 182;
const HINGE_BAR_RIGHT: usize = 899;

/// Vertical seams of the barrel: (centre, half width, level).
const HINGE_SEAMS: [(usize, usize, u32); 4] =
    [(178, 3, 40), (285, 2, 35), (795, 2, 41), (901, 3, 24)];

fn draw_hinge(canvas: &mut Canvas) {
    for (index, _) in HINGE_OUTER.iter().enumerate() {
        let y = HINGE_TOP + index;
        let Some((left, right)) = span(y) else {
            continue;
        };
        let outer = HINGE_OUTER[index];
        let inner = HINGE_BAR[index];
        let bar_left = HINGE_BAR_LEFT.clamp(left, right + 1);
        let bar_right = HINGE_BAR_RIGHT.clamp(left, right + 1);
        if bar_left > left {
            canvas.rounded_rect(
                Rect {
                    x: left,
                    y,
                    width: bar_left - left,
                    height: 1,
                },
                0,
                grey(outer),
            );
        }
        if bar_right > bar_left {
            canvas.rounded_rect(
                Rect {
                    x: bar_left,
                    y,
                    width: bar_right - bar_left,
                    height: 1,
                },
                0,
                grey(inner),
            );
        }
        if right + 1 > bar_right {
            canvas.rounded_rect(
                Rect {
                    x: bar_right,
                    y,
                    width: right + 1 - bar_right,
                    height: 1,
                },
                0,
                grey(outer),
            );
        }
        if (704..=790).contains(&y) {
            for (centre, half, level) in HINGE_SEAMS {
                canvas.rounded_rect(
                    Rect {
                        x: centre.saturating_sub(half),
                        y,
                        width: half * 2 + 1,
                        height: 1,
                    },
                    0,
                    grey(level),
                );
            }
        }
    }
}

fn draw_deck(canvas: &mut Canvas) {
    // Speaker grille dots.
    for column in 0..GRILLE_COLS {
        for row in 0..GRILLE_ROWS {
            canvas.circle(
                GRILLE_ORIGIN.0 + column * GRILLE_DX,
                GRILLE_ORIGIN.1 + row * GRILLE_DY,
                6,
                0x3C3C3E,
            );
        }
    }

    // Captions above the teal hotkey row.
    for (index, (caption, _)) in HOTKEY_LABELS.iter().enumerate() {
        canvas.text_centered(caption, HOTKEYS[index], 834, 22, INK);
    }

    // Captions above the round function keys.
    for (index, caption) in FKEY_LABELS.iter().enumerate() {
        canvas.text_centered(caption, FKEYS[index], 931, 22, INK);
    }

    // ON/OFF caption above the yellow power key.
    canvas.text_centered("ON/OFF", POWER.0, 931, 16, 0x8A3A34);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match def.drow {
        6 => draw_power(canvas, region),
        5 => {
            if def.dcol < 3 {
                draw_pill(canvas, def.dcol, region);
            } else {
                draw_fkey(canvas, def.dcol - 3, region);
            }
        }
        4 => draw_hotkey(canvas, def.dcol, region),
        _ => draw_keypad(canvas, def, region),
    }
}

fn draw_power(canvas: &mut Canvas, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 18, 0x1A1A14);
    canvas.gradient_rounded_rect(inset(region, 2), 15, YELLOW_TOP, YELLOW_BOTTOM);
}

fn draw_pill(canvas: &mut Canvas, index: u8, region: Rect) {
    canvas.rounded_rect(region, 16, HOT_EDGE);
    canvas.gradient_rounded_rect(inset(region, 2), 14, PINK_TOP, PINK_BOTTOM);
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(PILL_LABELS[index as usize], cx, cy, 22, 0xFDF3F6);
}

fn draw_fkey(canvas: &mut Canvas, index: u8, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.circle(cx, cy, 27, 0x181A20);
    canvas.circle(cx, cy, 25, F_BOTTOM);
    canvas.circle(cx, cy - 4, 21, F_TOP);
    canvas.text_centered(&format!("F{}", index + 1), cx, cy, 20, KEY_INK);
}

fn draw_hotkey(canvas: &mut Canvas, col: u8, region: Rect) {
    canvas.rounded_rect(region, 16, HOT_EDGE);
    canvas.gradient_rounded_rect(inset(region, 3), 13, HOT_TOP, HOT_BOTTOM);
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(HOTKEY_LABELS[col as usize].1, cx, cy, 24, HOT_INK);
}

fn draw_keypad(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    if def.drow == 1 && def.dcol == 9 {
        // The MR key on the right edge is pink.
        canvas.rounded_rect(region, 15, HOT_EDGE);
        canvas.gradient_rounded_rect(inset(region, 3), 12, PINK_TOP, PINK_BOTTOM);
        canvas.text_centered("MR", cx, cy, 22, 0xFDF3F6);
        return;
    }
    canvas.rounded_rect(region, 15, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 4), 12, KEY_TOP, KEY_BOTTOM);
    draw_legend(canvas, def, region, cx, cy);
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
        (1, 2) => sub_legend(canvas, cx, cy, "D", "x²"),
        (1, 3) => sub_legend(canvas, cx, cy, "F", "√"),
        (1, 4) => bubble(canvas, region, "G", "4"),
        (1, 5) => bubble(canvas, region, "H", "5"),
        (1, 6) => bubble(canvas, region, "J", "6"),
        (1, 7) => sub_legend(canvas, cx, cy, "K", "±"),
        (1, 8) => sub_legend(canvas, cx, cy, "L", "×"),
        (2, 0) => sub_legend(canvas, cx, cy, "Z", "("),
        (2, 1) => sub_legend(canvas, cx, cy, "X", "π"),
        (2, 2) => sub_legend(canvas, cx, cy, "C", "EXP"),
        (2, 3) => sub_legend(canvas, cx, cy, "V", "C"),
        (2, 4) => bubble(canvas, region, "B", "1"),
        (2, 5) => bubble(canvas, region, "N", "2"),
        (2, 6) => bubble(canvas, region, "M", "3"),
        (2, 7) => {
            canvas.triangle(cx, cy - 14, 11, (0, -1), 0xB8C4C0);
            canvas.text_centered("税", cx, cy + 10, 22, KEY_INK);
        }
        (2, 8) => {
            canvas.triangle(cx, cy - 14, 11, (0, -1), 0xB8C4C0);
            canvas.text_centered("−", cx, cy + 12, 22, KEY_INK);
        }
        (2, 9) => {
            canvas.triangle(cx, cy - 14, 11, (0, 1), 0xB8C4C0);
            canvas.text_centered("M-", cx, cy + 14, 20, KEY_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 22, KEY_INK),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 20, KEY_INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 20, KEY_INK),
        (3, 3) => canvas.text_centered("跳出", cx, cy, 22, KEY_INK),
        (3, 4) => canvas.text_centered("符号", cx, cy, 20, KEY_INK),
        (3, 5) => canvas.text_centered("·", cx, cy, 28, KEY_INK),
        (3, 6) => canvas.text_centered("空格", cx, cy, 22, KEY_INK),
        (3, 7) => {
            canvas.triangle(cx, cy, 12, (-1, 0), 0xB8C4C0);
        }
        (3, 8) => {
            canvas.triangle(cx, cy, 12, (0, 1), 0xB8C4C0);
        }
        (3, 9) => {
            canvas.triangle(cx, cy, 12, (1, 0), 0xB8C4C0);
            canvas.text_centered("M+", cx, cy + 18, 18, KEY_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, KEY_INK),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    canvas.text_centered(sub, cx + 15, cy + 8, 16, KEY_SUB);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 17, cy, 32, KEY_INK);
    let bx = cx + 18;
    canvas.gradient_rounded_rect(
        Rect::centered(bx, cy + 1, 27, 42),
        8,
        BUBBLE_TOP,
        BUBBLE_BOTTOM,
    );
    canvas.text_centered(digit, bx, cy + 1, 24, 0x1E3B36);
}
