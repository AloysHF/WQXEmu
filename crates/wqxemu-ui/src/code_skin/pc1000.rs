//! PC1000 code-drawn device skin.
//!
//! Geometry is measured from the reference photo in the 1086x1448 skin
//! coordinate space: the arched lid with its central latch and rounded-step
//! lower-right notch, the silver lower case with a rounded bottom, the three
//! hinge drums, the slanted media panel, the elliptical speaker grille and the
//! recessed LCD bezel with its inner shadow.

use wqxemu_core::{KeyDef, MachineModel};

use super::{draw_aux_button, draw_keys, Canvas, Rect, SZ_INFO, SZ_KEY, SZ_TAG, SZ_TEXT};

/// Linear interpolation over a sorted list of (y, value) control points.
fn interp(points: &[(usize, usize)], y: usize) -> usize {
    if y <= points[0].0 {
        return points[0].1;
    }
    for pair in points.windows(2) {
        if y <= pair[1].0 {
            let t = (y - pair[0].0) as f32 / (pair[1].0 - pair[0].0).max(1) as f32;
            return (pair[0].1 as f32 * (1.0 - t) + pair[1].1 as f32 * t).round() as usize;
        }
    }
    points.last().unwrap().1
}

/// Measured left outer edge of the upper lid (right edge mirrors about x=543).
const LID_LEFT: &[(usize, usize)] = &[
    (14, 495),
    (16, 342),
    (20, 256),
    (24, 184),
    (28, 125),
    (32, 82),
    (36, 72),
    (40, 66),
    (48, 58),
    (56, 53),
    (68, 49),
    (100, 48),
    (300, 45),
    (400, 46),
    (500, 48),
    (560, 49),
    (600, 50),
    (650, 52),
];

/// Measured right outer edge of the upper lid down to the lower-right step.
const LID_RIGHT: &[(usize, usize)] = &[
    (14, 591),
    (16, 754),
    (20, 840),
    (24, 906),
    (28, 968),
    (32, 1004),
    (36, 1014),
    (40, 1020),
    (48, 1028),
    (56, 1033),
    (68, 1036),
    (100, 1037),
    (300, 1040),
    (400, 1039),
    (500, 1038),
    (560, 1037),
    (570, 1035),
    (580, 1028),
    (590, 1012),
    (595, 998),
    (600, 970),
    (601, 950),
];

/// Outer right edge of the short right-hand step below y=601: the curved
/// notch wall that joins the upper lid to the full-height left half.
const NOTCH_OUTER: &[(usize, usize)] = &[
    (601, 577),
    (605, 575),
    (610, 566),
    (620, 555),
    (630, 547),
    (640, 541),
    (650, 535),
    (653, 532),
];

/// Inner edge of the thick black notch arc: the right edge of the silver lid
/// face. Above y=570 the silver face reaches the outer rim; below it the
/// black band widens and sweeps down-left to the bottom of the left half.
const NOTCH_INNER: &[(usize, usize)] = &[
    (570, 580),
    (575, 557),
    (580, 540),
    (585, 534),
    (590, 524),
    (595, 516),
    (600, 510),
    (610, 504),
    (620, 497),
    (630, 491),
    (640, 486),
    (648, 480),
];

/// Measured left outer edge of the lower keyboard case (rounded bottom).
const CASE_LEFT: &[(usize, usize)] = &[
    (655, 53),
    (660, 50),
    (668, 46),
    (676, 45),
    (700, 45),
    (900, 38),
    (1100, 31),
    (1325, 26),
    (1340, 30),
    (1352, 37),
    (1360, 46),
    (1368, 70),
    (1372, 114),
    (1376, 166),
    (1380, 224),
    (1384, 303),
    (1388, 404),
    (1392, 496),
    (1394, 530),
];

/// Measured right outer edge of the lower keyboard case.
const CASE_RIGHT: &[(usize, usize)] = &[
    (655, 1023),
    (660, 1031),
    (668, 1038),
    (676, 1041),
    (700, 1042),
    (900, 1047),
    (1100, 1055),
    (1325, 1061),
    (1340, 1056),
    (1352, 1049),
    (1360, 1040),
    (1368, 1021),
    (1372, 983),
    (1376, 931),
    (1380, 866),
    (1384, 789),
    (1388, 689),
    (1392, 588),
    (1394, 555),
];

fn draw_upper_lid(canvas: &mut Canvas) {
    // Dark silhouette: the right-hand half ends at y=601 with a ~30px black
    // bottom band, while the left half continues to y=653 with only a thin
    // dark bottom rim. The wall between them is the rounded-step notch.
    canvas.fill_profile(
        14,
        654,
        |y| {
            let right = if y <= 601 {
                interp(LID_RIGHT, y)
            } else {
                interp(NOTCH_OUTER, y)
            };
            Some((interp(LID_LEFT, y), right))
        },
        |y| {
            if y >= 570 {
                super::mix(0x3C3D3E, 0x0C0D0E, (y - 570) as u32, 10)
            } else {
                super::mix(
                    0x383C41,
                    0x171A1D,
                    (653 - y) as u32,
                    y.saturating_sub(14) as u32,
                )
            }
        },
    );
    // Silver face inset ~24px from the dark rim. Its top edge follows the
    // arched inner contour (y=41 at the centre, y=58 near the sides), so the
    // black rim stays a uniform ~27px thick along the curve. The lower right
    // is truncated by the inner edge of the black notch arc.
    for y in 36..648 {
        let l = interp(LID_LEFT, y) + 24;
        let r = if y < 570 {
            interp(LID_RIGHT, y).saturating_sub(24)
        } else {
            interp(NOTCH_INNER, y)
        };
        let color = super::mix(
            0xDCDCDD,
            0xC6C7C8,
            (648 - y) as u32,
            y.saturating_sub(36) as u32,
        );
        for x in l..r {
            let dx = (x as f32 - 543.0) / 443.0;
            let inner_top = 40.0 + 18.0 * dx * dx;
            if (y as f32) >= inner_top {
                canvas.set_pixel(x, y, color);
            }
        }
    }

    // Central black latch/clip protruding at the very top (measured x=510..576).
    canvas.gradient_rounded_rect(
        Rect {
            x: 508,
            y: 12,
            width: 70,
            height: 21,
        },
        8,
        0x3A3E42,
        0x121416,
    );
    canvas.rounded_rect(
        Rect {
            x: 516,
            y: 14,
            width: 54,
            height: 3,
        },
        1,
        0x6E7276,
    );
}

fn draw_lower_case(canvas: &mut Canvas) {
    // Thin dark outline around the silver lower case, then a silver gradient
    // body with a rounded bottom edge (no heavy black frame).
    canvas.fill_profile(
        655,
        1395,
        |y| Some((interp(CASE_LEFT, y), interp(CASE_RIGHT, y))),
        |_| 0x3B3E42,
    );
    canvas.fill_profile(
        658,
        1392,
        |y| {
            let l = interp(CASE_LEFT, y) + 5;
            let r = interp(CASE_RIGHT, y).saturating_sub(5);
            (l < r).then_some((l, r))
        },
        |y| {
            super::mix(
                0xD2D3D4,
                0xC6C7C8,
                (1392 - y) as u32,
                y.saturating_sub(658) as u32,
            )
        },
    );
    // Top bevel shadow just under the hinge, measured ~173 at y=680.
    canvas.fill_profile(
        658,
        696,
        |y| {
            let l = interp(CASE_LEFT, y) + 5;
            let r = interp(CASE_RIGHT, y).saturating_sub(5);
            (l < r).then_some((l, r))
        },
        |y| {
            let v = interp(&[(658, 168), (680, 175), (696, 212)], y) as u32;
            (v << 16) | (v << 8) | v
        },
    );
    // Subtle bottom bevel shadow.
    canvas.fill_profile(
        1360,
        1390,
        |y| {
            let l = interp(CASE_LEFT, y) + 7;
            let r = interp(CASE_RIGHT, y).saturating_sub(7);
            (l < r).then_some((l, r))
        },
        |y| super::mix(0xCFD0D1, 0xB8B9BA, (y - 1360) as u32, 12),
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    // Silver rounded end cap on the left, then three black hinge drums
    // (measured y=654..690, x=126..500).
    canvas.gradient_rounded_rect(
        Rect {
            x: 50,
            y: 654,
            width: 76,
            height: 36,
        },
        14,
        0xEFEFF0,
        0xC2C3C5,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 126,
            y: 653,
            width: 94,
            height: 37,
        },
        10,
        0x383A3D,
        0x141619,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 220,
            y: 654,
            width: 190,
            height: 36,
        },
        6,
        0x303235,
        0x121416,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 410,
            y: 653,
            width: 90,
            height: 37,
        },
        10,
        0x383A3D,
        0x141619,
    );
    // thin specular lines on the drums
    for x in [132, 226, 416] {
        canvas.rounded_rect(
            Rect {
                x,
                y: 656,
                width: 76,
                height: 2,
            },
            1,
            0x5C5F62,
        );
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Elliptical stamped-metal grille measured at centre (187, 830),
    // rx=112, ry=120. The 12 recessed bars follow the elliptical clip with
    // almost square ends and a 1px bevelled tip.
    let (cx, cy, rx, ry) = (187isize, 830isize, 115isize, 120isize);
    for dy in -130..=130 {
        for dx in -130..=130 {
            let d =
                ((dx * dx) as f32 / (rx * rx) as f32 + (dy * dy) as f32 / (ry * ry) as f32).sqrt();
            let color = if d <= 1.0 {
                0xCFD0D1
            } else if d <= 1.04 {
                0xAEB0B2
            } else if d <= 1.09 {
                0xDFE0E1
            } else if d <= 1.14 {
                0x9EA0A2
            } else {
                continue;
            };
            canvas.set_pixel((cx + dx) as usize, (cy + dy) as usize, color);
        }
    }
    // 12 dark recessed slots measured on the reference at these rows.
    const BAR_ROWS: [usize; 12] = [720, 737, 756, 775, 794, 813, 833, 853, 873, 893, 913, 933];
    for (bar, &y0) in BAR_ROWS.iter().enumerate() {
        let height = if bar == 0 { 5 } else { 8 };
        for (row, y) in (y0..(y0 + height).min(1000)).enumerate() {
            let dy = y as isize - cy;
            let half =
                ((1.0 - (dy * dy) as f32 / (ry * ry) as f32).max(0.0).sqrt() * rx as f32) as usize;
            let slant = 1 + row / 5;
            if half > slant + 2 {
                for x in (cx as usize - half + slant)..(cx as usize + half - slant) {
                    canvas.set_pixel(x, y, 0x141618);
                }
            }
        }
    }
}

fn draw_media_bar(canvas: &mut Canvas) {
    // Cast shadow below the silver panel (y=744..771), measured from the
    // reference at x=700: 134 -> 115 -> 100 -> 85 -> 100 -> 200.
    const MEDIA_SHADOW: &[(usize, usize)] = &[
        (744, 140),
        (748, 115),
        (760, 100),
        (766, 85),
        (769, 100),
        (771, 200),
    ];
    canvas.fill_profile(
        744,
        772,
        |y| {
            let l = 575 + (y - 744) * 14 / 28;
            (l < 1000).then_some((l, 1000))
        },
        |y| {
            let v = interp(MEDIA_SHADOW, y) as u32;
            (v << 16) | (v << 8) | v
        },
    );
    // Slanted silver panel with a thin dark outline: top-left (535,670),
    // bottom-left (571,738), right edge x=999.
    canvas.fill_profile(
        668,
        740,
        |y| {
            let l = 535 + (y - 668) * 36 / 70 + if y < 680 { (680 - y) * 2 } else { 0 };
            let r = 999
                - if y < 678 {
                    (678 - y) * 2
                } else if y > 728 {
                    (y - 728) * 2
                } else {
                    0
                };
            (l < r).then_some((l, r))
        },
        |_| 0x2B2E31,
    );
    canvas.fill_profile(
        671,
        738,
        |y| {
            let l = 538 + (y - 671) * 33 / 67 + if y < 683 { (683 - y) * 2 } else { 0 };
            let r = 996
                - if y < 681 {
                    (681 - y) * 2
                } else if y > 726 {
                    (y - 726) * 2
                } else {
                    0
                };
            (l < r).then_some((l, r))
        },
        |y| {
            super::mix(
                0xF0F0F1,
                0xDADBDC,
                (738 - y) as u32,
                y.saturating_sub(671) as u32,
            )
        },
    );
    // Bright bevel line along the lower edge of the panel.
    canvas.fill_profile(
        740,
        744,
        |y| ((580 + (y - 740) * 4) < 996).then_some((580 + (y - 740) * 4, 996)),
        |_| 0xE3E3E4,
    );
    let ink = 0x1A1C1E;
    // Measured player icons: play, skip-back, record, stop.
    canvas.triangle(674, 701, 12, (1, 0), ink);
    canvas.rounded_rect(Rect::centered(764, 701, 4, 28), 0, ink);
    canvas.triangle(782, 701, 11, (-1, 0), ink);
    canvas.triangle(808, 701, 11, (-1, 0), ink);
    canvas.circle(900, 705, 10, 0xC02020);
    canvas.line(914, 715, 928, 690, 3, ink);
    canvas.rounded_rect(Rect::centered(939, 701, 17, 18), 2, ink);
}

fn draw_lcd_and_branding(canvas: &mut Canvas, screen: Rect) {
    // Thin recessed bezel: a 1-2px dark rim with a bright lower highlight,
    // plus a soft shadow fading into the glass from the top/left/right.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 2,
            y: screen.y - 2,
            width: screen.width + 4,
            height: screen.height + 4,
        },
        2,
        0x6E7275,
    );
    canvas.fill_profile(
        screen.y + screen.height,
        screen.y + screen.height + 3,
        |_| Some((screen.x, screen.x + screen.width)),
        |_| 0xE1E1E2,
    );
    canvas.rounded_rect(screen, 1, 0xA0B2A1);
    // Inner shadows on the glass, blended into the uniform LCD tint.
    let glass = 0xA0B2A1;
    let shadow = 0x263026;
    let left = screen.x;
    let right = screen.x + screen.width;
    let top = screen.y;
    let bottom = screen.y + screen.height;
    for y in top..bottom {
        let top_t = (10 - (y - top).min(10)) as u32;
        let bot_t = (7 - (bottom.saturating_sub(1) - y).min(7)) as u32;
        for x in left..right {
            let l_t = (11 - (x - left).min(11)) as u32;
            let r_t = (8 - (right.saturating_sub(1) - x).min(8)) as u32;
            // strongest of the four edge weights, fading linearly to zero
            let w = top_t
                .saturating_mul(255)
                .saturating_div(10)
                .max(bot_t.saturating_mul(36).saturating_div(7))
                .max(l_t.saturating_mul(110).saturating_div(11))
                .max(r_t.saturating_mul(140).saturating_div(8));
            canvas.set_pixel(x, y, super::mix(glass, shadow, 255 - w, w));
        }
    }
    // Digits 1-9 measured at x=291..727 (spacing 54.5), y~447.
    for number in 1..=9 {
        let x = 291 + (number - 1) * 55;
        canvas.text_centered(&number.to_string(), x, 447, SZ_INFO, 0x35383B);
    }

    // F1-F4: small dark oval keys on the right, centred x=916, y=137/190/245/300.
    for (index, y) in [137usize, 190, 245, 300].into_iter().enumerate() {
        let captions = ["同反义", "变 化", "辨 析", "例 句"];
        canvas.text_centered(captions[index], 848, y, SZ_INFO + 2, 0x26292C);
        // Silver oval base, dark left half for the F label.
        canvas.ellipse(930, y, 26, 12, 0xC6C8CA);
        canvas.ellipse(916, y, 16, 11, 0x1C1F22);
        canvas.text_centered(&format!("F{}", index + 1), 916, y, SZ_TAG, 0xFFFFFF);
    }

    // Branding prints directly on the silver lid. Measured centres:
    // 文曲星 (206,579) white brush logo with a dark shadow, stylised teal
    // e1000 (383,573), 真人发音 (886,491) with Human Intonation below, and
    // www.ggv.com.cn (681,524).
    canvas.text_centered("文曲星", 210, 581, 52, 0x7E8286);
    canvas.text_centered("文曲星", 208, 579, 52, 0xFAFAFB);
    draw_pc1000_mark(canvas);
    canvas.text_centered("1000", 420, 573, 36, 0x0D7A8C);
    canvas.text_centered("真人发音", 888, 493, 48, 0xF2F2F2);
    canvas.text_centered("真人发音", 886, 491, 48, 0x3A3E42);
    canvas.text_centered("Human Intonation", 899, 532, SZ_KEY, 0x2E3236);
    canvas.text_centered("www.ggv.com.cn", 683, 526, SZ_INFO, 0xFFFFFF);
    canvas.text_centered("www.ggv.com.cn", 681, 524, SZ_INFO, 0x8A8E92);
}

/// Stylised italic "PC" ligature of the PC1000 teal model mark (measured
/// x=319..385, y=551..595), drawn as smooth polylines rather than a bitmap.
fn draw_pc1000_mark(canvas: &mut Canvas) {
    let color = 0x0D7A8C;
    let halo = 0xF0F0F0;
    let strokes: &[(&[(usize, usize)], usize)] = &[
        // Long diagonal stem of the italic P
        (&[(319, 594), (332, 577), (348, 560), (363, 553)], 6),
        // Upper bowl of the P
        (
            &[
                (363, 553),
                (376, 551),
                (385, 555),
                (385, 562),
                (376, 568),
                (358, 571),
                (344, 570),
            ],
            5,
        ),
        // Nested C below the P bowl
        (
            &[
                (374, 577),
                (359, 577),
                (346, 580),
                (338, 586),
                (341, 592),
                (354, 595),
                (371, 590),
            ],
            5,
        ),
    ];
    // Thin light halo around the teal mark, matching the reference print.
    for (points, thickness) in strokes {
        let smooth = smooth_stroke(points, 2);
        for pair in smooth.windows(2) {
            canvas.line(
                pair[0].0,
                pair[0].1,
                pair[1].0,
                pair[1].1,
                thickness + 2,
                halo,
            );
        }
    }
    for (points, thickness) in strokes {
        let smooth = smooth_stroke(points, 2);
        for pair in smooth.windows(2) {
            canvas.line(
                pair[0].0, pair[0].1, pair[1].0, pair[1].1, *thickness, color,
            );
        }
    }
}

/// Chaikin corner-cutting subdivision: turns a short measured polyline into
/// a smooth stroke without embedding any bitmap art.
fn smooth_stroke(points: &[(usize, usize)], iterations: usize) -> Vec<(usize, usize)> {
    let mut pts = points.to_vec();
    for _ in 0..iterations {
        if pts.len() < 3 {
            break;
        }
        let mut next = Vec::with_capacity(pts.len() * 2);
        next.push(pts[0]);
        for pair in pts.windows(2) {
            next.push((
                (3 * pair[0].0 + pair[1].0) / 4,
                (3 * pair[0].1 + pair[1].1) / 4,
            ));
            next.push((
                (pair[0].0 + 3 * pair[1].0) / 4,
                (pair[0].1 + 3 * pair[1].1) / 4,
            ));
        }
        next.push(*pts.last().unwrap());
        pts = next;
    }
    pts
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lower_case(canvas);
    draw_upper_lid(canvas);
    draw_hinge(canvas);
    draw_media_bar(canvas);
    draw_speaker(canvas);

    // ON/OFF switch and the small oval pink-centred power button
    // (measured ON/OFF x=335..366, y=729..760; oval x=398..461, y=721..758).
    canvas.text_centered("ON/", 350, 736, SZ_TEXT, 0x1A3298);
    canvas.text_centered("OFF", 350, 756, SZ_TEXT, 0x1A3298);
    canvas.ellipse(430, 740, 32, 19, 0x2E3134);
    canvas.ellipse(430, 740, 28, 16, 0xF2F2F3);
    canvas.ellipse(430, 742, 26, 12, 0xF2CFC4);
    canvas.ellipse(430, 741, 23, 10, 0xF8E2DA);
    canvas.ellipse(430, 739, 18, 7, 0xFCEBE5);

    draw_lcd_and_branding(canvas, screen);

    // Soft horizontal groove shadow measured above the hotkey row (y=804..812).
    canvas.fill_profile(
        804,
        812,
        |_| Some((340, 1000)),
        |y| {
            let v = interp(&[(804, 205), (808, 192), (812, 162)], y) as u32;
            (v << 16) | (v << 8) | v
        },
    );

    draw_keys(canvas, MachineModel::Pc1000, layout);

    draw_aux_button(
        canvas,
        Rect::centered(385, 934, 70, 39),
        0xFCC040,
        0xFFFFFF,
        "发音",
        SZ_TEXT,
    );
    draw_aux_button(
        canvas,
        Rect::centered(479, 934, 70, 39),
        0xFCC040,
        0xFFFFFF,
        "报时",
        SZ_TEXT,
    );

    // Bottom black badge (measured x=495..590, y=1336..1367) with a soft
    // contact shadow below it.
    canvas.rounded_rect(Rect::centered(543, 1378, 100, 20), 6, 0x9A9B9D);
    canvas.rounded_rect(Rect::centered(543, 1351, 96, 32), 6, 0x17191B);
    canvas.rounded_rect(Rect::centered(543, 1351, 60, 14), 4, 0x3A3D40);
}
