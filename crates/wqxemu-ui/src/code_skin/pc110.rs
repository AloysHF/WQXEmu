//! PC110 code-drawn device skin (device-shell preview only).
//!
//! Landscape clamshell-free body: a black panel with the brand title, the
//! weekday strip and the green LCD, four diagonal capsule keys beside the
//! screen, the GLOBAL VIEW wordmark, and a 9x4 navy keypad with teal
//! numeric bubbles, a pink power key and pink arrow triangles.

use wqxemu_core::KeyDef;

use super::{Canvas, Rect};

const INK_WHITE: u32 = 0xF0F3F0;
const INK_CYAN: u32 = 0x54D7CA;
const INK_PINK: u32 = 0xC25A76;
const CAPTION: u32 = 0x9BC8DC;
const BUBBLE_TOP: u32 = 0x56DED2;
const BUBBLE_BOTTOM: u32 = 0x2CA9A2;
const BUBBLE_INK: u32 = 0x0E3532;
const KEY_EDGE: u32 = 0x0A0A0E;
const KEY_TOP: u32 = 0x545460;
const KEY_BOTTOM: u32 = 0x18181C;
const PINK_TOP: u32 = 0xC8688A;
const PINK_BOTTOM: u32 = 0x963954;
const PANEL_TOP: u32 = 0x131419;
const PANEL_BOTTOM: u32 = 0x22252B;
const FRAME_CYAN: u32 = 0x58C0CB;
const CAPSULE: u32 = 0xE9EEDF;
const CAPSULE_INK: u32 = 0x2B3F2E;

/// Keypad grid: nine columns and four rows.
const COLUMNS: [usize; 9] = [97, 209, 320, 431, 543, 655, 766, 877, 989];
const ROWS: [usize; 4] = [737, 822, 907, 992];
const KEY_WIDTH: usize = 87;
const KEY_HEIGHT: usize = 63;

/// Four diagonal capsule keys beside the LCD: centres and captions.
const DIAMONDS: [(usize, usize); 4] = [(824, 477), (950, 477), (824, 566), (950, 566)];
const DIAMOND_LABELS: [(&str, &str); 4] = [
    ("換算", "計算"),
    ("漢英", "英漢"),
    ("其他", "時間"),
    ("遊戲", "電話"),
];
/// Capsule angle in degrees, rising to the right.
const DIAMOND_ANGLE: f32 = -31.0;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_panel(canvas, screen);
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

/// Silhouette arcs of the rounded body: row -> (left, right).
const TOP_ARC: &[(usize, usize, usize)] = &[
    (378, 155, 970),
    (382, 66, 1022),
    (386, 53, 1034),
    (390, 45, 1042),
    (394, 39, 1048),
    (398, 34, 1053),
    (402, 30, 1057),
    (406, 27, 1061),
    (410, 24, 1063),
    (414, 21, 1066),
    (418, 19, 1068),
    (422, 16, 1070),
    (426, 14, 1072),
    (430, 13, 1073),
    (434, 11, 1074),
    (438, 10, 1076),
    (442, 9, 1077),
    (446, 8, 1077),
    (450, 7, 1078),
    (454, 7, 1079),
    (458, 6, 1079),
    (462, 6, 1079),
    (466, 5, 1080),
];
const BOTTOM_ARC: &[(usize, usize, usize)] = &[
    (998, 7, 1079),
    (1002, 7, 1079),
    (1006, 8, 1077),
    (1010, 9, 1077),
    (1014, 11, 1076),
    (1018, 12, 1075),
    (1022, 13, 1073),
    (1026, 15, 1073),
    (1030, 17, 1070),
    (1034, 19, 1068),
    (1038, 22, 1066),
    (1042, 23, 1064),
    (1046, 28, 1061),
    (1050, 31, 1057),
    (1054, 34, 1053),
    (1058, 39, 1050),
    (1062, 44, 1044),
    (1066, 52, 1036),
    (1070, 61, 1025),
    (1073, 71, 1014),
];

fn interpolate(table: &[(usize, usize, usize)], y: usize) -> Option<(usize, usize)> {
    for pair in table.windows(2) {
        let (y0, l0, r0) = pair[0];
        let (y1, l1, r1) = pair[1];
        if y >= y0 && y <= y1 {
            let d = (y1 - y0).max(1) as i64;
            let t = (y - y0) as i64;
            let left = l0 as i64 + (l1 as i64 - l0 as i64) * t / d;
            let right = r0 as i64 + (r1 as i64 - r0 as i64) * t / d;
            return Some((left.max(0) as usize, right.max(0) as usize));
        }
    }
    None
}

fn span(y: usize) -> Option<(usize, usize)> {
    if !(378..=1073).contains(&y) {
        return None;
    }
    if y <= 466 {
        return interpolate(TOP_ARC, y);
    }
    if y < 998 {
        return Some((5, 1080));
    }
    interpolate(BOTTOM_ARC, y)
}

/// Body colour by row: a soft top highlight fading into dark slate.
fn body_color(y: usize) -> u32 {
    let stops: [(usize, (u32, u32, u32)); 9] = [
        (375, (112, 134, 159)),
        (392, (104, 126, 150)),
        (420, (88, 109, 133)),
        (460, (69, 90, 111)),
        (600, (70, 91, 113)),
        (800, (64, 85, 107)),
        (960, (64, 85, 106)),
        (1020, (56, 75, 98)),
        (1073, (50, 68, 86)),
    ];
    let mut current = stops[0].1;
    let mut next = stops[0].1;
    let mut start = stops[0].0;
    let mut end = stops[0].0;
    for pair in stops.windows(2) {
        if y >= pair[0].0 && y <= pair[1].0 {
            current = pair[0].1;
            next = pair[1].1;
            start = pair[0].0;
            end = pair[1].0;
            break;
        }
    }
    let d = (end - start).max(1) as u32;
    let t = y.saturating_sub(start).min(end - start) as u32;
    let weight = t * 100 / d;
    let blend = |a: u32, b: u32| (a * (100 - weight) + b * weight) / 100;
    (blend(current.0, next.0) << 16) | (blend(current.1, next.1) << 8) | blend(current.2, next.2)
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 378..=1073usize {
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
}

fn draw_panel(canvas: &mut Canvas, screen: Rect) {
    // Black control panel.
    canvas.gradient_rounded_rect(
        Rect {
            x: 52,
            y: 404,
            width: 982,
            height: 259,
        },
        20,
        PANEL_TOP,
        PANEL_BOTTOM,
    );

    // Brand title and the weekday strip.
    canvas.text_centered("文曲星", 166, 431, 34, 0xE1E1DD);
    canvas.text_centered("電子字典", 293, 432, 28, 0x56E2D3);
    for (index, text) in ["日", "一", "二", "三", "四", "五", "六"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(
            text,
            [410, 455, 500, 545, 591, 636, 681][index],
            435,
            20,
            0xD5D7D8,
        );
    }

    // Cyan LCD frame, the dark recess and the green glass.
    canvas.rounded_rect(
        Rect {
            x: 69,
            y: 448,
            width: 679,
            height: 190,
        },
        16,
        FRAME_CYAN,
    );
    canvas.rounded_rect(
        Rect {
            x: 73,
            y: 452,
            width: 671,
            height: 182,
        },
        13,
        0x0E1013,
    );
    canvas.gradient_rounded_rect(screen, 4, 0xA4B69B, 0xA0B199);

    // Four diagonal capsule keys with their captions.
    for (index, (cx, cy)) in DIAMONDS.into_iter().enumerate() {
        let (caption, label) = DIAMOND_LABELS[index];
        let theta = DIAMOND_ANGLE.to_radians();
        let (sin, cos) = (theta.sin(), theta.cos());
        let half = 38.0f32;
        let (x0, y0) = (
            (cx as f32 - cos * half) as usize,
            (cy as f32 - sin * half) as usize,
        );
        let (x1, y1) = (
            (cx as f32 + cos * half) as usize,
            (cy as f32 + sin * half) as usize,
        );
        canvas.line(x0, y0, x1, y1, 40, 0x131519);
        canvas.line(x0, y0, x1, y1, 34, CAPSULE);
        rotated_text(canvas, label, cx as f32, cy as f32, 22, CAPSULE_INK, theta);
        rotated_text(
            canvas,
            caption,
            cx as f32 - 20.0,
            cy as f32 - 31.0,
            20,
            0xE4E8E6,
            theta,
        );
    }

    // Number ruler under the screen bezel.
    for (index, x) in [150usize, 224, 298, 372, 446, 521, 595]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), x, 643, 16, 0xC6CACB);
    }

    // GLOBAL VIEW and the model plate.
    canvas.text_centered("GLOBAL VIEW", 850, 639, 20, 0xDCE0E2);
    canvas.text_centered("PC-110", 970, 639, 20, 0x58D8D0);
}

/// Draw `text` rotated by `angle` radians around (cx, cy).
pub(super) fn rotated_text(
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
    // Shift captions printed in the gaps above each key row.
    let row_one: [(&str, usize); 5] = [
        ("sin⁻¹", 0),
        ("cos⁻¹", 1),
        ("tan⁻¹", 2),
        ("hyp", 3),
        ("#", 7),
    ];
    for (text, column) in row_one {
        canvas.text_centered(text, COLUMNS[column] + 14, 690, 20, CAPTION);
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
        canvas.text_centered(text, COLUMNS[column] + 14, 779, 20, CAPTION);
    }
    let row_three: [(&str, usize); 3] = [("ʸ√x", 0), ("X!", 1), ("°'''", 2)];
    for (text, column) in row_three {
        canvas.text_centered(text, COLUMNS[column] + 14, 864, 20, CAPTION);
    }
    canvas.text_centered("SHIFT", COLUMNS[2], 948, 16, CAPTION);
    canvas.text_centered("-", COLUMNS[5], 948, 20, CAPTION);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match (def.drow, def.dcol) {
        (3, 0) => {
            canvas.rounded_rect(region, 16, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 4), 13, PINK_TOP, PINK_BOTTOM);
            canvas.text_centered("ON/OFF", cx, cy, 20, 0xFFF3F5);
        }
        _ => {
            canvas.rounded_rect(region, 16, KEY_EDGE);
            canvas.gradient_rounded_rect(inset(region, 4), 13, KEY_TOP, KEY_BOTTOM);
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
            canvas.text_centered("V", cx - 17, cy, 32, INK_WHITE);
            canvas.text_centered("C", cx + 15, cy + 8, 20, INK_PINK);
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
        (3, 1) => canvas.text_centered("求助", cx, cy, 22, INK_WHITE),
        (3, 2) => {
            canvas.text_centered("中英", cx - 14, cy, 22, INK_WHITE);
            canvas.text_centered("數", cx + 22, cy, 20, INK_CYAN);
        }
        (3, 3) => {
            canvas.text_centered("AC", cx, cy - 9, 20, INK_PINK);
            canvas.text_centered("跳出", cx, cy + 10, 16, INK_WHITE);
        }
        (3, 4) => bubble(canvas, region, "P", "0"),
        (3, 5) => canvas.circle(cx + 17, cy, 3, INK_CYAN),
        (3, 6) => {
            canvas.triangle(cx - 20, cy, 12, (-1, 0), INK_PINK);
            canvas.text_centered("=", cx + 16, cy, 24, INK_CYAN);
        }
        (3, 7) => {
            canvas.triangle(cx - 16, cy, 12, (0, 1), INK_PINK);
            canvas.text_centered("+", cx + 16, cy, 24, INK_CYAN);
        }
        (3, 8) => {
            canvas.triangle(cx - 24, cy, 12, (1, 0), INK_PINK);
            canvas.text_centered("M+", cx + 12, cy + 2, 20, INK_CYAN);
        }
        _ => canvas.text_centered(def.label, cx, cy, 22, INK_WHITE),
    }
}

fn sub_legend(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str, color: u32) {
    canvas.text_centered(letter, cx - 17, cy, 32, INK_WHITE);
    canvas.text_centered(sub, cx + 15, cy + 8, 16, color);
}

fn bubble(canvas: &mut Canvas, region: Rect, letter: &str, digit: &str) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.text_centered(letter, cx - 17, cy, 32, INK_WHITE);
    let bx = cx + 18;
    canvas.gradient_rounded_rect(
        Rect::centered(bx, cy + 1, 27, 42),
        8,
        BUBBLE_TOP,
        BUBBLE_BOTTOM,
    );
    canvas.text_centered(digit, bx, cy + 1, 24, BUBBLE_INK);
}
