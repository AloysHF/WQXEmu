//! PC2300 code-drawn device skin (device-shell preview only).
//!
//! A cream clamshell: a grey-blue lid panel carries the brand line, the green
//! LCD with the four F labels and circular F keys, and the 1-9 ruler. The
//! hinge has two metal barrels. The cream deck holds the F1-F4 and ON/OFF
//! circles, the angled grey 复读/发音 pills, the centre speaker grille, the
//! network circle and six green navigation pills, then a 10x4 lavender-grey
//! keypad with blue number bubbles and four orange keys.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const PANEL: u32 = 0xC1C1C9;
const BRAND: u32 = 0x005068;
const NAVY: u32 = 0x151F66;
const CAPTION: u32 = 0x1F336E;
const SUP: u32 = 0x601B34;
const KEY_EDGE: u32 = 0x1B1A23;
const KEY_TOP: u32 = 0x777D85;
const KEY_BOTTOM: u32 = 0xC7C9C7;
const KEY_INK: u32 = 0xFFFFFF;
const SUB_INK: u32 = 0x13357F;
const BUBBLE: u32 = 0x3753A0;
const BUBBLE_INK: u32 = 0xF8FAFF;
const ORANGE_TOP: u32 = 0xEAA955;
const ORANGE_BOTTOM: u32 = 0xC37722;
const PINK_TOP: u32 = 0xEDA2C0;
const PINK_BOTTOM: u32 = 0xC67C97;
const GREEN_TOP: u32 = 0x8BA763;
const GREEN_BOTTOM: u32 = 0x4B6536;
const MAROON: u32 = 0x902548;
const RED_TEXT: u32 = 0x922347;
const DARK_EDGE: u32 = 0x1D1B26;

const COLUMNS: [usize; 10] = [86, 188, 289, 390, 492, 593, 695, 796, 897, 999];
const ROWS: [usize; 4] = [1014, 1106, 1197, 1288];
const KEY_WIDTH: usize = 81;
const KEY_HEIGHT: usize = 58;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        let (x, y) = [
            (85, 837),
            (167, 837),
            (85, 922),
            (167, 922),
            (256, 836),
            (723, 838),
            (262, 918),
            (717, 918),
            (828, 836),
            (917, 836),
            (1006, 836),
            (828, 921),
            (917, 921),
            (1006, 921),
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
    draw_deck(canvas);
    draw_superscripts(canvas);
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

/// Silhouette rows: (y, left, right).
const SPAN: &[(u16, u16, u16)] = &[
    (22, 528, 529),
    (28, 50, 1033),
    (34, 39, 1045),
    (40, 30, 1053),
    (52, 19, 1064),
    (64, 13, 1071),
    (76, 8, 1076),
    (88, 5, 1079),
    (100, 4, 1081),
    (110, 3, 1081),
    (680, 3, 1081),
    (690, 6, 1079),
    (698, 14, 1071),
    (706, 33, 1052),
    (710, 55, 1031),
    (714, 55, 1028),
    (722, 42, 1043),
    (734, 30, 1055),
    (750, 22, 1063),
    (770, 16, 1069),
    (790, 15, 1071),
    (1355, 15, 1071),
    (1370, 19, 1066),
    (1385, 25, 1060),
    (1400, 35, 1050),
    (1415, 53, 1032),
    (1425, 90, 994),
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

const BODY_STOPS: &[(u16, u32)] = &[
    (24, 0xE8DED2),
    (27, 0xF9F4EF),
    (30, 0xE0D5C8),
    (57, 0xE8DED6),
    (684, 0xD3D2D7),
    (687, 0xE0DAD2),
    (691, 0xFAF7F4),
    (694, 0xE9E0D5),
    (716, 0xE7DED4),
    (724, 0xC5BBAC),
    (740, 0x998C74),
    (752, 0xCFC6B9),
    (762, 0xB0A696),
    (778, 0xB0A696),
    (782, 0xD2C9BC),
    (792, 0xDCD2C5),
    (806, 0xE0D7CC),
    (900, 0xE2DAD0),
    (1300, 0xE5DDD3),
    (1395, 0xE9E1D6),
    (1400, 0xEAE0D4),
    (1405, 0xFAF4EE),
    (1412, 0xEFE7DD),
    (1418, 0xB9A78D),
    (1422, 0xA89984),
    (1425, 0xC0BCB5),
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

/// Top shadow bevel under the upper rim, rows 31..=56.
fn bevel_color(y: usize) -> u32 {
    let t = (y - 31) as u32;
    if t < 9 {
        mix(0xB4A692, 0x7C766F, 9 - t, t)
    } else {
        mix(0x7C766F, 0x707070, 26 - t.min(26), (t - 9).min(17))
    }
}

fn draw_shell(canvas: &mut Canvas) {
    for y in 22..=1425usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let color = if (31..=56).contains(&y) {
            bevel_color(y)
        } else {
            body_color(y)
        };
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: right - left + 1,
                height: 1,
            },
            0,
            color,
        );
    }
}

fn draw_lid(canvas: &mut Canvas, _screen: Rect) {
    // Recessed edge shadow and the grey-blue lid panel.
    canvas.rounded_rect(
        Rect {
            x: 20,
            y: 55,
            width: 1042,
            height: 631,
        },
        46,
        0x8F8E93,
    );
    canvas.rounded_rect(
        Rect {
            x: 26,
            y: 59,
            width: 1030,
            height: 625,
        },
        42,
        PANEL,
    );
    canvas.rounded_rect(
        Rect {
            x: 54,
            y: 62,
            width: 972,
            height: 3,
        },
        1,
        0xDCDAE0,
    );

    // Top latch tab.
    canvas.rounded_rect(Rect::centered(540, 62, 92, 76), 16, 0x7C6E58);
    canvas.gradient_rounded_rect(Rect::centered(540, 56, 82, 62), 14, 0xFAF5EE, 0xD9CEBC);
    canvas.rounded_rect(Rect::centered(540, 29, 58, 5), 2, 0xFDFBF7);
    canvas.rounded_rect(Rect::centered(540, 84, 72, 10), 4, 0xB6A78C);

    // Brand line.
    canvas.text_centered("文曲星", 193, 110, 48, BRAND);
    canvas.text_centered("PC2300", 377, 110, 50, NAVY);
    canvas.text_centered("www.ggv.com.cn", 877, 115, 24, 0x152268);

    // Screen bezel and glass with a top shadow gradient.
    canvas.rounded_rect(
        Rect {
            x: 81,
            y: 143,
            width: 920,
            height: 439,
        },
        8,
        0x000000,
    );
    let glass = Rect {
        x: 84,
        y: 146,
        width: 914,
        height: 433,
    };
    canvas.rounded_rect(glass, 4, 0xA3B49A);
    for y in 147..=190usize {
        let t = (y - 147) as u32;
        let color = mix(0x5E6E61, 0xA2B399, 44 - t, t);
        canvas.rounded_rect(
            Rect {
                x: 86,
                y,
                width: 910,
                height: 1,
            },
            0,
            color,
        );
    }

    // F labels inside the glass, then the circular F keys on the right edge.
    for (label, cy) in [
        ("同反义", 175usize),
        ("相关字", 250),
        ("辨析", 325),
        ("例句", 400),
    ] {
        canvas.text_centered(label, 918, cy, 20, 0x141428);
    }
    for (index, cy) in [175usize, 250, 325, 400].into_iter().enumerate() {
        canvas.circle(1010, cy, 22, 0x9A9A9D);
        canvas.circle(1010, cy, 20, 0xB4B4B6);
        canvas.text_centered(&format!("F{}", index + 1), 1010, cy, 16, 0x3A3A48);
    }

    // 1-9 ruler band.
    canvas.rounded_rect(
        Rect {
            x: 66,
            y: 597,
            width: 960,
            height: 22,
        },
        11,
        0xA0A1A4,
    );
    for (index, cx) in [271usize, 333, 396, 458, 520, 583, 646, 708, 770]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 608, 20, 0x1C1C30);
    }
}

fn draw_barrel(canvas: &mut Canvas, x: usize) {
    canvas.rounded_rect(
        Rect {
            x,
            y: 695,
            width: 88,
            height: 58,
        },
        10,
        0x5E574E,
    );
    // Bright top highlight fading into the dark middle groove.
    canvas.gradient_rounded_rect(
        Rect {
            x: x + 2,
            y: 697,
            width: 84,
            height: 20,
        },
        8,
        0xF6F5F6,
        0x9E9D9C,
    );
    canvas.rounded_rect(
        Rect {
            x: x + 12,
            y: 700,
            width: 64,
            height: 8,
        },
        4,
        0xFBFAFB,
    );
    canvas.rounded_rect(
        Rect {
            x: x + 3,
            y: 717,
            width: 82,
            height: 6,
        },
        3,
        0x8E8D8B,
    );
    canvas.rounded_rect(
        Rect {
            x: x + 3,
            y: 723,
            width: 82,
            height: 6,
        },
        3,
        0x646361,
    );
    // Warm mid band, then the dark lower seam.
    canvas.gradient_rounded_rect(
        Rect {
            x: x + 3,
            y: 729,
            width: 82,
            height: 16,
        },
        3,
        0x83827F,
        0xA49A8C,
    );
    canvas.rounded_rect(
        Rect {
            x: x + 3,
            y: 745,
            width: 82,
            height: 4,
        },
        2,
        0x8F8577,
    );
    canvas.rounded_rect(
        Rect {
            x: x + 4,
            y: 748,
            width: 80,
            height: 5,
        },
        2,
        0x574E40,
    );
}

/// Vertical-gradient circle with a dark rim.
#[allow(clippy::too_many_arguments)]
fn draw_circle_key(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    radius: usize,
    top: u32,
    bottom: u32,
    border: u32,
    lines: &[(&str, u8, u32)],
) {
    canvas.circle(cx, cy, radius, border);
    let inner = radius * 2 - 5;
    canvas.gradient_rounded_rect(Rect::centered(cx, cy, inner, inner), inner / 2, top, bottom);
    let count = lines.len();
    for (index, (text, size, color)) in lines.iter().enumerate() {
        let dy = if count == 1 {
            0isize
        } else {
            index as isize * 16 - 8
        };
        canvas.text_centered(text, cx, (cy as isize + dy) as usize, *size, *color);
    }
}

fn draw_green_pill(canvas: &mut Canvas, cx: usize, cy: usize, label: &str) {
    canvas.rounded_rect(Rect::centered(cx, cy, 68, 44), 22, DARK_EDGE);
    canvas.gradient_rounded_rect(Rect::centered(cx, cy, 63, 39), 19, GREEN_TOP, GREEN_BOTTOM);
    canvas.text_centered(label, cx, cy, 22, 0xF8FBF4);
}

/// Capsule tilted along (x0, y0)-(x1, y1), drawn as a thick rounded line with
/// a dark rim, a light upper edge and a shaded lower edge.
#[allow(clippy::too_many_arguments)]
fn draw_tilted_pill(
    canvas: &mut Canvas,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    cx: usize,
    cy: usize,
    label: &str,
) {
    canvas.line(x0, y0, x1, y1, 36, DARK_EDGE);
    canvas.line(x0, y0, x1, y1, 31, 0x8C939C);
    canvas.line(
        x0.saturating_sub(2),
        y0.saturating_sub(4),
        x1.saturating_sub(2),
        y1.saturating_sub(4),
        7,
        0xACB3BC,
    );
    canvas.line(x0 + 2, y0 + 4, x1 + 2, y1 + 4, 7, 0x767C85);
    canvas.text_centered(label, cx, cy, 20, 0xF7F8FA);
}

fn draw_deck(canvas: &mut Canvas) {
    // Hinge barrels.
    draw_barrel(canvas, 190);
    draw_barrel(canvas, 805);

    // Inner deck panel.
    canvas.gradient_rounded_rect(
        Rect {
            x: 22,
            y: 786,
            width: 1042,
            height: 632,
        },
        34,
        0xDCD3C8,
        0xEAE2D8,
    );

    // Bottom latch slot.
    canvas.gradient_rounded_rect(Rect::centered(538, 1364, 104, 52), 10, 0xEDE4D8, 0xD8CCB9);
    canvas.gradient_rounded_rect(Rect::centered(538, 1364, 82, 32), 6, 0x6E5937, 0x947A4F);

    // Control captions.
    for (label, cx, cy) in [
        ("插入", 85usize, 793usize),
        ("删除", 168, 793),
        ("查找", 85, 879),
        ("修改", 168, 879),
        ("汉英", 828, 794),
        ("游戏", 917, 794),
        ("系统", 1007, 794),
        ("学习", 828, 879),
        ("记事", 917, 879),
        ("换算", 1007, 879),
    ] {
        canvas.text_centered(label, cx, cy, 22, CAPTION);
    }

    // Left cluster: orange F1-F4 circles and the pink ON/OFF circle.
    for (index, (cx, cy)) in [(85usize, 837usize), (167, 837), (85, 922), (167, 922)]
        .into_iter()
        .enumerate()
    {
        let label = format!("F{}", index + 1);
        draw_circle_key(
            canvas,
            cx,
            cy,
            28,
            ORANGE_TOP,
            ORANGE_BOTTOM,
            DARK_EDGE,
            &[(&label, 20, 0xFDFBF6)],
        );
    }
    draw_circle_key(
        canvas,
        256,
        836,
        27,
        PINK_TOP,
        PINK_BOTTOM,
        DARK_EDGE,
        &[("ON", 12, 0x26243A), ("OFF", 12, 0x26243A)],
    );

    // Network circle.
    draw_circle_key(
        canvas,
        723,
        838,
        28,
        ORANGE_TOP,
        ORANGE_BOTTOM,
        DARK_EDGE,
        &[("网络", 20, 0xFDFBF6)],
    );

    // Angled grey pills: 复读 tilts down to the right, 发音 up to the right.
    draw_tilted_pill(canvas, 242, 901, 282, 933, 262, 918, "复读");
    draw_tilted_pill(canvas, 698, 933, 738, 901, 717, 918, "发音");

    // Right cluster: six green pills.
    for (label, cx, cy) in [
        ("英汉", 828usize, 836usize),
        ("行程", 917, 836),
        ("时间", 1006, 836),
        ("剑桥", 828, 921),
        ("名片", 917, 921),
        ("计算", 1006, 921),
    ] {
        draw_green_pill(canvas, cx, cy, label);
    }

    // Speaker grille: staggered rows of dark dots.
    for row in 0..7usize {
        let y = 801 + row * 18;
        let (start, count) = if row % 2 == 0 { (344, 9) } else { (325, 10) };
        for col in 0..count {
            canvas.circle(start + col * 37, y, 6, 0x1B191C);
        }
    }
}

fn draw_superscripts(canvas: &mut Canvas) {
    for (text, cx) in [
        ("sin⁻¹", 87usize),
        ("cos⁻¹", 190),
        ("tan⁻¹", 290),
        ("hyp", 390),
        ("#", 909),
    ] {
        canvas.text_centered(text, cx, 975, 20, SUP);
    }
    // Telephone handset icon above the MC key.
    canvas.rounded_rect(Rect::centered(1010, 969, 15, 5), 2, SUP);
    canvas.rounded_rect(Rect::centered(1004, 973, 5, 7), 2, SUP);
    canvas.rounded_rect(Rect::centered(1016, 973, 5, 7), 2, SUP);

    for (text, cx) in [
        ("10ˣ", 98usize),
        ("eˣ", 199),
        ("y√x", 300),
        ("x²", 402),
        ("?", 808),
        ("*", 909),
        ("输入", 1010),
    ] {
        canvas.text_centered(text, cx, 1064, 20, SUP);
    }

    for (text, cx) in [(")", 98usize), ("X!", 199), ("o'''", 301)] {
        canvas.text_centered(text, cx, 1155, 20, SUP);
    }

    for (text, cx) in [
        ("SHIFT", 188usize),
        ("反查 CAPS", 289),
        ("双解", 492),
        ("英解 −", 592),
        ("汉解 √", 695),
    ] {
        canvas.text_centered(text, cx, 1238, 20, SUP);
    }
}

fn is_orange_key(drow: u8, dcol: u8) -> bool {
    matches!((drow, dcol), (2, 8) | (3, 7) | (3, 8) | (3, 9))
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    canvas.rounded_rect(region, 18, KEY_EDGE);
    let face = inset(region, 3);
    let (top, bottom) = match (def.drow, def.dcol) {
        (1, 9) => (PINK_TOP, PINK_BOTTOM),
        (drow, dcol) if is_orange_key(drow, dcol) => (ORANGE_TOP, ORANGE_BOTTOM),
        _ => (KEY_TOP, KEY_BOTTOM),
    };
    canvas.gradient_rounded_rect(face, 15, top, bottom);
    draw_legend(canvas, def, cx, cy);
}

fn draw_bubble(canvas: &mut Canvas, cx: usize, cy: usize, digit: &str) {
    canvas.rounded_rect(
        Rect {
            x: cx,
            y: cy - 20,
            width: 32,
            height: 41,
        },
        8,
        BUBBLE,
    );
    canvas.text_centered(digit, cx + 16, cy, 36, BUBBLE_INK);
}

fn draw_bubble_dot(canvas: &mut Canvas, cx: usize, cy: usize) {
    canvas.rounded_rect(
        Rect {
            x: cx,
            y: cy - 20,
            width: 32,
            height: 41,
        },
        8,
        BUBBLE,
    );
    canvas.circle(cx + 16, cy, 5, BUBBLE_INK);
}

fn draw_sub(canvas: &mut Canvas, cx: usize, cy: usize, letter: &str, sub: &str) {
    canvas.text_centered(letter, cx - 18, cy, 28, KEY_INK);
    canvas.text_centered(sub, cx + 16, cy + 3, 16, SUB_INK);
}

fn draw_legend(canvas: &mut Canvas, def: &KeyDef, cx: usize, cy: usize) {
    match (def.drow, def.dcol) {
        (0, 0) => draw_sub(canvas, cx, cy, "Q", "sin"),
        (0, 1) => draw_sub(canvas, cx, cy, "W", "cos"),
        (0, 2) => draw_sub(canvas, cx, cy, "E", "tan"),
        (0, 3) => {
            canvas.text_centered("R", cx - 16, cy - 4, 28, KEY_INK);
            canvas.text_centered("1/X", cx + 12, cy + 8, 16, SUB_INK);
        }
        (0, 4) => {
            canvas.text_centered("T", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "7");
        }
        (0, 5) => {
            canvas.text_centered("Y", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "8");
        }
        (0, 6) => {
            canvas.text_centered("U", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "9");
        }
        (0, 7) => draw_sub(canvas, cx, cy, "I", "%"),
        (0, 8) => draw_sub(canvas, cx, cy, "O", "÷"),
        (0, 9) => draw_sub(canvas, cx, cy, "P", "MC"),
        (1, 0) => draw_sub(canvas, cx, cy, "A", "log"),
        (1, 1) => draw_sub(canvas, cx, cy, "S", "ln"),
        (1, 2) => draw_sub(canvas, cx, cy, "D", "xy"),
        (1, 3) => draw_sub(canvas, cx, cy, "F", "√"),
        (1, 4) => {
            canvas.text_centered("G", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "4");
        }
        (1, 5) => {
            canvas.text_centered("H", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "5");
        }
        (1, 6) => {
            canvas.text_centered("J", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "6");
        }
        (1, 7) => draw_sub(canvas, cx, cy, "K", "+/−"),
        (1, 8) => draw_sub(canvas, cx, cy, "L", "×"),
        (1, 9) => canvas.text_centered("MR", cx + 12, cy + 4, 16, SUB_INK),
        (2, 0) => draw_sub(canvas, cx, cy, "Z", "("),
        (2, 1) => draw_sub(canvas, cx, cy, "X", "π"),
        (2, 2) => draw_sub(canvas, cx, cy, "C", "EXP"),
        (2, 3) => draw_sub(canvas, cx, cy, "V", "C"),
        (2, 4) => {
            canvas.text_centered("B", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "1");
        }
        (2, 5) => {
            canvas.text_centered("N", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "2");
        }
        (2, 6) => {
            canvas.text_centered("M", cx - 18, cy, 28, KEY_INK);
            draw_bubble(canvas, cx, cy, "3");
        }
        (2, 7) => {
            canvas.triangle(cx - 18, cy - 6, 7, (0, -1), MAROON);
            canvas.triangle(cx - 18, cy + 6, 7, (0, -1), MAROON);
            canvas.text_centered("税", cx + 8, cy, 24, KEY_INK);
        }
        (2, 8) => {
            canvas.triangle(cx - 15, cy, 13, (0, -1), MAROON);
            canvas.text_centered("−", cx + 16, cy + 5, 20, SUB_INK);
        }
        (2, 9) => {
            canvas.triangle(cx - 17, cy - 7, 7, (0, 1), MAROON);
            canvas.triangle(cx - 17, cy + 6, 7, (0, 1), MAROON);
            canvas.text_centered("M−", cx + 13, cy, 20, SUB_INK);
        }
        (3, 0) => canvas.text_centered("求助", cx, cy, 22, RED_TEXT),
        (3, 1) => canvas.text_centered("中英数", cx, cy, 22, KEY_INK),
        (3, 2) => canvas.text_centered("输入法", cx, cy, 22, KEY_INK),
        (3, 3) => {
            canvas.text_centered("跳出", cx - 5, cy - 9, 22, KEY_INK);
            canvas.text_centered("AC", cx + 14, cy + 10, 14, RED_TEXT);
        }
        (3, 4) => {
            canvas.text_centered("符", cx - 17, cy - 11, 20, KEY_INK);
            canvas.text_centered("号", cx - 17, cy + 11, 20, KEY_INK);
            draw_bubble(canvas, cx, cy, "0");
        }
        (3, 5) => {
            canvas.circle(cx - 18, cy, 5, KEY_INK);
            draw_bubble_dot(canvas, cx, cy);
        }
        (3, 6) => {
            canvas.text_centered("空格", cx, cy - 8, 22, KEY_INK);
            canvas.text_centered("=", cx, cy + 10, 16, SUB_INK);
        }
        (3, 7) => {
            canvas.rounded_rect(Rect::centered(cx - 25, cy, 5, 22), 1, MAROON);
            canvas.triangle(cx - 7, cy, 11, (-1, 0), MAROON);
        }
        (3, 8) => {
            canvas.triangle(cx - 15, cy, 11, (0, 1), MAROON);
            canvas.text_centered("+", cx + 16, cy + 5, 24, SUB_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 14, cy, 11, (1, 0), MAROON);
            canvas.rounded_rect(Rect::centered(cx + 1, cy, 5, 22), 1, MAROON);
            canvas.text_centered("M+", cx + 16, cy + 6, 20, SUB_INK);
        }
        _ => canvas.text_centered(def.label, cx, cy, 20, KEY_INK),
    }
}
