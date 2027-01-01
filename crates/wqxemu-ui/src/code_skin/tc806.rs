//! TC806 code-drawn device skin: dark grey body with white round keys,
//! lavender navigation cluster and light-blue capsule keys.

use wqxemu_core::KeyDef;

use super::{draw_gradient_button, Canvas, Rect, SZ_KEY, SZ_LOGO, SZ_NUM, SZ_TEXT, WHITE};

const LCD_BG: u32 = 0x6A7464;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let rect = match (def.drow, def.dcol) {
        (0, 0) => Rect::centered(241, 838, 62, 62),
        (0, 1) => Rect::centered(363, 838, 90, 54),
        (0, 2) => Rect::centered(483, 838, 90, 54),
        (0, 3) => Rect::centered(603, 838, 90, 54),
        (0, 4) => Rect::centered(723, 838, 90, 54),
        (0, 5) => Rect::centered(843, 838, 88, 52),
        (1, row @ 0..=5) => {
            Rect::centered([156, 262, 369, 476, 583, 690][row as usize], 932, 92, 52)
        }
        (1, 6) => Rect::centered(822, 929, 66, 66),
        (1, 7) => Rect::centered(920, 929, 66, 66),
        (2, col @ 0..=9) => Rect::centered(
            [184, 264, 343, 422, 502, 582, 662, 741, 820, 900][col as usize],
            1010,
            56,
            56,
        ),
        (3, col @ 0..=10) => Rect::centered(
            [125, 209, 292, 376, 460, 544, 627, 711, 794, 878, 962][col as usize],
            1090,
            64,
            64,
        ),
        (4, col @ 0..=9) => Rect::centered(
            [164, 248, 332, 416, 499, 583, 666, 750, 834, 918][col as usize],
            1171,
            64,
            64,
        ),
        (5, col @ 0..=7) => Rect::centered(
            [114, 198, 282, 365, 448, 532, 616, 700][col as usize],
            1252,
            64,
            64,
        ),
        (6, col @ 0..=5) => {
            Rect::centered([127, 237, 347, 457, 566, 676][col as usize], 1342, 96, 58)
        }
        (7, 0) => Rect::centered(868, 1256, 68, 68),
        (7, 1) => Rect::centered(796, 1316, 68, 68),
        (7, 2) => Rect::centered(940, 1316, 68, 68),
        (7, 3) => Rect::centered(868, 1372, 68, 68),
        _ => return None,
    };
    Some(rect)
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas, screen);
    draw_keyboard(canvas, layout);
}

fn draw_shell(canvas: &mut Canvas, screen: Rect) {
    // Body.
    canvas.gradient_rounded_rect(
        Rect {
            x: 41,
            y: 1,
            width: 1003,
            height: 1434,
        },
        34,
        0x47484C,
        0x35363A,
    );
    // Light outer bevel and the dark rim band along the top edge.
    canvas.rounded_rect(
        Rect {
            x: 47,
            y: 1,
            width: 991,
            height: 5,
        },
        3,
        0x828286,
    );
    canvas.rounded_rect(
        Rect {
            x: 50,
            y: 6,
            width: 985,
            height: 20,
        },
        10,
        0x15161A,
    );
    // Groove lines running down both sides of the lid.
    for x in [54usize, 1018] {
        canvas.rounded_rect(
            Rect {
                x,
                y: 26,
                width: 12,
                height: 616,
            },
            6,
            0x2A2A2D,
        );
    }
    // Silver latch clip and the dark recess under it.
    canvas.rounded_rect(Rect::centered(543, 14, 86, 22), 8, 0x7C7C80);
    canvas.rounded_rect(Rect::centered(543, 40, 104, 26), 10, 0x0C0C0E);

    canvas.text_centered("文曲星", 212, 60, 48, 0xE8868A);
    canvas.text_centered("TC-806", 366, 67, 36, 0xE8C050);

    // Screen recess.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 18,
            y: screen.y - 18,
            width: screen.width + 36,
            height: screen.height + 36,
        },
        26,
        0x2A2B2F,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 6,
            y: screen.y - 6,
            width: screen.width + 12,
            height: screen.height + 12,
        },
        16,
        0x16171A,
    );
    canvas.rounded_rect(screen, 10, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: screen.x + 8,
            y: screen.y + 2,
            width: screen.width - 16,
            height: 7,
        },
        3,
        super::mix(LCD_BG, 0x000000, 5, 1),
    );

    for (label, y) in [
        ("同义", 168),
        ("反义", 229),
        ("辨析", 290),
        ("复数", 351),
        ("例句", 412),
    ] {
        canvas.text_centered(label, 978, y, 22, 0xF4F6F8);
    }
    canvas.text_centered("www.ggv.com.cn", 788, 646, 28, 0xFFFFFF);

    // Hinge: wide centre barrel flanked by two knuckles.
    cylinder(
        canvas,
        182,
        656,
        720,
        114,
        26,
        &[
            (0.00, 0x08080A),
            (0.07, 0x010101),
            (0.12, 0x1C1D1E),
            (0.18, 0x3E4143),
            (0.23, 0x49484E),
            (0.28, 0x68686B),
            (0.33, 0x817F87),
            (0.39, 0x7A7B80),
            (0.44, 0x525157),
            (0.49, 0x3B3A3E),
            (0.54, 0x303032),
            (0.60, 0x252527),
            (0.65, 0x1A1A1C),
            (0.70, 0x121214),
            (0.75, 0x0E0E10),
            (0.90, 0x0E0E0F),
            (0.97, 0x010101),
            (1.00, 0x2A2A2C),
        ],
    );
    for (x, w) in [(41usize, 141usize), (901, 142)] {
        cylinder(
            canvas,
            x,
            652,
            w,
            118,
            22,
            &[
                (0.00, 0x38393C),
                (0.07, 0x353538),
                (0.12, 0x2E2F32),
                (0.17, 0x737278),
                (0.22, 0x707174),
                (0.27, 0x55575A),
                (0.32, 0x696A70),
                (0.37, 0x84828A),
                (0.42, 0x7B7C81),
                (0.48, 0x4B4B4F),
                (0.53, 0x323335),
                (0.58, 0x262628),
                (0.63, 0x1F1E1F),
                (0.68, 0x18181A),
                (0.73, 0x111212),
                (0.78, 0x101010),
                (0.83, 0x050505),
                (0.88, 0x232325),
                (0.93, 0x2D2E31),
                (1.00, 0x383A3B),
            ],
        );
    }

    // Lower shell.
    canvas.gradient_rounded_rect(
        Rect {
            x: 44,
            y: 740,
            width: 998,
            height: 694,
        },
        30,
        0x45464A,
        0x38393D,
    );
}

/// Vertical gradient cylinder with rounded ends.
fn cylinder(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    radius: usize,
    stops: &[(f32, u32)],
) {
    for row in 0..height {
        let t = row as f32 / (height.max(2) - 1) as f32;
        let mut color = stops[stops.len() - 1].1;
        for pair in stops.windows(2) {
            let (t0, c0) = pair[0];
            let (t1, c1) = pair[1];
            if t >= t0 && t <= t1 {
                let k = if (t1 - t0).abs() < f32::EPSILON {
                    0.0
                } else {
                    (t - t0) / (t1 - t0)
                };
                color = super::mix(c0, c1, ((1.0 - k) * 1000.0) as u32, (k * 1000.0) as u32);
                break;
            }
        }
        let mut inset = 0usize;
        if radius > 0 {
            let depth = if row < radius {
                radius - row
            } else if row + radius >= height {
                row + radius - height + 1
            } else {
                0
            };
            if depth > 0 && depth <= radius {
                let span = ((radius * radius - depth * depth) as f32).sqrt() as usize;
                inset = radius - span;
            }
        }
        if width > inset * 2 {
            canvas.rounded_rect(
                Rect {
                    x: x + inset,
                    y: y + row,
                    width: width - inset * 2,
                    height: 1,
                },
                0,
                color,
            );
        }
    }
}

fn draw_keyboard(canvas: &mut Canvas, layout: &[KeyDef]) {
    // Recessed top control strip.
    canvas.rounded_rect(Rect::centered(544, 838, 752, 82), 41, 0x737379);
    canvas.rounded_rect(Rect::centered(544, 838, 746, 76), 38, 0x252429);

    // Decorative capsule outlines flanking the control strip.
    for x in [94, 130, 952, 987] {
        for y in [820, 850] {
            let outer = Rect::centered(x, y, 31, 16);
            canvas.rounded_rect(outer, 8, 0xB7B5BE);
            let inner = Rect {
                x: outer.x + 3,
                y: outer.y + 3,
                width: outer.width - 6,
                height: outer.height - 6,
            };
            canvas.rounded_rect(inner, 6, 0x1A181F);
        }
    }

    // Captions above the capsule rows and the number row.
    for (label, x) in [
        ("汉英", 156),
        ("记事", 262),
        ("换算", 369),
        ("游戏", 476),
        ("闹钟", 583),
    ] {
        canvas.text_centered_bold(label, x, 888, SZ_KEY, 0xE8EEF4);
    }
    for (index, label) in [
        "慢三", "慢二", "慢一", "正常", "快一", "新增", "编辑", "删除", "查找", "Caps",
    ]
    .iter()
    .enumerate()
    {
        let x = if index < 9 {
            [184, 264, 343, 422, 502, 582, 662, 741, 820][index]
        } else {
            918
        };
        canvas.text_centered(label, x, 974, SZ_TEXT, 0xDCEAF8);
    }
    // Signal strength bars next to the page keys.
    for base_x in [857, 955] {
        for (index, height) in [12, 20, 28].into_iter().enumerate() {
            let x = base_x + index * 9;
            canvas.rounded_rect(
                Rect {
                    x,
                    y: 940 - height,
                    width: 6,
                    height,
                },
                2,
                0xA1CDDD,
            );
        }
    }
    for x in [112, 970] {
        canvas.circle(x, 834, 9, 0x131319);
    }
    canvas.circle(962, 1046, 7, 0xFB86AD);
    canvas.text_centered("=", 677, 1296, 20, WHITE);
    canvas.circle(786, 1234, 8, 0xC8CCD0);
    canvas.rounded_rect(Rect::centered(978, 1215, 12, 25), 6, 0x101016);
    canvas.ring(978, 1223, 13, 4, 0x101016);
    canvas.rounded_rect(Rect::centered(978, 1214, 32, 12), 1, 0x39393D);
    canvas.rounded_rect(Rect::centered(978, 1215, 12, 25), 6, 0x101016);
    canvas.line(978, 1235, 978, 1243, 3, 0x101016);
    canvas.line(970, 1243, 986, 1243, 3, 0x101016);
    for x in [627, 878] {
        canvas.rounded_rect(
            Rect::centered(x + 2, 1046, 14, 14),
            0,
            if x == 627 { WHITE } else { 0x91DACC },
        );
    }
    canvas.rounded_rect(Rect::centered(629, 1046, 12, 12), 0, 0x37373C);
    for dy in [-1isize, 1] {
        canvas.line(
            625,
            (1046 + 4 * dy) as usize,
            633,
            (1046 - 4 * dy) as usize,
            1,
            WHITE,
        );
    }
    for (x, dir, col) in [(702, -1, WHITE), (804, 1, WHITE), (865, 1, 0x91DACC)] {
        canvas.triangle(x, 1046, 6, (dir, 0), col);
        if col == WHITE {
            canvas.line(
                (x as isize - 13 * dir) as usize,
                1040,
                (x as isize - 13 * dir) as usize,
                1052,
                3,
                WHITE,
            );
        }
    }
    super::barrel(
        canvas,
        Rect::centered(543, 1436, 130, 21),
        7,
        0x857F7C,
        0xFFFFFF,
    );
    canvas.rounded_rect(Rect::centered(545, 1412, 118, 36), 10, 0x1E1E20);
    canvas.gradient_rounded_rect(Rect::centered(545, 1411, 110, 30), 8, 0xE4E2DD, 0xC6C4BE);

    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn white_circle(canvas: &mut Canvas, region: Rect) -> Rect {
    let radius = region.height / 2;
    canvas.circle(
        region.x + radius,
        region.y + radius + 2,
        radius + 2,
        0xB9B6C0,
    );
    draw_gradient_button(canvas, region, radius, 0x1A1C20, 0xFAFBF6, 0xE0E3DC)
}

fn purple_circle(canvas: &mut Canvas, region: Rect) -> Rect {
    let radius = region.height / 2;
    canvas.circle(
        region.x + radius,
        region.y + radius + 2,
        radius + 2,
        0xB9B6C0,
    );
    draw_gradient_button(canvas, region, radius, 0x1A1C20, 0xE2DEF0, 0xB4AED4)
}

fn blue_capsule(canvas: &mut Canvas, region: Rect, label: &str, size: u8) {
    draw_gradient_button(
        canvas,
        region,
        region.height / 2,
        0x1C1E22,
        0xDCF4F8,
        0xB8E4EF,
    );
    canvas.text_centered_bold(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        0x1E2226,
    );
}

fn white_capsule(canvas: &mut Canvas, region: Rect, label: &str, size: u8) {
    draw_gradient_button(
        canvas,
        region,
        region.height / 2,
        0x1C1E22,
        0xFAFBF6,
        0xDFE3D8,
    );
    canvas.text_centered_bold(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        0x1E2226,
    );
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match (def.drow, def.dcol) {
        (0, 0) => {
            draw_gradient_button(canvas, region, 31, 0x2A0E0A, 0xE9504A, 0xB82620);
            canvas.ring(241, 838, 12, 3, WHITE);
            canvas.rounded_rect(Rect::centered(241, 827, 12, 9), 1, 0xE74741);
            canvas.line(241, 822, 241, 836, 3, WHITE);
        }
        (0, 1) => white_capsule(canvas, region, "目录", 20),
        (0, 2) => white_capsule(canvas, region, "帮助", 20),
        (0, 3) => white_capsule(canvas, region, "U盘", 20),
        (0, 4) => white_capsule(canvas, region, "录音笔", 20),
        (0, 5) => {
            draw_gradient_button(canvas, region, 26, 0x5A1A14, 0xF05A50, 0xC22B26);
            canvas.text_centered(
                "发音",
                region.x + region.width / 2,
                region.y + region.height / 2,
                20,
                WHITE,
            );
        }
        (1, row @ 0..=5) => {
            let label = ["英汉", "名片", "计算", "测验", "时间", "报时"][row as usize];
            blue_capsule(canvas, region, label, 20);
        }
        (1, 6) | (1, 7) => {
            purple_circle(canvas, region);
            if def.dcol == 6 {
                canvas.line(811, 942, 833, 942, 4, 0x222428);
            } else {
                canvas.line(909, 916, 931, 916, 4, 0x222428);
            }
            let direction = if def.dcol == 6 { (0, -1) } else { (0, 1) };
            canvas.triangle(
                region.x + region.width / 2,
                region.y + region.height / 2,
                12,
                direction,
                0x222428,
            );
        }
        (2, col) => {
            white_circle(canvas, region);
            let digit = if col == 9 {
                "0".to_owned()
            } else {
                (col + 1).to_string()
            };
            canvas.text_centered_bold(
                &digit,
                region.x + region.width / 2,
                region.y + region.height / 2,
                SZ_NUM,
                0x1E2226,
            );
        }
        (3, col @ 0..=9) => {
            white_circle(canvas, region);
            let labels = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"];
            let label = labels[col as usize];
            canvas.text_centered(
                label,
                region.x + region.width * if col < 8 { 34 } else { 50 } / 100,
                region.y + region.height / 2,
                SZ_LOGO,
                0x1E2226,
            );
            let sub = match col {
                0 => Some("sin"),
                1 => Some("cos"),
                2 => Some("tan"),
                3 => Some("1/X"),
                4 => Some("+"),
                5 => Some("−"),
                6 => Some("×"),
                7 => Some("÷"),
                _ => None,
            };
            if let Some(sub) = sub {
                canvas.text_centered(
                    sub,
                    region.x + region.width * 72 / 100,
                    region.y + region.height * 56 / 100,
                    SZ_TEXT,
                    0xAE2420,
                );
            }
            let sup = match col {
                0 => Some("sin⁻¹"),
                1 => Some("cos⁻¹"),
                2 => Some("tan⁻¹"),
                3 => Some("X!"),
                _ => None,
            };
            if let Some(sup) = sup {
                canvas.text_centered(
                    sup,
                    region.x + region.width / 2,
                    region.y - 11,
                    SZ_TEXT,
                    0xD8DCE0,
                );
            }
        }
        (3, 10) => {
            white_circle(canvas, region);
            let cx = region.x + region.width / 2;
            let cy = region.y + region.height / 2;
            canvas.triangle(cx - 5, cy, 7, (-1, 0), 0x1E2226);
            canvas.rounded_rect(Rect::centered(cx + 4, cy, 14, 5), 2, 0x1E2226);
        }
        (4, col @ 0..=9) => {
            white_circle(canvas, region);
            let labels = ["A", "S", "D", "F", "G", "H", "J", "K", "L", "."];
            let label = labels[col as usize];
            canvas.text_centered(
                label,
                region.x + region.width * if col < 8 { 34 } else { 50 } / 100,
                region.y + region.height / 2,
                SZ_LOGO,
                0x1E2226,
            );
            let sub = match col {
                0 => Some("log"),
                1 => Some("ln"),
                2 => Some("xʸ"),
                3 => Some("√"),
                4 => Some("M+"),
                5 => Some("M−"),
                6 => Some("MR"),
                7 => Some("MC"),
                _ => None,
            };
            if let Some(sub) = sub {
                canvas.text_centered(
                    sub,
                    region.x + region.width * 72 / 100,
                    region.y + region.height * 56 / 100,
                    SZ_TEXT,
                    0xAE2420,
                );
            }
            let sup = match col {
                0 => Some("10ˣ"),
                1 => Some("eˣ"),
                2 => Some("ʸ√x"),
                3 => Some("x²"),
                _ => None,
            };
            if let Some(sup) = sup {
                canvas.text_centered(
                    sup,
                    region.x + region.width / 2,
                    region.y - 11,
                    SZ_TEXT,
                    0xD8DCE0,
                );
            }
        }
        (5, col @ 0..=7) => {
            white_circle(canvas, region);
            let labels = ["SHIFT", "Z", "X", "C", "V", "B", "N", "M"];
            let label = labels[col as usize];
            let size = if col == 0 { SZ_KEY } else { SZ_LOGO };
            canvas.text_centered(
                label,
                region.x + region.width * if matches!(col, 0 | 1 | 7) { 50 } else { 34 } / 100,
                region.y + region.height / 2,
                size,
                0x1E2226,
            );
            let sub = match col {
                2 => Some("Exp"),
                3 => Some("±"),
                4 => Some("%"),
                5 => Some("AC"),
                6 => Some("C"),
                _ => None,
            };
            if let Some(sub) = sub {
                canvas.text_centered(
                    sub,
                    region.x + region.width * 72 / 100,
                    region.y + region.height * 56 / 100,
                    SZ_TEXT,
                    0xAE2420,
                );
            }
            let sup = match col {
                2 => Some("π"),
                3 => Some("Deg/Rad"),
                4 => Some("hyp"),
                _ => None,
            };
            if let Some(sup) = sup {
                canvas.text_centered(
                    sup,
                    region.x + region.width / 2,
                    region.y - 11,
                    SZ_TEXT,
                    0xD8DCE0,
                );
            }
        }
        (6, col @ 0..=5) => {
            let labels = ["符号", "输入法", "中/英", "返回", "空格", "输入"];
            blue_capsule(canvas, region, labels[col as usize], 20);
        }
        (7, col @ 0..=3) => {
            purple_circle(canvas, region);
            let direction = [(0isize, -1isize), (-1, 0), (1, 0), (0, 1)][col as usize];
            canvas.triangle(
                region.x + region.width / 2,
                region.y + region.height / 2,
                12,
                direction,
                0x222428,
            );
        }
        _ => {}
    }
}
