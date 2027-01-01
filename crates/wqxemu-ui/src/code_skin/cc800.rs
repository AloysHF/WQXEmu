//! CC800 code-drawn device skin.
//!
//! Geometry and colours below were measured from the reference photo on the
//! 1086x1448 skin canvas: an arched lid with a dark rim and a segmented right
//! flange, a recessed LCD with a lens ruler and F-key pills, a three-barrel
//! hinge, and a silver-bevelled deck whose keycaps are rounded cups (wide
//! dome top, tapered bottom) with tilted yellow number ovals.

use wqxemu_core::{KeyDef, MachineModel};

use super::{ink_bottom, ink_top, mix, Canvas, Rect};

// Lid palette.
const LID_EDGE: u32 = 0x0E1014;
const LID_RIM: u32 = 0x34383E;
const LID_RIM_LIGHT: u32 = 0x60646A;
const LID_RIM_BLACK: u32 = 0x06080A;
const LID_RIM_SHADOW: u32 = 0x8A8C8E;
const LID_RIM_HIGHLIGHT: u32 = 0xFAFAFA;
const LID_PANEL_LEFT: u32 = 0xCCCDD0;
const LID_PANEL_RIGHT: u32 = 0xDCDCDE;
const RECESS: u32 = 0xB6B4B2;
const RECESS_DARK: u32 = 0x989694;
const RECESS_LIGHT: u32 = 0xEEEEEC;
const LCD_GLASS: u32 = 0x76A066;
const LCD_SHADOW: u32 = 0x1E2A18;
const LCD_BORDER: u32 = 0x1A2A1E;
const LENS: u32 = 0xE6E6E4;
const TRIM: u32 = 0x3A3E42;

// Deck palette.
const DECK_SILVER: u32 = 0xD8D8D8;

// Key palette.
const KEY_OUTLINE: u32 = 0x0A0C10;
const KEY_HALO: u32 = 0xF2F2F2;
const KEY_SHADOW: u32 = 0xBABABA;
const KEY_FACE_TOP: u32 = 0x5C646E;
const KEY_FACE_BOTTOM: u32 = 0x3E444C;
const TEAL_TOP: u32 = 0x20BCA0;
const TEAL_BOTTOM: u32 = 0x0E8A74;
const YELLOW_TOP: u32 = 0xF2D896;
const YELLOW_BOTTOM: u32 = 0xE2BE6C;
const PINK_TOP: u32 = 0xF08EB6;
const PINK_BOTTOM: u32 = 0xD8709C;

// Ink colours.
const WHITE_INK: u32 = 0xE4E6E8;
const SUB_INK: u32 = 0xC6C8CA;
const YELLOW_INK: u32 = 0xE0DC9C;
const PINK_INK: u32 = 0xE287B0;
const RED_INK: u32 = 0xA82C3C;
const BLACK_INK: u32 = 0x141618;
const NAVY_INK: u32 = 0x1E3480;

/// Measured silhouette of the CC800 chassis, used to interpolate the
/// exact row spans for the arched lid and lower deck.
const CHASSIS_SPAN: &[(u16, u16, u16)] = &[
    (32, 339, 717),
    (34, 247, 838),
    (36, 171, 926),
    (38, 117, 990),
    (40, 91, 1002),
    (42, 83, 1009),
    (44, 77, 1014),
    (46, 73, 1018),
    (48, 69, 1021),
    (50, 65, 1025),
    (52, 62, 1028),
    (54, 59, 1030),
    (56, 56, 1033),
    (58, 54, 1035),
    (60, 52, 1037),
    (62, 50, 1039),
    (64, 48, 1041),
    (66, 46, 1043),
    (68, 44, 1045),
    (70, 43, 1046),
    (72, 41, 1048),
    (74, 39, 1049),
    (76, 38, 1050),
    (78, 37, 1051),
    (80, 36, 1053),
    (82, 35, 1054),
    (84, 34, 1055),
    (86, 33, 1055),
    (88, 32, 1056),
    (90, 31, 1057),
    (92, 30, 1057),
    (94, 30, 1058),
    (96, 29, 1059),
    (98, 28, 1059),
    (100, 28, 1060),
    (104, 27, 1061),
    (108, 26, 1061),
    (112, 25, 1062),
    (120, 25, 1062),
    (150, 25, 1062),
    (300, 25, 1063),
    (450, 25, 1063),
    (500, 24, 1062),
    (640, 24, 1061),
    (650, 24, 1061),
    (660, 25, 1061),
    (665, 26, 1060),
    (670, 28, 1058),
    (675, 32, 1054),
    (680, 38, 1049),
    (685, 45, 1042),
    (690, 54, 1032),
    (696, 54, 1032),
    (700, 51, 1034),
    (705, 45, 1040),
    (710, 39, 1046),
    (715, 36, 1050),
    (720, 32, 1053),
    (725, 30, 1055),
    (730, 28, 1057),
    (735, 27, 1059),
    (740, 26, 1059),
    (745, 25, 1060),
    (1000, 24, 1061),
    (1200, 23, 1061),
    (1310, 23, 1061),
    (1320, 23, 1061),
    (1322, 24, 1060),
    (1324, 24, 1060),
    (1326, 25, 1059),
    (1328, 25, 1059),
    (1330, 26, 1058),
    (1332, 26, 1057),
    (1334, 27, 1057),
    (1336, 28, 1056),
    (1338, 29, 1055),
    (1340, 30, 1054),
    (1342, 31, 1053),
    (1344, 32, 1052),
    (1345, 33, 1051),
    (1346, 33, 1051),
    (1347, 34, 1050),
    (1348, 34, 1049),
    (1349, 35, 1048),
    (1350, 36, 1047),
    (1351, 37, 1047),
    (1352, 38, 1046),
    (1353, 39, 1045),
    (1354, 40, 1044),
    (1355, 41, 1043),
    (1356, 42, 1042),
    (1357, 43, 1041),
    (1358, 44, 1039),
    (1359, 45, 1038),
    (1360, 46, 1037),
    (1361, 48, 1036),
    (1362, 49, 1034),
    (1363, 50, 1033),
    (1364, 52, 1032),
    (1365, 53, 1030),
    (1366, 55, 1028),
    (1367, 57, 1026),
    (1368, 59, 1023),
    (1369, 62, 1021),
    (1370, 65, 1017),
    (1371, 68, 1013),
    (1372, 72, 1007),
    (1373, 81, 983),
    (1374, 108, 951),
    (1375, 145, 917),
    (1376, 194, 870),
    (1377, 230, 827),
    (1378, 292, 767),
    (1379, 346, 719),
    (1380, 412, 655),
];

const CHASSIS_TOP: usize = 32;
const CHASSIS_BOTTOM: usize = 1381;
/// Last lit row of the lid for a column: the lid reaches further down over
/// the centre section than over the side barrels.
fn lid_bottom(x: usize) -> usize {
    if x < 228 {
        655
    } else if x < 250 {
        655 + (x - 228) * 16 / 22
    } else if x < 820 {
        671
    } else if x < 850 {
        671 - (x - 820) * 16 / 30
    } else {
        655
    }
}

/// First row of the deck for a column: the top edge is cut lower where it
/// runs under the hinge barrels.
fn deck_top(x: usize) -> usize {
    if (240..392).contains(&x) || (696..850).contains(&x) {
        696
    } else if (392..684).contains(&x) {
        714
    } else {
        721
    }
}

fn chassis_span(y: usize) -> Option<(usize, usize)> {
    if !(CHASSIS_TOP..CHASSIS_BOTTOM).contains(&y) {
        return None;
    }
    for pair in CHASSIS_SPAN.windows(2) {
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

/// Distance from a column to the nearest chassis edge.
fn horizontal_distance(x: usize, left: usize, right: usize) -> usize {
    (x - left).min(right.saturating_sub(x + 1))
}

/// Scale every channel of `color` by `factor / 255`, clamping at white.
fn scale(color: u32, factor: u32) -> u32 {
    let channel = |shift: u32| ((((color >> shift) & 0xFF) * factor) / 255).min(0xFF);
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn draw_lid(canvas: &mut Canvas) {
    // Top edge of the arch for every column, derived from the silhouette.
    let mut top_edge = [672usize; 1086];
    for y in CHASSIS_TOP..130 {
        if let Some((left, right)) = chassis_span(y) {
            for edge in &mut top_edge[left..right] {
                if *edge == 672 {
                    *edge = y;
                }
            }
        }
    }
    canvas.fill_profile(CHASSIS_TOP, 673, chassis_span, |_| LID_RIM);
    // Rim bands and silver panel: distance to the outline picks the band.
    // The lid ends at the hinge with a thin dark edge, not a full rim.
    for y in CHASSIS_TOP..673 {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        for (x, &edge) in top_edge.iter().enumerate().take(right).skip(left) {
            let bottom = lid_bottom(x);
            // The lid rim keeps going down into the bottom corners at the
            // far left and right; elsewhere the lid stops at its bottom edge.
            let corner = bottom == 655 && horizontal_distance(x, left, right) < 28;
            if !corner && y > bottom + 2 {
                continue;
            }
            let horizontal = (x - left).min(right - x);
            let from_top = y.saturating_sub(edge);
            let side_distance = horizontal.min(from_top);
            let mut color = if side_distance < 2 {
                LID_EDGE
            } else if side_distance < 18 {
                if from_top == 4 || from_top == 5 {
                    LID_RIM_LIGHT
                } else {
                    LID_RIM
                }
            } else if side_distance < 24 {
                LID_RIM_BLACK
            } else if side_distance < 26 {
                if from_top < 30 {
                    LID_RIM_SHADOW
                } else {
                    LID_RIM_HIGHLIGHT
                }
            } else {
                // Panel: lighter towards the right, slightly darker towards
                // the lower right corner, as lit in the reference.
                let t = (x.saturating_sub(24) * 255 / 1040) as u32;
                let mut panel = mix(LID_PANEL_LEFT, LID_PANEL_RIGHT, 255 - t, t);
                if x > 543 {
                    let w = ((y - CHASSIS_TOP) * 170 / (672 - CHASSIS_TOP)) as u32
                        * ((x - 543) * 255 / 519) as u32
                        / 255;
                    panel = mix(panel, 0xD0D0D2, 255 - w, w);
                }
                panel
            };
            // Bottom edge: a shaded bevel row, then the black edge line.
            let below = y as i64 - bottom as i64;
            if !corner {
                if below >= 1 {
                    color = LID_RIM_BLACK;
                } else if below == 0 && bottom == 671 {
                    color = mix(color, 0x707070, 255 - 128, 128);
                } else if below == -1 && bottom == 671 {
                    color = mix(color, 0x8C8C8C, 255 - 200, 200);
                }
            }
            canvas.set_pixel(x, y, color);
        }
    }
    // Right flange: the bright inner line is interrupted by a raised segment
    // and the rim carries two thin transverse grooves.
    for y in 100..660 {
        let Some((_, right)) = chassis_span(y) else {
            continue;
        };
        let inner = right - 26;
        if (215..335).contains(&y) {
            for x in inner..inner + 3 {
                canvas.set_pixel(x, y, 0x101418);
            }
            for x in right - 8..right - 2 {
                canvas.set_pixel(x, y, 0x34383E);
            }
        } else {
            for x in inner..inner + 2 {
                canvas.set_pixel(x, y, 0xF6F6F6);
            }
        }
        if (338..342).contains(&y) || (418..422).contains(&y) {
            for x in inner + 2..right - 1 {
                canvas.set_pixel(x, y, 0x707478);
            }
        }
    }
    // Latch block at the apex: dark cap extending the rim downwards.
    canvas.rounded_rect(
        Rect {
            x: 505,
            y: 31,
            width: 70,
            height: 40,
        },
        6,
        LID_RIM,
    );
    canvas.rounded_rect(
        Rect {
            x: 509,
            y: 47,
            width: 62,
            height: 23,
        },
        5,
        0x080A0C,
    );
    for x in 511..569 {
        canvas.set_pixel(x, 43, LID_RIM_LIGHT);
        canvas.set_pixel(x, 44, 0x54585E);
    }
}

fn draw_lcd(canvas: &mut Canvas, screen: Rect) {
    // Recessed surround: rounded top corners, shallow arc along the bottom.
    canvas.fill_profile(
        76,
        473,
        |y| {
            if y < 98 {
                let d = 98usize.saturating_sub(y);
                let inset = 20 - (20usize * 20).saturating_sub(d * d).isqrt();
                Some((84 + inset, 931 - inset))
            } else if y < 453 {
                Some((84, 931))
            } else {
                let half = (424.0 * ((472 - y) as f64 / 19.0).sqrt()).round() as usize;
                let centre = 508usize;
                Some((
                    centre.saturating_sub(half).max(84),
                    (centre + half).min(931),
                ))
            }
        },
        |y| {
            let t = ((y - 76) * 255 / 397) as u32;
            mix(RECESS, 0xB2B0AE, 255 - t, t)
        },
    );
    // Dark inner line and bright outer lip of the recess.
    for (x0, y0, x1, y1) in [(85, 81, 930, 81), (85, 81, 85, 452), (930, 81, 930, 452)] {
        canvas.line(x0, y0, x1, y1, 1, RECESS_DARK);
    }
    canvas.line(83, 78, 932, 78, 2, RECESS_LIGHT);
    canvas.line(83, 78, 83, 455, 2, RECESS_LIGHT);
    canvas.line(932, 78, 932, 455, 2, RECESS_LIGHT);

    // Glass with a dark border and a soft inner shadow (deepest at the top
    // and left edges, where the photo shows the strongest falloff).
    canvas.rounded_rect(
        Rect {
            x: screen.x - 3,
            y: screen.y - 3,
            width: screen.width + 6,
            height: screen.height + 6,
        },
        7,
        LCD_BORDER,
    );
    canvas.rounded_rect(screen, 5, LCD_GLASS);
    let (left, top) = (screen.x, screen.y);
    let (right, bottom) = (screen.x + screen.width, screen.y + screen.height);
    for y in top..bottom {
        for x in left..right {
            let fl = ((x - left) as f64 / 24.0).min(1.0);
            let ft = ((y - top) as f64 / 24.0).min(1.0);
            let fr = ((right - 1 - x) as f64 / 8.0).min(1.0);
            let fb = ((bottom - 1 - y) as f64 / 8.0).min(1.0);
            let shadow = (1.0 - fl).powi(2) * 0.47
                + (1.0 - ft).powi(2) * 0.76
                + (1.0 - fr) * 0.35
                + (1.0 - fb) * 0.35;
            let weight = (shadow.min(1.0) * 255.0) as u32;
            if weight > 0 {
                let current = canvas.get_pixel(x, y);
                canvas.set_pixel(x, y, mix(current, LCD_SHADOW, 255 - weight, weight));
            }
        }
    }

    // Lens ruler: a bright almond with the 1-9 digits printed on it, a
    // bracket line rising to the F1 pill and a short stub on the left.
    for x in 115..=811 {
        let t = ((x - 115) as f64 / 696.0).min(1.0);
        let half = (t * (1.0 - t)).sqrt() * 8.0;
        for dy in -(half as isize)..=(half as isize) {
            canvas.set_pixel(x, (413 + dy) as usize, LENS);
        }
    }
    canvas.rounded_rect(
        Rect {
            x: 810,
            y: 112,
            width: 3,
            height: 303,
        },
        1,
        0xF6F6F4,
    );
    canvas.rounded_rect(
        Rect {
            x: 114,
            y: 414,
            width: 3,
            height: 21,
        },
        1,
        0xF6F6F4,
    );
    // Bright lip along the arc at the bottom of the recess.
    for x in 90..=925 {
        let t = (x as f64 - 508.0) / 424.0;
        let y = 472.0 - 19.0 * t * t + 2.0;
        canvas.set_pixel(x, y.round() as usize, 0xF0F0EE);
        canvas.set_pixel(x, y.round() as usize + 1, 0xD8D8D6);
    }
    for (index, x) in [250, 304, 353, 403, 454, 506, 557, 610, 666]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered_bold(&(index + 1).to_string(), x, 411, 24, BLACK_INK);
    }

    // F1-F4 triangle markers and white function pills on the right.
    for (index, (y, label)) in [(117, "报文"), (172, "变化"), (226, "事件"), (281, "闹钟")]
        .into_iter()
        .enumerate()
    {
        canvas.triangle(719, y, 8, (1, 0), 0x10242E);
        canvas.text_centered_bold(&format!("F{}", index + 1), 746, y, 24, 0x10242E);
        canvas.rounded_rect(Rect::centered(817, y, 99, 32), 15, 0xD0D2D4);
        canvas.rounded_rect(Rect::centered(817, y, 97, 30), 14, 0xFBFBFC);
        text_heavy(canvas, label, 817, y, 24, NAVY_INK);
    }
}

/// Extra-heavy text: three passes one pixel apart, for the bold silk-screen.
fn text_heavy(canvas: &mut Canvas, text: &str, cx: usize, cy: usize, size: u8, color: u32) {
    canvas.text_centered(text, cx - 1, cy, size, color);
    canvas.text_centered_bold(text, cx, cy, size, color);
}

fn draw_brand(canvas: &mut Canvas) {
    // Speaker grille: 3 rows x 9 columns of drilled holes with bright rims.
    for row in 0..3 {
        for column in 0..9 {
            let (x, y) = (137 + column * 264 / 10, 535 + row * 15);
            canvas.circle(x, y, 5, 0xE8E8E8);
            canvas.circle(x, y, 3, 0x1E2226);
        }
    }
    // Decorative rounded L-rules on the left and right of the branding.
    for y in 585..=645 {
        canvas.set_pixel(156, y, TRIM);
        canvas.set_pixel(157, y, TRIM);
    }
    for x in 160..=262 {
        canvas.set_pixel(x, 578, TRIM);
        canvas.set_pixel(x, 579, TRIM);
    }
    canvas.line(156, 584, 160, 579, 2, TRIM);
    for x in 470..=742 {
        canvas.set_pixel(x, 578, TRIM);
        canvas.set_pixel(x, 579, TRIM);
    }
    for x in 770..=960 {
        canvas.set_pixel(x, 578, TRIM);
        canvas.set_pixel(x, 579, TRIM);
    }
    for y in 480..=579 {
        canvas.set_pixel(962, y, TRIM);
        canvas.set_pixel(963, y, TRIM);
    }
    canvas.line(960, 578, 963, 574, 2, TRIM);

    // Twin swept wings around the wordmark.
    for stroke in [
        &[(626, 554), (583, 529), (581, 524), (587, 523), (643, 547)][..],
        &[
            (613, 535),
            (594, 521),
            (594, 517),
            (604, 518),
            (655, 530),
            (691, 546),
        ],
        &[(743, 574), (787, 601), (790, 607), (782, 606), (744, 592)],
        &[(738, 587), (777, 608), (778, 613), (769, 614), (734, 605)],
    ] {
        for pair in stroke.windows(2) {
            canvas.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 3, TRIM);
        }
    }
    for (i, ch) in "GOLDEN GLOBAL VIEW".chars().enumerate() {
        canvas.text_centered_bold(&ch.to_string(), 612 + i * 8, 566, 14, NAVY_INK);
    }

    canvas.text_centered("www.ggv.com.cn", 636, 598, 24, 0x181818);
    canvas.text_centered("文曲星", 843, 535, 58, 0x50545A);
    canvas.text_centered("文曲星", 844, 535, 58, 0x50545A);
    canvas.text_centered("®", 930, 508, 14, 0x4A4E52);
    canvas.text_centered_italic("CC800", 868, 597, 36, 0x0A0C10);
    canvas.text_centered_italic("CC800", 869, 597, 36, 0x0A0C10);
}

/// Hinge: dark knobs at both ends, two thick silver side barrels with a
/// rounded inner end, a slimmer flat-ended central barrel, and the black
/// grooves between them. Geometry and shading follow the measured reference.
fn draw_hinge(canvas: &mut Canvas) {
    // Cavity between the lid's bottom edge and the deck's top edge.
    for y in 656..721usize {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        for x in left..right {
            let bottom = lid_bottom(x);
            let top = deck_top(x);
            if y <= bottom + 2 || y >= top {
                continue;
            }
            let color = if (240..392).contains(&x) || (696..850).contains(&x) {
                // Open groove: black, with a thin reflected highlight under
                // the lid edge and a soft transition onto the deck.
                match y - bottom {
                    7 => 0x969696,
                    23 => 0x5F5F5F,
                    24 => 0xB4B4B4,
                    _ => 0x0A0C0E,
                }
            } else if y == bottom + 3 {
                0x0A0C0E
            } else {
                0x1C1C1C
            };
            canvas.set_pixel(x, y, color);
        }
    }
    // Lid rim passing down into the bottom corners beside the knobs, and the
    // thin bevel line along the lid's bottom edge above the side barrels.
    for y in 664..694usize {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        for x in left + 4..54 {
            canvas.set_pixel(x, y, LID_RIM_BLACK);
        }
        for x in 1032..right.saturating_sub(10) {
            canvas.set_pixel(x, y, LID_RIM_BLACK);
        }
    }
    for x in 52..=232 {
        canvas.set_pixel(x, 652, 0x8C8C8C);
    }
    for x in 854..=1034 {
        canvas.set_pixel(x, 652, 0x8C8C8C);
    }
    // Silver deck bevel showing between the knobs and the chassis edge.
    for y in 694..721usize {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        let strip = |x: usize| -> u32 {
            if y < 706 {
                0x2A2A2A
            } else if !(46..1040).contains(&x) {
                0xDCDCDC
            } else {
                0x9C9C9C
            }
        };
        for x in left..54 {
            canvas.set_pixel(x, y, strip(x));
        }
        for x in 1032..right {
            canvas.set_pixel(
                x,
                y,
                if y < 700 && x < 1042 {
                    0x2A2A2A
                } else {
                    strip(x)
                },
            );
        }
    }
    for center in [95, 989] {
        super::barrel(
            canvas,
            Rect::centered(center, 692, 82, 52),
            16,
            0x0E1117,
            0x505862,
        );
    }
    for center in [188, 897] {
        super::barrel(
            canvas,
            Rect::centered(center, 694, 108, 52),
            21,
            0x5C5654,
            0xFFFFFF,
        );
    }
    // Central barrel: slimmer, flat ends framed in black.
    const CENTRE_STOPS: &[(usize, u32)] = &[
        (676, 0x636363),
        (677, 0xA5A5A5),
        (678, 0xD2D2D2),
        (680, 0xECECEC),
        (682, 0xF9F9F9),
        (686, 0xFCFCFC),
        (688, 0xF7F7F7),
        (690, 0xE3E3E3),
        (692, 0xCCCCCC),
        (694, 0xB1B1B1),
        (696, 0x939393),
        (698, 0x818181),
        (700, 0x717171),
        (702, 0x6F6F6F),
        (704, 0x747474),
        (706, 0x7C7C7C),
        (708, 0x7A7A7A),
        (709, 0x555555),
        (710, 0x303030),
        (712, 0x101010),
        (713, 0x646464),
    ];
    for y in 676..714usize {
        let color = profile(CENTRE_STOPS, y);
        for x in 402..=683 {
            canvas.set_pixel(x, y, color);
        }
    }
    // Black frames at the ends of the central barrel.
    for y in 674..714usize {
        for x in 391..=402 {
            canvas.set_pixel(x, y, 0x0C0E10);
        }
        for x in 684..=695 {
            canvas.set_pixel(x, y, 0x0C0E10);
        }
    }
}

/// Linear interpolation along (row, color) stops.
fn profile(stops: &[(usize, u32)], y: usize) -> u32 {
    if y <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        if y >= pair[0].0 && y <= pair[1].0 {
            let t = ((y - pair[0].0) * 255 / (pair[1].0 - pair[0].0).max(1)) as u32;
            return mix(pair[0].1, pair[1].1, 255 - t, t);
        }
    }
    stops[stops.len() - 1].1
}
/// First row of the deck region covered by the distance map.
const DECK_MAP_TOP: usize = 690;

/// Chamfer distance (in 1/3 px) from every deck pixel to the chassis outline,
/// together with the "bottom-ness" of the nearest outline point (0 = side
/// edge, 255 = bottom edge) so the bevel can blend between the two profiles.
fn deck_distance() -> (Vec<u16>, Vec<u8>) {
    const W: usize = 1086;
    const INF: u16 = u16::MAX;
    let rows = CHASSIS_BOTTOM + 1 - DECK_MAP_TOP;
    let mut dist = vec![INF; W * rows];
    let mut bottom = vec![0u8; W * rows];
    // Outline orientation per row, from the silhouette slope.
    let bottomness = |y: usize| -> (u8, u8) {
        let span = |yy: usize| chassis_span(yy).unwrap_or((0, 0));
        let above = span(y.saturating_sub(1));
        let below = span((y + 1).min(CHASSIS_BOTTOM));
        let slope = |d: i64| (d.unsigned_abs() * 255 / (d.unsigned_abs() + 2)) as u8;
        (
            slope(above.0 as i64 - below.0 as i64),
            slope(below.1 as i64 - above.1 as i64),
        )
    };
    let above = |y: usize| chassis_span(y).unwrap_or((0, 0));
    for y in DECK_MAP_TOP..=CHASSIS_BOTTOM {
        let span = chassis_span(y);
        let (lb, rb) = bottomness(y);
        let (la, ra) = above(y.saturating_sub(1));
        for x in 0..W {
            let outside = match span {
                None => true,
                Some((l, r)) => x < l || x >= r,
            };
            if !outside {
                continue;
            }
            let i = (y - DECK_MAP_TOP) * W + x;
            dist[i] = 0;
            // Pixels tucked under the shrinking bottom arc belong to the
            // bottom edge; the rest sit beside the side edges.
            let under_arc = y > 0 && (x >= ra || x < la);
            bottom[i] = if y == CHASSIS_BOTTOM || under_arc {
                255
            } else if x < 543 {
                lb
            } else {
                rb
            };
        }
    }
    // Forward and backward relaxation with 3-4 chamfer costs.
    let relax = |dist: &mut [u16],
                 bottom: &mut [u8],
                 y: usize,
                 x: usize,
                 from: (usize, usize),
                 cost: u16| {
        let w = W;
        let i = y * w + x;
        let j = from.0 * w + from.1;
        let candidate = dist[j].saturating_add(cost);
        if candidate < dist[i] {
            dist[i] = candidate;
            bottom[i] = bottom[j];
        }
    };
    let last = rows - 1;
    for y in 0..rows {
        for x in 0..W {
            if dist[y * W + x] == 0 {
                continue;
            }
            if y > 0 {
                if x > 0 {
                    relax(&mut dist, &mut bottom, y, x, (y - 1, x - 1), 4);
                }
                relax(&mut dist, &mut bottom, y, x, (y - 1, x), 3);
                if x + 1 < W {
                    relax(&mut dist, &mut bottom, y, x, (y - 1, x + 1), 4);
                }
            }
            if x > 0 {
                relax(&mut dist, &mut bottom, y, x, (y, x - 1), 3);
            }
        }
    }
    for y in (0..rows).rev() {
        for x in (0..W).rev() {
            if dist[y * W + x] == 0 {
                continue;
            }
            if y < last {
                if x > 0 {
                    relax(&mut dist, &mut bottom, y, x, (y + 1, x - 1), 4);
                }
                relax(&mut dist, &mut bottom, y, x, (y + 1, x), 3);
                if x + 1 < W {
                    relax(&mut dist, &mut bottom, y, x, (y + 1, x + 1), 4);
                }
            }
            if x + 1 < W {
                relax(&mut dist, &mut bottom, y, x, (y, x + 1), 3);
            }
        }
    }
    (dist, bottom)
}

/// Luminance of the silver side bevel by distance (px) from the outline.
/// Returns `None` inside the bevel. The groove shadow fades towards the
/// bottom of the deck; the right side is one pixel wider and darker.
fn side_bevel(d: usize, y: usize, right: bool) -> Option<u32> {
    let t = ((y.saturating_sub(760) * 255 / 440).min(255)) as u32;
    let d = d + right as usize;
    let lum = match d {
        0..=1 => [205, 107][d],
        2..=6 => [131, 145, 159, 180, 207][d - 2],
        7..=15 => [220, 222, 218, 216, 216, 216, 214, 213, 213][d - 7],
        16..=17 => [224, 254][d - 16],
        18 => 217,
        19..=24 => {
            let groove = mix(0x78, 0xB8, 255 - t, t);
            return Some(if right { scale(groove, 215) } else { groove });
        }
        25 => mix(0xAD, 0xD7, 255 - t, t),
        26 => mix(0xE0, 0xB9, 255 - t, t),
        27 => mix(0x9E, 0xC5, 255 - t, t),
        _ => return None,
    };
    Some(if right && (2..=15).contains(&d) {
        scale(lum, 235)
    } else {
        lum
    })
}

/// Luminance of the silver bottom bevel by distance (px) from the outline.
fn bottom_bevel(d: usize) -> Option<u32> {
    let lum = match d {
        0..=7 => [99, 85, 106, 111, 119, 123, 112, 121][d],
        8..=11 => [136, 160, 171, 192][d - 8],
        12..=13 => [203, 201][d - 12],
        14..=16 => [225, 250, 255][d - 14],
        17..=21 => [231, 212, 212, 217, 204][d - 17],
        22..=23 => [232, 242][d - 22],
        24 => 198,
        _ => return None,
    };
    Some(lum)
}

fn gray(lum: u32) -> u32 {
    (lum << 16) | (lum << 8) | lum
}

/// Panel between the bevel and the keys: flat above the keyboard, then a
/// gentle vertical gradient, slightly darker near the side grooves.
fn panel_color(y: usize, d: usize) -> u32 {
    let base = if y < 742 {
        0xD9
    } else if y <= 1000 {
        0xD4
    } else if y <= 1100 {
        mix(0xD4D4D4, 0xC7C7C7, (1100 - y) as u32, (y - 1000) as u32) & 0xFF
    } else {
        mix(
            0xC7C7C7,
            0xBEBEBE,
            1340usize.saturating_sub(y) as u32,
            (y - 1100).min(240) as u32,
        ) & 0xFF
    };
    let inward = (d.saturating_sub(28)).min(102) as u32;
    let fade = if y < 1150 {
        255
    } else if y >= 1290 {
        0
    } else {
        ((1290 - y) * 255 / 140) as u32
    };
    gray(base - 8 * (102 - inward) / 102 * fade / 255)
}

fn draw_deck_body(canvas: &mut Canvas) {
    // Silver body following the silhouette; the top edge follows the hinge
    // cut-out and carries a bright lip.
    canvas.fill_profile(DECK_MAP_TOP, CHASSIS_BOTTOM, chassis_span, |_| DECK_SILVER);
    let (dist, bottom) = deck_distance();
    for y in 696..CHASSIS_BOTTOM {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        for x in left..right {
            let i = (y - DECK_MAP_TOP) * 1086 + x;
            let d = (dist[i] / 3) as usize;
            let from_top = (y as i64 - deck_top(x) as i64).max(0) as usize;
            let color = if from_top <= 3 && d >= 20 {
                // Lit lip along the top edge.
                match (from_top, deck_top(x)) {
                    (0, 696) | (0, 714) => 0xFCFCFC,
                    (1, 696) | (1, 714) => 0xF1F1F1,
                    (2, 696) => 0xE5E5E5,
                    (2, 714) => 0xE2E2E2,
                    (3, _) => 0xD6D6D6,
                    (0, _) => 0xE4E4E4,
                    (1, _) => 0xE0E0E0,
                    _ => 0xDBDBDB,
                }
            } else {
                let w = bottom[i] as u32;
                let side = side_bevel(d, y, x >= 543);
                let foot = bottom_bevel(d);
                let inner = if y < 742 {
                    gray(0xD9)
                } else {
                    panel_color(y, d)
                };
                match (side, foot) {
                    (Some(s), Some(f)) => gray(mix(s, f, 255 - w, w)),
                    (Some(s), None) if w < 200 => gray(s),
                    (None, Some(f)) if w >= 55 => gray(f),
                    _ => inner,
                }
            };
            canvas.set_pixel(x, y, color);
        }
    }
    // Top groove, curving down at both ends into the side grooves, and the
    // panel's shaded ramp below it.
    let groove_start = |y: usize| match y {
        733 => 68,
        734 => 65,
        735 => 62,
        736 => 59,
        737 => 56,
        738 => 54,
        739 => 50,
        740 => 44,
        741 => 38,
        _ => 30,
    };
    for y in 733..760usize {
        let Some((left, right)) = chassis_span(y) else {
            continue;
        };
        let color = match y {
            733 => 0xBEBEBE,
            734 => 0x777777,
            735..=739 => 0x404040,
            740 => 0x727272,
            741 => 0x5D5D5D,
            742 => 0x767676,
            743 => 0xA1A1A1,
            744 => 0xADADAD,
            745 => 0xB4B4B4,
            746 => 0xB9B9B9,
            747 => 0xBCBCBC,
            748 => 0xC3C3C3,
            749 => 0xC4C4C4,
            750 => 0xC8C8C8,
            _ => gray(mix(0xC8C8C8, 0xD9D9D9, (759 - y) as u32, (y - 750) as u32) & 0xFF),
        };
        let start = if y < 743 { groove_start(y) } else { left + 27 };
        let end = if y < 743 {
            1088 - groove_start(y)
        } else {
            right - 27
        };
        for x in start..end.min(right - 4) {
            canvas.set_pixel(x, y, gray(color));
        }
    }
    // Bottom centre latch slot with its lit lower lip.
    for y in 1332..=1364usize {
        for x in 507..579 {
            canvas.set_pixel(x, y, 0x0A0C0E);
        }
    }
    for x in 507..579 {
        canvas.set_pixel(x, 1331, 0x404040);
        canvas.set_pixel(x, 1365, 0x404040);
    }
    for y in 1347..=1350usize {
        for x in 522..=580 {
            canvas.set_pixel(x, y, 0x505050);
        }
    }
    for y in 1332..=1364usize {
        canvas.set_pixel(579, y, 0xD0D0D0);
        canvas.set_pixel(580, y, 0xE0E0E0);
        canvas.set_pixel(505, y, 0xC8C8C8);
        canvas.set_pixel(506, y, 0x808080);
    }
}

/// Teal hotkey pills with a black outline, their silver groove and the
/// category captions printed above them.
fn draw_hotkeys(canvas: &mut Canvas) {
    const CENTRES: [usize; 6] = [204, 338, 472, 609, 746, 882];
    const LABELS: [&str; 6] = ["英汉", "名片", "计算", "提醒", "资料", "时间"];
    const CATEGORIES: [&str; 6] = ["汉英", "记事", "换算", "测验", "游戏", "其他"];
    // Groove connecting the pills and the bright lower lip of the recess.
    canvas.rounded_rect(
        Rect {
            x: 146,
            y: 807,
            width: 794,
            height: 5,
        },
        2,
        0xC0C1C3,
    );
    canvas.rounded_rect(
        Rect {
            x: 140,
            y: 836,
            width: 806,
            height: 4,
        },
        2,
        0xECECED,
    );
    for (index, cx) in CENTRES.into_iter().enumerate() {
        // Silver halo, black outline and the tapered teal face.
        draw_pill(canvas, cx, 809, 104, 50, 0xDDDCD9);
        draw_pill(canvas, cx, 809, 98, 46, 0x05080A);
        draw_pill_gradient(canvas, cx, 809, 90, 38, TEAL_TOP, TEAL_BOTTOM);
        canvas.text_centered_bold(LABELS[index], cx, 810, 24, 0xFBFCFB);
        canvas.text_centered_bold(CATEGORIES[index], cx, 769, 24, 0x101418);
    }
}

/// Rounded trapezoid: wider at the top, tapering towards the bottom.
fn draw_pill(canvas: &mut Canvas, cx: usize, cy: usize, width: usize, height: usize, color: u32) {
    for row in 0..height {
        let y = cy + row - height / 2;
        let t = row as f64 / height as f64;
        let taper = (t * 6.0).round() as usize;
        let corner =
            |d: usize| 14usize.saturating_sub((14usize * 14).saturating_sub(d * d).isqrt());
        let edge = row.min(height - 1 - row);
        let inset = taper + if edge < 14 { corner(14 - edge) } else { 0 };
        let x0 = cx + inset - width / 2;
        let x1 = cx + width / 2 - inset;
        for x in x0..=x1 {
            canvas.set_pixel(x, y, color);
        }
    }
}

fn draw_pill_gradient(
    canvas: &mut Canvas,
    cx: usize,
    cy: usize,
    width: usize,
    height: usize,
    top: u32,
    bottom: u32,
) {
    for row in 0..height {
        let t = (row * 255 / height.max(1)) as u32;
        let color = mix(top, bottom, 255 - t, t);
        let taper = ((row as f64 / height as f64) * 6.0).round() as usize;
        let corner =
            |d: usize| 14usize.saturating_sub((14usize * 14).saturating_sub(d * d).isqrt());
        let edge = row.min(height - 1 - row);
        let inset = taper + if edge < 14 { corner(14 - edge) } else { 0 };
        let y = cy + row - height / 2;
        for x in cx + inset - width / 2..=cx + width / 2 - inset {
            canvas.set_pixel(x, y, color);
        }
    }
}

/// Round function buttons: teal network, four gold F keys and pink ON/OFF,
/// each seated in a shallow oval recess.
fn draw_round_buttons(canvas: &mut Canvas) {
    for (cx, cy, top, bottom, label) in [
        (311usize, 900usize, TEAL_TOP, TEAL_BOTTOM, ""),
        (438, 901, 0xECAE0E, 0xD6960A, "F1"),
        (542, 901, 0xECAE0E, 0xD6960A, "F2"),
        (646, 901, 0xECAE0E, 0xD6960A, "F3"),
        (750, 901, 0xECAE0E, 0xD6960A, "F4"),
        (884, 898, PINK_TOP, PINK_BOTTOM, ""),
    ] {
        // Recess: darker lower crescent under a lighter oval.
        canvas.ellipse(cx, cy + 7, 50, 20, 0xC6C6C6);
        canvas.ellipse(cx, cy + 4, 50, 20, 0xE2E2E2);
        // Dark well for the power key.
        if label.is_empty() && cx == 884 {
            canvas.circle(cx, cy, 36, 0x3A3C40);
            canvas.circle(cx, cy, 33, 0x1C1E22);
        }
        canvas.circle(cx, cy, 25, 0x0A0C10);
        // Face: vertical gradient inside the ring.
        for dy in -22isize..=22 {
            let t = ((dy + 22) * 255 / 44) as u32;
            let color = mix(top, bottom, 255 - t, t);
            for dx in -22isize..=22 {
                if dx * dx + dy * dy <= 22 * 22 {
                    canvas.set_pixel(
                        (cx as isize + dx) as usize,
                        (cy as isize + dy) as usize,
                        color,
                    );
                }
            }
        }
        // Top highlight and lower shade.
        canvas.ellipse(cx, cy - 10, 12, 4, mix(top, 0xFFFFFF, 1, 1));
        if !label.is_empty() {
            canvas.text_centered_bold(label, cx, cy + 1, 28, 0xFFFFFF);
        }
    }
    // RESET hole and embossed label.
    canvas.circle(119, 904, 12, 0xE6E7E9);
    canvas.circle(119, 904, 9, 0x121418);
    canvas.text_centered("RESET", 173, 907, 24, 0x606468);
    canvas.text_centered("RESET", 172, 906, 24, 0xF8F8F8);
    // Red captions above the round buttons.
    for (cx, label) in [
        (313, "网络"),
        (439, "插入"),
        (543, "删除"),
        (647, "查找"),
        (750, "修改"),
    ] {
        canvas.text_centered_bold(label, cx, 862, 24, RED_INK);
    }
    canvas.text_centered("ON/OFF", 964, 903, 20, 0x1C1C1C);
}

// --- Keyboard -------------------------------------------------------------

const KEY_W: usize = 81;
const KEY_H: usize = 65;
/// Half-width inset of the keycap outline per row from the top edge: the top
/// is a shallow dome.
const KEY_TOP_INSET: [usize; 10] = [16, 12, 8, 5, 3, 2, 2, 1, 1, 0];
/// Inset per row counted up from the bottom edge, where the cup tapers.
const KEY_BOTTOM_INSET: [usize; 28] = [
    30, 25, 22, 18, 16, 14, 13, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 0,
];

fn key_inset(row: usize) -> usize {
    if row < KEY_TOP_INSET.len() {
        KEY_TOP_INSET[row]
    } else if row + KEY_BOTTOM_INSET.len() >= KEY_H {
        KEY_BOTTOM_INSET[KEY_H - 1 - row]
    } else {
        0
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Dark,
    Teal,
}

/// Draw one keycap: a rounded cup (wide dome top, tapered bottom) with a
/// thick black outline, a bright halo, a soft drop shadow and a dished face.
fn draw_keycap(canvas: &mut Canvas, cx: usize, cy: usize, face: Face) {
    let top = cy - KEY_H / 2;
    let half = KEY_W / 2;
    let (base_top, base_bottom) = match face {
        Face::Dark => (KEY_FACE_TOP, KEY_FACE_BOTTOM),
        Face::Teal => (TEAL_TOP, TEAL_BOTTOM),
    };
    for row in 0..KEY_H {
        let y = top + row;
        let inset = key_inset(row);
        let x0 = cx - half + inset;
        let x1 = cx + half - inset;
        let bottom = KEY_H - 1 - row;
        // Halo hugging the outline on the sides; shadow on the lower part.
        let side = if bottom < 10 { KEY_SHADOW } else { KEY_HALO };
        canvas.set_pixel(x0 - 1, y, side);
        canvas.set_pixel(x1 + 1, y, side);
        for x in x0..=x1 {
            let edge = (x - x0).min(x1 - x).min(row).min(bottom);
            let color = if edge < 5 || bottom < 7 {
                KEY_OUTLINE
            } else {
                let inner = (edge - 5) as u32;
                let shade = if inner >= 7 { 255 } else { 150 + 15 * inner };
                let base = mix(base_top, base_bottom, (KEY_H - 1 - row) as u32, row as u32);
                let lit = if inner == 1 && row < KEY_H / 2 {
                    scale(base, 300)
                } else {
                    base
                };
                scale(lit, shade)
            };
            canvas.set_pixel(x, y, color);
        }
        if row == 0 {
            for x in x0..=x1 {
                canvas.set_pixel(x, y - 1, KEY_HALO);
            }
        }
        if row + 1 == KEY_H {
            for x in x0.saturating_sub(2)..=x1 + 2 {
                canvas.set_pixel(x, y + 1, KEY_SHADOW);
                canvas.set_pixel(x, y + 2, 0xC8C8C8);
            }
        }
    }
}

/// Tilted yellow oval carrying a number legend: major axis 20px leaning
/// 17 degrees to the right of vertical, minor axis 13px.
fn draw_number_oval(canvas: &mut Canvas, cx: usize, cy: usize) {
    let (sin, cos) = 17f64.to_radians().sin_cos();
    for y in cy.saturating_sub(22)..=cy + 22 {
        for x in cx.saturating_sub(16)..=cx + 16 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - cy as f64;
            let major = dx * sin - dy * cos;
            let minor = dx * cos + dy * sin;
            if (major / 20.0).powi(2) + (minor / 13.0).powi(2) <= 1.0 {
                let t = ((dy + 20.0) * 255.0 / 40.0).clamp(0.0, 255.0) as u32;
                canvas.set_pixel(x, y, mix(YELLOW_TOP, YELLOW_BOTTOM, 255 - t, t));
            }
        }
    }
}

/// Text centred on `(cx, cy)` with each character placed on its own slot so
/// multi-character legends keep the measured pitch.
fn text_spaced(
    canvas: &mut Canvas,
    text: &str,
    (cx, cy): (usize, usize),
    size: u8,
    color: u32,
    pitch: usize,
    bold: bool,
) {
    let chars: Vec<char> = text.chars().collect();
    let count = chars.len();
    for (index, ch) in chars.iter().enumerate() {
        let glyph = ch.to_string();
        let offset = (2 * index as i32 + 1 - count as i32) * pitch as i32 / 2;
        let x = cx as i32 + offset - text_half_width(&glyph, size);
        let Some(top) = ink_top(&glyph, size) else {
            continue;
        };
        let bottom = ink_bottom(&glyph, size);
        let baseline = cy as i32 - (top + bottom) / 2;
        canvas.draw_text(&glyph, x, baseline, size, color);
        if bold {
            canvas.draw_text(&glyph, x + 1, baseline, size, color);
        }
    }
}

fn text_half_width(text: &str, size: u8) -> i32 {
    super::text_width(text, size) / 2
}

/// One keyboard key: keycap, legend and the caption printed above it.
pub(super) fn draw_key(canvas: &mut Canvas, region: Rect, def: &KeyDef) {
    let (row, column) = (def.drow, def.dcol);
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    draw_caption(canvas, cx, region.y, row, column);
    match (row, column) {
        // Letter keys with a sublabel.
        (2, 0..=3) | (2, 7..=9) | (3, 0..=3) | (3, 7..=8) | (4, 0..=3) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            let (letter, sub, ink) = match (row, column) {
                (2, 0) => ("Q", "sin", SUB_INK),
                (2, 1) => ("W", "cos", SUB_INK),
                (2, 2) => ("E", "tan", SUB_INK),
                (2, 3) => ("R", "1/x", SUB_INK),
                (2, 7) => ("I", "%", YELLOW_INK),
                (2, 8) => ("O", "÷", WHITE_INK),
                (2, 9) => ("P", "MC", YELLOW_INK),
                (3, 0) => ("A", "log", SUB_INK),
                (3, 1) => ("S", "ln", SUB_INK),
                (3, 2) => ("D", "xʸ", SUB_INK),
                (3, 3) => ("F", "√", SUB_INK),
                (3, 7) => ("K", "±", SUB_INK),
                (3, 8) => ("L", "x", YELLOW_INK),
                (4, 0) => ("Z", "(", SUB_INK),
                (4, 1) => ("X", "π", SUB_INK),
                (4, 2) => ("C", "EXP", SUB_INK),
                _ => ("V", "c", PINK_INK),
            };
            canvas.text_centered_bold(letter, cx - 15, cy - 2, 36, WHITE_INK);
            let sub_x = if sub == "EXP" { 9 } else { 13 };
            canvas.text_centered(sub, cx + sub_x, cy + 4, 20, ink);
        }
        // Number keys: letter on the left, digit in a tilted yellow oval.
        (2, 4..=6) | (3, 4..=6) | (4, 4..=6) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            let (letter, digit) = match (row, column) {
                (2, 4) => ("T", "7"),
                (2, 5) => ("Y", "8"),
                (2, 6) => ("U", "9"),
                (3, 4) => ("G", "4"),
                (3, 5) => ("H", "5"),
                (3, 6) => ("J", "6"),
                (4, 4) => ("B", "1"),
                (4, 5) => ("N", "2"),
                _ => ("M", "3"),
            };
            canvas.text_centered_bold(letter, cx - 15, cy - 2, 36, WHITE_INK);
            draw_number_oval(canvas, cx + 14, cy + 2);
            canvas.text_centered_italic(digit, cx + 14, cy + 2, 32, 0x1A1C1E);
            canvas.text_centered_italic(digit, cx + 15, cy + 2, 32, 0x1A1C1E);
        }
        // Enter key in teal with the pale-yellow "MB".
        (3, 9) => {
            draw_keycap(canvas, cx, cy, Face::Teal);
            canvas.text_centered_bold("输入", cx - 8, cy - 8, 24, 0xF4F6F6);
            canvas.text_centered("MB", cx + 16, cy + 13, 20, YELLOW_INK);
        }
        // Page and cursor keys: pink arrowheads with a small function mark.
        (4, 7) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 14, cy - 11, 7, (0, -1), PINK_TOP);
            canvas.triangle(cx - 14, cy + 2, 7, (0, -1), PINK_TOP);
            canvas.text_centered_bold("税", cx + 14, cy - 1, 24, WHITE_INK);
        }
        (4, 8) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 12, cy - 3, 10, (0, -1), PINK_TOP);
            canvas.text_centered("−", cx + 16, cy + 6, 20, WHITE_INK);
        }
        (4, 9) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 14, cy - 10, 7, (0, 1), PINK_TOP);
            canvas.triangle(cx - 14, cy + 3, 7, (0, 1), PINK_TOP);
            canvas.text_centered("M−", cx + 18, cy + 10, 20, YELLOW_INK);
        }
        (5, 0) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            text_spaced(canvas, "求助", (cx - 3, cy), 24, WHITE_INK, 26, true);
        }
        (5, 1) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            text_spaced(canvas, "中英数", (cx - 3, cy), 20, WHITE_INK, 19, true);
        }
        (5, 2) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            text_spaced(canvas, "输入法", (cx - 3, cy), 20, WHITE_INK, 19, true);
        }
        (5, 3) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            text_spaced(canvas, "跳出", (cx - 3, cy - 8), 24, WHITE_INK, 26, true);
            canvas.text_centered("AC", cx + 15, cy + 13, 20, PINK_INK);
        }
        (5, 4) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.text_centered("符", cx - 16, cy - 10, 20, WHITE_INK);
            canvas.text_centered("号", cx - 16, cy + 11, 20, WHITE_INK);
            draw_number_oval(canvas, cx + 16, cy + 1);
            canvas.text_centered_italic("0", cx + 16, cy + 1, 32, 0x1A1C1E);
            canvas.text_centered_italic("0", cx + 17, cy + 1, 32, 0x1A1C1E);
        }
        (5, 5) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.circle(cx - 16, cy + 11, 3, WHITE_INK);
            draw_number_oval(canvas, cx + 17, cy);
            canvas.circle(cx + 17, cy, 5, 0x1A1C1E);
        }
        (5, 6) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            text_spaced(canvas, "空格", (cx + 1, cy - 10), 20, WHITE_INK, 25, false);
            for dy in [10, 13, 16] {
                canvas.line(cx + 14, cy + dy, cx + 25, cy + dy, 1, YELLOW_INK);
            }
        }
        (5, 7) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 11, cy - 8, 10, (-1, 0), PINK_TOP);
        }
        (5, 8) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 12, cy - 6, 10, (0, 1), PINK_TOP);
            canvas.text_centered("+", cx + 16, cy + 7, 20, YELLOW_INK);
        }
        (5, 9) => {
            draw_keycap(canvas, cx, cy, Face::Dark);
            canvas.triangle(cx - 11, cy - 8, 10, (1, 0), PINK_TOP);
            canvas.text_centered("M+", cx + 21, cy + 7, 20, YELLOW_INK);
        }
        _ => {}
    }
}

/// Caption printed on the shell above a key: scientific superscripts,
/// SHIFT/CAPS and the small marks above the bottom row.
fn draw_caption(canvas: &mut Canvas, cx: usize, top: usize, row: u8, column: u8) {
    let y = top - 15;
    match (row, column) {
        (2, 0) => canvas.text_centered_bold("sin⁻¹", cx + 31, y, 24, RED_INK),
        (2, 1) => canvas.text_centered_bold("cos⁻¹", cx + 31, y, 24, RED_INK),
        (2, 2) => canvas.text_centered_bold("tan⁻¹", cx + 21, y, 24, RED_INK),
        (2, 3) => canvas.text_centered_bold("hyp", cx + 20, y, 24, BLACK_INK),
        (2, 8) => canvas.text_centered_bold("#", cx + 25, y, 24, BLACK_INK),
        (2, 9) => draw_handset(canvas, cx + 25, y),
        (3, 0) => canvas.text_centered_bold("10ˣ", cx + 25, y, 24, RED_INK),
        (3, 1) => canvas.text_centered_bold("eˣ", cx + 23, y, 24, RED_INK),
        (3, 2) => {
            canvas.text_centered_bold("x√x", cx + 21, y, 24, RED_INK);
            canvas.line(cx + 23, y - 9, cx + 35, y - 9, 3, RED_INK);
        }
        (3, 3) => canvas.text_centered_bold("x²", cx + 28, y, 24, BLACK_INK),
        (3, 7) => canvas.text_centered_bold("?", cx + 29, y, 24, BLACK_INK),
        (3, 8) => canvas.text_centered_bold("*", cx + 26, y, 24, BLACK_INK),
        (4, 0) => canvas.text_centered_bold(")", cx + 24, y, 24, RED_INK),
        (4, 1) => canvas.text_centered_bold("X!", cx + 23, y, 24, RED_INK),
        (4, 2) => draw_degrees(canvas, cx + 23, y),
        (5, 1) => canvas.text_centered_bold("SHIFT", cx, y, 24, RED_INK),
        (5, 2) => canvas.text_centered_bold("CAPS", cx, y, 24, RED_INK),
        (5, 4) => text_spaced(canvas, "继续", (cx, y), 24, RED_INK, 32, true),
        (5, 5) => canvas.text_centered_bold("−", cx + 29, y - 1, 24, BLACK_INK),
        (5, 6) => {
            canvas.line(cx + 18, y + 1, cx + 25, y + 7, 3, BLACK_INK);
            canvas.line(cx + 25, y + 7, cx + 36, y - 7, 3, BLACK_INK);
        }
        _ => {}
    }
}

/// Degree / minute / second marks: a small ring and two slanted primes.
fn draw_degrees(canvas: &mut Canvas, cx: usize, cy: usize) {
    canvas.ring(cx - 12, cy - 1, 4, 2, BLACK_INK);
    canvas.line(cx - 2, cy - 8, cx - 5, cy + 7, 3, BLACK_INK);
    canvas.line(cx + 9, cy - 8, cx + 6, cy + 7, 3, BLACK_INK);
    canvas.line(cx + 14, cy - 8, cx + 11, cy + 7, 3, BLACK_INK);
}

/// Telephone handset printed above the P key.
pub(super) fn draw_handset(canvas: &mut Canvas, cx: usize, cy: usize) {
    canvas.ellipse(cx, cy + 4, 10, 5, 0x14161A);
    canvas.ellipse(cx, cy + 4, 6, 2, 0xD0D0D0);
    canvas.line(cx - 11, cy - 4, cx - 4, cy - 8, 3, 0x14161A);
    canvas.line(cx - 4, cy - 8, cx + 4, cy - 8, 3, 0x14161A);
    canvas.line(cx + 4, cy - 8, cx + 11, cy - 4, 3, 0x14161A);
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas);
    draw_lcd(canvas, screen);
    draw_brand(canvas);
    draw_deck_body(canvas);
    draw_hinge(canvas);
    draw_hotkeys(canvas);
    draw_round_buttons(canvas);
    super::draw_keys(canvas, MachineModel::Cc800, layout);
}
