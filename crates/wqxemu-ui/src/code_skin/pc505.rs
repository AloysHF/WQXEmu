//! PC505 code-drawn device skin.
//!
//! A navy clamshell: the inside of the lid carries a dark printed panel with
//! the LCD, the weekday strip and the 1-7 ruler, three round F keys on the
//! panel's right edge, a star field on the lid's right side, and the brand
//! line above a grey signature plate. A barrel hinge joins the lid to the
//! deck: printed feature labels, light legend keycaps, pink pill keys with
//! the round F keys, a dot-matrix speaker grille and a 10x4 navy keypad with
//! yellow number bubbles.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const INK_WHITE: u32 = 0xF4F6FB;
const PANEL: u32 = 0x1E2947;
const GLASS: u32 = 0xA6B79C;
const BRAND: u32 = 0xA6F4EB;
const SUP: u32 = 0xF2EEFA;
const KEY_EDGE: u32 = 0x14141C;
const KEY_TOP: u32 = 0x575B69;
const KEY_BOTTOM: u32 = 0x363A48;
const KEYCAP_TOP: u32 = 0xC7CEE3;
const KEYCAP_BOTTOM: u32 = 0x8D95AF;
const KEYCAP_INK: u32 = 0x1B2338;
const PINK_TOP: u32 = 0xF1A8C0;
const PINK_BOTTOM: u32 = 0xD0839C;
const ONOFF_TOP: u32 = 0xC3CBE1;
const ONOFF_BOTTOM: u32 = 0x9098B2;
const BEIGE: u32 = 0x989BA1;
const STAR: u32 = 0x1C2439;

/// Keypad grid: ten columns and four rows.
const COLUMNS: [usize; 10] = [86, 188, 289, 390, 492, 593, 694, 796, 897, 998];
const ROWS: [usize; 4] = [1045, 1134, 1224, 1314];
const KEY_WIDTH: usize = 80;
const KEY_HEIGHT: usize = 54;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow == 4 {
        return match def.dcol {
            0..=5 => Some(Rect::centered(
                [113, 224, 334, 444, 555, 665][def.dcol as usize],
                869,
                81,
                40,
            )),
            6..=9 => Some(Rect::centered(
                [429, 510, 590, 671][(def.dcol - 6) as usize],
                957,
                48,
                48,
            )),
            10 => Some(Rect::centered(777, 909, 62, 32)),
            _ => None,
        };
    }
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas);
    draw_lid(canvas, screen);
    draw_base(canvas);
    super::pc_keypad::captions(canvas, wqxemu_core::MachineModel::Pc505, COLUMNS, ROWS, SUP);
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
    (21, 122, 969),
    (24, 88, 998),
    (27, 76, 1009),
    (30, 67, 1015),
    (33, 61, 1024),
    (36, 55, 1028),
    (39, 50, 1033),
    (42, 46, 1039),
    (45, 42, 1042),
    (48, 39, 1045),
    (51, 36, 1048),
    (54, 33, 1051),
    (57, 30, 1054),
    (60, 28, 1056),
    (63, 26, 1059),
    (66, 24, 1061),
    (69, 22, 1062),
    (72, 20, 1064),
    (75, 18, 1066),
    (78, 17, 1067),
    (81, 16, 1069),
    (84, 14, 1070),
    (87, 13, 1071),
    (90, 12, 1072),
    (93, 11, 1073),
    (96, 10, 1074),
    (99, 9, 1076),
    (102, 9, 1076),
    (105, 8, 1076),
    (108, 7, 1077),
    (111, 7, 1078),
    (114, 6, 1078),
    (117, 6, 1079),
    (120, 5, 1080),
    (140, 3, 1081),
    (160, 3, 1082),
    (180, 3, 1081),
    (200, 4, 1081),
    (220, 4, 1080),
    (240, 4, 1080),
    (260, 3, 1081),
    (280, 4, 1080),
    (300, 4, 1080),
    (320, 5, 1079),
    (340, 5, 1079),
    (360, 4, 1080),
    (380, 5, 1079),
    (400, 5, 1079),
    (420, 6, 1079),
    (440, 6, 1078),
    (460, 5, 1078),
    (480, 6, 1078),
    (500, 6, 1078),
    (520, 6, 1078),
    (540, 7, 1077),
    (560, 7, 1077),
    (580, 7, 1077),
    (600, 7, 1078),
    (620, 7, 1077),
    (640, 8, 1076),
    (660, 8, 1077),
    (680, 9, 1074),
    (700, 13, 1070),
    (703, 15, 1069),
    (706, 15, 1069),
    (709, 17, 1067),
    (712, 18, 1066),
    (715, 20, 1066),
    (718, 21, 1063),
    (721, 23, 1062),
    (724, 25, 1060),
    (727, 27, 1057),
    (730, 28, 1057),
    (733, 28, 1057),
    (736, 28, 1057),
    (739, 28, 1057),
    (742, 28, 1057),
    (745, 28, 1058),
    (748, 28, 1058),
    (751, 28, 1057),
    (754, 28, 1057),
    (757, 28, 1057),
    (760, 28, 1057),
    (763, 28, 1057),
    (766, 28, 1057),
    (769, 28, 1058),
    (772, 28, 1058),
    (775, 28, 1058),
    (778, 28, 1058),
    (781, 28, 1058),
    (784, 28, 1059),
    (787, 28, 1059),
    (790, 28, 1058),
    (793, 28, 1058),
    (796, 28, 1058),
    (799, 28, 1058),
    (800, 28, 1058),
    (840, 24, 1061),
    (880, 21, 1065),
    (920, 16, 1068),
    (960, 13, 1072),
    (1000, 10, 1074),
    (1040, 8, 1076),
    (1080, 7, 1076),
    (1120, 7, 1076),
    (1160, 7, 1076),
    (1200, 7, 1076),
    (1240, 7, 1076),
    (1280, 7, 1076),
    (1320, 7, 1076),
    (1360, 14, 1069),
    (1392, 33, 1052),
    (1394, 34, 1049),
    (1396, 36, 1047),
    (1398, 39, 1046),
    (1400, 41, 1043),
    (1402, 43, 1040),
    (1404, 46, 1037),
    (1406, 49, 1034),
    (1408, 52, 1031),
    (1410, 56, 1029),
    (1412, 60, 1025),
    (1414, 65, 1019),
    (1416, 70, 1015),
    (1418, 76, 1009),
    (1420, 85, 999),
    (1422, 97, 983),
    (1424, 348, 673),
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
    (21, 0x2A2A34),
    (24, 0x2E2E38),
    (30, 0x4A4C58),
    (36, 0x212228),
    (42, 0x1B1C24),
    (48, 0x414350),
    (54, 0x393D52),
    (60, 0x262935),
    (70, 0x20232A),
    (80, 0x333749),
    (90, 0x353A4D),
    (96, 0x1E2947),
    (300, 0x34394E),
    (400, 0x33384E),
    (500, 0x31364C),
    (600, 0x30354B),
    (660, 0x30344A),
    (700, 0x2E3246),
    (708, 0x363A4D),
    (716, 0x555661),
    (724, 0x22242B),
    (732, 0x171924),
    (740, 0x54576A),
    (748, 0xACAEBA),
    (756, 0x2A2E3E),
    (764, 0x1C1E26),
    (772, 0x12121B),
    (780, 0x050508),
    (788, 0x030407),
    (796, 0x595D6E),
    (800, 0x353748),
    (820, 0x3E4254),
    (840, 0x343847),
    (900, 0x323544),
    (960, 0x2A2C3A),
    (1000, 0x2B2E3C),
    (1040, 0x2A2E3D),
    (1100, 0x262A38),
    (1200, 0x2C2F3E),
    (1300, 0x282C3A),
    (1340, 0x313446),
    (1360, 0x323441),
    (1380, 0x2A2B34),
    (1400, 0x272A33),
    (1424, 0x3A3F4A),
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

fn ellipse(canvas: &mut Canvas, cx: usize, cy: usize, rx: usize, ry: usize, color: u32) {
    for dy in 0..=ry {
        for sign in [0isize, 1] {
            let y = if sign == 0 {
                cy + dy
            } else {
                cy.saturating_sub(dy)
            };
            if dy == 0 && sign == 1 {
                continue;
            }
            let t = dy as f32 / ry as f32;
            if t > 1.0 {
                continue;
            }
            let half = (rx as f32 * (1.0 - t * t).sqrt()) as usize;
            if half == 0 {
                continue;
            }
            canvas.rounded_rect(
                Rect {
                    x: cx - half,
                    y,
                    width: half * 2,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

/// Piecewise-linear colour ramp.
fn ramp(stops: &[(u16, u32)], y: usize) -> u32 {
    if y <= stops[0].0 as usize {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as u32;
            let t = (y as u32).saturating_sub(y0 as u32);
            return mix(c0, c1, d - t, t);
        }
    }
    stops[stops.len() - 1].1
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

    // Hinge shoulders: the two lighter sections flanking the dark barrel.
    const SHOULDER_STOPS: &[(u16, u32)] = &[
        (700, 0x32364A),
        (708, 0x323549),
        (716, 0x1D1E2A),
        (724, 0x191B25),
        (732, 0x030305),
        (740, 0x030304),
        (748, 0x585C69),
        (756, 0x5A5D6A),
        (764, 0x4C4F5F),
        (772, 0x525565),
        (780, 0x585B6C),
        (788, 0x313644),
        (796, 0x5D5E6F),
    ];
    for y in 700..=796usize {
        let Some((left, right)) = span(y) else {
            continue;
        };
        let color = ramp(SHOULDER_STOPS, y);
        canvas.rounded_rect(
            Rect {
                x: left,
                y,
                width: 130usize.saturating_sub(left),
                height: 1,
            },
            0,
            color,
        );
        if right > 951 {
            canvas.rounded_rect(
                Rect {
                    x: 951,
                    y,
                    width: right - 950,
                    height: 1,
                },
                0,
                color,
            );
        }
    }

    // Latch clip in the middle of the top edge.
    canvas.gradient_rounded_rect(
        Rect {
            x: 502,
            y: 24,
            width: 80,
            height: 34,
        },
        7,
        0x56585F,
        0x4E5158,
    );
    canvas.rounded_rect(
        Rect {
            x: 502,
            y: 56,
            width: 80,
            height: 38,
        },
        4,
        0x07080C,
    );
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    super::pc500::stars(canvas, STAR);
    // Dark navy printed panel that carries the LCD window.
    canvas.rounded_rect(
        Rect {
            x: 53,
            y: 90,
            width: 848,
            height: 382,
        },
        22,
        PANEL,
    );

    // Weekday strip above the screen.
    for (index, cx) in [477usize, 518, 558, 600, 640, 681, 721]
        .into_iter()
        .enumerate()
    {
        let label = ["日", "一", "二", "三", "四", "五", "六"][index];
        canvas.text_centered(label, cx, 114, 20, INK_WHITE);
    }

    // Screen bezel and glass.
    canvas.rounded_rect(
        Rect {
            x: 130,
            y: 137,
            width: 668,
            height: 278,
        },
        4,
        0x1E211E,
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
        0x6E7E6C,
        GLASS,
    );

    // Number ruler under the screen.
    for (index, cx) in [271usize, 342, 413, 485, 556, 628, 700]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(&(index + 1).to_string(), cx, 437, 20, INK_WHITE);
    }

    // Three round function keys on the right of the panel.
    for (index, (cx, cy, label)) in [
        (861usize, 157usize, "同义"),
        (861, 238, "反义"),
        (861, 320, "时态"),
    ]
    .into_iter()
    .enumerate()
    {
        canvas.text_centered(label, 822, cy, 16, INK_WHITE);
        canvas.circle(cx, cy, 15, 0xFBFBF6);
        canvas.text_centered(&format!("F{}", index + 1), cx, cy, 16, INK_WHITE);
    }

    // Star print on the light-blue right side of the lid.
    // Brand block: cyan brush script plus the model digits.
    canvas.text_centered_italic("文曲星", 161, 583, 48, BRAND);
    canvas.text_centered_italic("PC", 284, 582, 46, 0xFFFFFF);
    canvas.text_centered_italic("505", 362, 590, 32, 0xFFFFFF);

    // Beige signature plate.
    ellipse(canvas, 795, 583, 222, 48, BEIGE);
    canvas.text_centered("签名档", 944, 583, 20, 0xFAFAF4);
}

fn draw_base(canvas: &mut Canvas) {
    super::pc500::grille(canvas, 822);
    // Feature labels under the lid edge: 汉英 / 记事 / ...
    for (label, cx) in [
        ("汉英", 113usize),
        ("记事", 224),
        ("换算", 334),
        ("测验", 445),
        ("游戏", 555),
        ("其它", 665),
    ] {
        canvas.text_centered(label, cx, 827, 16, 0xE4E0F2);
    }
    // Soft legend keycaps.
    for (label, cx) in [
        ("英汉", 113usize),
        ("名片", 224),
        ("计算", 334),
        ("提醒", 444),
        ("资料", 555),
        ("时间", 665),
    ] {
        canvas.rounded_rect(Rect::centered(cx, 868, 81, 40), 9, 0x22232B);
        canvas.gradient_rounded_rect(
            Rect::centered(cx, 869, 78, 36),
            8,
            KEYCAP_TOP,
            KEYCAP_BOTTOM,
        );
        canvas.text_centered(label, cx, 868, 20, KEYCAP_INK);
    }
    // Labels above the grey round function keys.
    for (label, cx) in [
        ("插入", 429usize),
        ("删除", 510),
        ("查找", 590),
        ("修改", 671),
    ] {
        canvas.text_centered(label, cx, 910, 16, 0xE4E0F2);
    }
    // Pink pill keys.
    for (label, cx) in [("发音", 113usize), ("报时", 224), ("快捷", 334)] {
        canvas.rounded_rect(Rect::centered(cx, 957, 82, 38), 18, 0x1B1B24);
        canvas.gradient_rounded_rect(Rect::centered(cx, 957, 78, 34), 16, PINK_TOP, PINK_BOTTOM);
        canvas.text_centered(label, cx, 957, 16, 0xFFFFFF);
    }
    // Round function keys on the deck.
    for (index, cx) in [429usize, 510, 590, 671].into_iter().enumerate() {
        canvas.circle(cx, 957, 24, 0x1D2030);
        canvas.circle(cx, 957, 21, 0x969BA2);
        canvas.circle(cx, 955, 19, 0x53585F);
        canvas.text_centered(&format!("F{}", index + 1), cx, 957, 16, INK_WHITE);
    }
    // ON/OFF key and its printed caption.
    canvas.rounded_rect(Rect::centered(777, 909, 62, 32), 8, 0x1A1C22);
    canvas.gradient_rounded_rect(Rect::centered(777, 909, 58, 28), 7, ONOFF_TOP, ONOFF_BOTTOM);
    canvas.text_centered("ON/OFF", 777, 957, 16, INK_WHITE);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    canvas.rounded_rect(region, 12, 0xB3ACA0);
    canvas.rounded_rect(inset(region, 1), 11, KEY_EDGE);
    canvas.gradient_rounded_rect(inset(region, 4), 8, KEY_TOP, KEY_BOTTOM);
    super::pc_keypad::draw(
        canvas,
        wqxemu_core::MachineModel::Pc505,
        region,
        def.drow,
        def.dcol,
    );
}
