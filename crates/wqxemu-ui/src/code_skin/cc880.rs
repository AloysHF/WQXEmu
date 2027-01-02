//! CC880 code-drawn device skin (device-shell preview only).
//!
//! Geometry and colours below were measured from the reference photo on the
//! 1086x1448 skin canvas: a cream clamshell lid with a top clasp, a grey
//! recessed bezel around a greenish LCD with the F1-F4 pills on its right
//! edge, a printed digit strip and the CC880 badge, a three-piece hinge
//! carrying an orange screwdriver, and a silver deck with a recessed brand
//! panel (script wordmark, speaker dots, URL), yellow function keys, a grey
//! editing row and the standard 10-column scientific keypad.

use wqxemu_core::{KeyDef, MachineModel};

use super::{ink_bottom, ink_top, mix, Canvas, Rect};

// Lid palette.
const LID_CREAM: u32 = 0xDEDCD9;
const LID_BRIGHT: u32 = 0xE7E5E2;
const LID_EDGE: u32 = 0xACAAA6;

// Bezel palette.
const BEZEL: u32 = 0x949496;
const BEZEL_EDGE: u32 = 0x707072;

// Glass palette.
const GLASS_BORDER: u32 = 0x11150F;
const GLASS_TOP: u32 = 0x7A8977;
const GLASS_MID: u32 = 0x819081;
const GLASS_BOT: u32 = 0x7A8A78;
const GLASS_INK: u32 = 0x282C28;

// Deck palette.
const DECK_TOP: u32 = 0xB5B6B8;
const DECK_BOT: u32 = 0xA9AAAD;
const DECK_EDGE: u32 = 0x9A9B9F;
const PANEL_TOP: u32 = 0xC2C2C4;
const PANEL_BOT: u32 = 0xB6B6B9;
const PANEL_EDGE: u32 = 0x999A9C;
const DOT: u32 = 0xDBDBDB;
const URL_INK: u32 = 0x3C3E42;
const SCRIPT_INK: u32 = 0x1E2228;

// Function-key palette.
const YELLOW_TOP: u32 = 0xEDE382;
const YELLOW_BOT: u32 = 0xCFC66A;
const YELLOW_OUTLINE: u32 = 0x8A8050;
const YELLOW_INK: u32 = 0x3A3A2E;
const CAPTION_INK: u32 = 0x3C3C40;
const PINK_FACE: u32 = 0xDFC5CA;
const RED_INK: u32 = 0xAA3C46;
const FCAP_TOP: u32 = 0xB7C0CD;
const FCAP_BOT: u32 = 0xA7AFBD;
const FCAP_OUTLINE: u32 = 0x464A54;
const FCAP_INK: u32 = 0x2A2C34;
const RESET_INK: u32 = 0x303236;

// Keypad palette.
const KEY_OUTLINE: u32 = 0x0A0C10;
const KEY_HALO: u32 = 0xEBEBEB;
const KEY_SHADOW: u32 = 0xB9B9B9;
const KEY_FACE_TOP: u32 = 0x4E566A;
const KEY_FACE_BOT: u32 = 0x434B5F;
const WHITE_INK: u32 = 0xE6E8EC;
const SUB_INK: u32 = 0xC8CCD2;
const OVAL_BLUE_TOP: u32 = 0xAECEDC;
const OVAL_BLUE_BOT: u32 = 0x8FB5C9;
const OVAL_YELLOW_TOP: u32 = 0xEDE37B;
const OVAL_YELLOW_BOT: u32 = 0xD2C464;
const OVAL_INK: u32 = 0x1A1C1E;
const MAROON: u32 = 0x963250;
const BLACK_INK: u32 = 0x1E2024;
const LIGHT_FACE_TOP: u32 = 0xC2CBD8;
const LIGHT_FACE_BOT: u32 = 0xAAB2C0;

// Measured keypad grid: cap centres and cap size.
const COLUMNS: [usize; 10] = [86, 188, 289, 391, 492, 594, 695, 797, 898, 1000];
const ROWS: [usize; 4] = [1020, 1126, 1233, 1339];
const KEY_W: usize = 82;
const KEY_H: usize = 64;
const KEY_TOP_INSET: [usize; 10] = [16, 12, 8, 5, 3, 2, 2, 1, 1, 0];

// Measured function-key geometry.
const YELLOW_COLS: [usize; 3] = [654, 772, 890];
const YELLOW_ROWS: [usize; 2] = [777, 840];
const PILL_COL: usize = 1008;
const FCAP_COLS: [usize; 4] = [647, 742, 837, 933];
const FCAP_ROW: usize = 906;
const F_CIRCLE_X: usize = 1019;
const F_CIRCLE_YS: [usize; 4] = [239, 302, 365, 427];

/// Digit strip printed below the LCD: measured glyph centres.
const DIGIT_CENTERS: [usize; 9] = [288, 351, 413, 477, 542, 606, 670, 734, 799];

const CAPTION_OFFSET: i32 = -19;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let (row, col) = (def.drow as usize, def.dcol as usize);
    match (row, col) {
        (0, 0..=3) => Some(Rect::centered(F_CIRCLE_X, F_CIRCLE_YS[col], 40, 40)),
        (1, 0..=2) => Some(Rect::centered(YELLOW_COLS[col], YELLOW_ROWS[0], 80, 32)),
        (1, 3) => Some(Rect::centered(PILL_COL, YELLOW_ROWS[0], 80, 32)),
        (2, 0..=2) => Some(Rect::centered(YELLOW_COLS[col], YELLOW_ROWS[1], 80, 32)),
        (2, 3) => Some(Rect::centered(PILL_COL, YELLOW_ROWS[1], 80, 32)),
        (3, 0..=3) => Some(Rect::centered(FCAP_COLS[col], FCAP_ROW, 80, 40)),
        (4..=7, 0..=9) => Some(Rect::centered(COLUMNS[col], ROWS[row - 4], KEY_W, KEY_H)),
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas);
    draw_bezel(canvas, screen);
    draw_hinge(canvas);
    draw_deck_body(canvas);
    draw_brand_panel(canvas);
    super::draw_keys(canvas, MachineModel::Cc880, layout);
}

/// Cream clamshell lid with the top clasp tab.
fn draw_lid(canvas: &mut Canvas) {
    // Body: full-width slab with rounded top corners, extending behind the
    // hinge; the deck covers it from y 735 down.
    canvas.rounded_rect(
        Rect {
            x: 1,
            y: 44,
            width: 1084,
            height: 692,
        },
        48,
        LID_EDGE,
    );
    canvas.rounded_rect(
        Rect {
            x: 4,
            y: 47,
            width: 1078,
            height: 686,
        },
        45,
        LID_CREAM,
    );
    // Bright halo around the bezel recess.
    canvas.rounded_rect(
        Rect {
            x: 58,
            y: 130,
            width: 954,
            height: 490,
        },
        26,
        LID_BRIGHT,
    );
    // Top clasp tab: shallow cream protrusion with a thin dark gap on top.
    canvas.line(480, 41, 578, 41, 2, 0x3E3B37);
    canvas.line(480, 42, 578, 42, 1, 0x6E6A62);
    canvas.rounded_rect(
        Rect {
            x: 479,
            y: 43,
            width: 100,
            height: 54,
        },
        12,
        LID_EDGE,
    );
    canvas.rounded_rect(
        Rect {
            x: 482,
            y: 44,
            width: 94,
            height: 50,
        },
        11,
        LID_BRIGHT,
    );
    // Raised lip on the clasp's lower half.
    canvas.rounded_rect(
        Rect {
            x: 494,
            y: 60,
            width: 70,
            height: 26,
        },
        8,
        0xD8D2C4,
    );
    canvas.rounded_rect(
        Rect {
            x: 496,
            y: 61,
            width: 66,
            height: 22,
        },
        7,
        0xF2EEE4,
    );
}

/// Grey recessed bezel with the green LCD, printed F-key captions, digit
/// strip, CC880 badge and the F1-F4 pills on the bezel's right edge.
fn draw_bezel(canvas: &mut Canvas, screen: Rect) {
    rounded_ring(
        canvas,
        Rect {
            x: 65,
            y: 137,
            width: 940,
            height: 475,
        },
        22,
        2,
        BEZEL_EDGE,
        BEZEL,
    );

    // Green glass with its dark border and vertical gradient.
    let glass = Rect {
        x: 109,
        y: 208,
        width: 866,
        height: 338,
    };
    fill_rect(canvas, glass, GLASS_BORDER);
    let inner = Rect {
        x: glass.x + 4,
        y: glass.y + 4,
        width: glass.width - 8,
        height: glass.height - 8,
    };
    for row in 0..inner.height {
        let mid = inner.height / 2;
        let lower = inner.height - mid;
        let color = if row < mid {
            let t = (row * 255 / mid.max(1)) as u32;
            mix(GLASS_TOP, GLASS_MID, t, 255)
        } else {
            let t = ((row - mid) * 255 / lower.max(1)) as u32;
            mix(GLASS_MID, GLASS_BOT, t, 255)
        };
        canvas.line(
            inner.x,
            inner.y + row,
            inner.x + inner.width - 1,
            inner.y + row,
            1,
            color,
        );
    }

    // Printed captions beside the F-keys, right-aligned inside the glass.
    let captions = ["同反义", "变 化", "解 析", "例 句"];
    for (index, caption) in captions.iter().enumerate() {
        canvas.text_centered(caption, 936, F_CIRCLE_YS[index] - 8, 20, GLASS_INK);
    }

    // Digit strip printed below the glass.
    for (index, cx) in DIGIT_CENTERS.iter().enumerate() {
        canvas.text_centered_bold(&(index + 1).to_string(), *cx, 572, 20, GLASS_INK);
    }

    // Badge: cream lens over the bezel's bottom scoop.
    canvas.rounded_rect(Rect::centered(540, 620, 200, 48), 24, LID_BRIGHT);
    canvas.text_centered_bold("CC880", 540, 618, 28, SCRIPT_INK);

    // F1-F4 pills on the bezel's right edge.
    for (index, cy) in F_CIRCLE_YS.iter().enumerate() {
        canvas.circle(F_CIRCLE_X, *cy, 20, BEZEL_EDGE);
        canvas.circle(F_CIRCLE_X, *cy, 18, LID_BRIGHT);
        canvas.text_centered_bold(&format!("F{}", index + 1), F_CIRCLE_X, *cy, 20, GLASS_INK);
    }

    // RESET label and push-hole beside the F-cap row on the deck.
    canvas.text_centered("RESET", 1016, 878, 16, RED_INK);
    canvas.circle(1016, 908, 8, RESET_INK);
    canvas.circle(1016, 908, 6, 0x8A8C90);

    // The active LCD area is painted by the frontend over this anchor.
    let _ = screen;
}

/// Hinge assembly: lid groove, cream-white bottom bar, silver base rod, the
/// segmented dark slot between the shell halves, silver end cylinders with
/// cream knobs, and the screwdriver lying across it with a ribbed orange grip.
fn draw_hinge(canvas: &mut Canvas) {
    // Groove and seam across the lid above the white bar.
    canvas.line(8, 664, 1078, 664, 1, 0xEAE9E5);
    canvas.line(8, 666, 1078, 667, 2, 0xA5A5A2);
    // Cream-white lid bottom bar with a centre parting seam.
    for y in 668..697 {
        let t = ((y - 668) * 255 / 29) as u32;
        let color = if y == 680 {
            0x8A8477
        } else {
            mix(0xF9F9F7, 0xE4E0D5, t, 255)
        };
        canvas.line(8, y, 1078, y, 1, color);
    }
    // Silver base rod spanning the full width with a bright ridge and a seam.
    for y in 708..738 {
        let color = match y {
            712 => 0xF0F0F2,
            728..=730 => 0x717174,
            _ => {
                let t = ((y - 708) * 255 / 30) as u32;
                mix(0xE2E2E4, 0xC0C0C3, t, 255)
            }
        };
        canvas.line(6, y, 1080, y, 1, color);
    }
    canvas.line(6, 734, 1080, 734, 1, 0xE8E8EA);
    canvas.line(6, 737, 1080, 738, 2, 0x8A8B8D);
    // Dark slots between the shell halves, split by the screwdriver.
    fill_rect(
        canvas,
        Rect {
            x: 173,
            y: 697,
            width: 633 - 173,
            height: 11,
        },
        0x090807,
    );
    fill_rect(
        canvas,
        Rect {
            x: 854,
            y: 697,
            width: 912 - 854,
            height: 11,
        },
        0x090807,
    );
    // End assemblies: outer silver cylinder plus inner cream knob, both sides.
    for (barrel_x0, barrel_x1, knob_x0, knob_x1) in [(5, 90, 89, 173), (996, 1081, 911, 997)] {
        for y in 677..727 {
            let color = match y {
                677 => 0x2D2A26,
                678 => 0x4A4642,
                679 => 0x6E6A66,
                680..=686 | 698..=724 => {
                    let t = ((y - 680) * 255 / 45) as u32;
                    mix(0xBCBBB9, 0x8E8E90, t, 255)
                }
                687..=697 => 0xF0F0F2,
                _ => 0x4C4C4D,
            };
            canvas.line(barrel_x0, y, barrel_x1, y, 1, color);
        }
        for y in 671..723 {
            let t = ((y - 671) * 255 / 52) as u32;
            canvas.line(knob_x0, y, knob_x1, y, 1, mix(0xFAF8F0, 0xB0A695, t, 255));
        }
        canvas.line(knob_x0, 723, knob_x1, 725, 2, 0x080706);
    }
    // Thin silver blade inside the left dark slot.
    for y in 703..713 {
        let t = ((y - 703) * 255 / 10) as u32;
        canvas.line(549, y, 633, y, 1, mix(0xD8D8DA, 0x9A9A9C, t, 255));
    }
    canvas.line(549, 703, 549, 712, 1, 0xEBEBED);
    // Ribbed orange grip with a rounded top and a dark lower fade.
    for x in 652..828 {
        let edge = (x - 652).min(827 - x);
        let trim = if edge < 8 {
            (8.0 - (64.0 - (8 - edge) as f64 * (8 - edge) as f64).sqrt()).round() as usize
        } else {
            0
        };
        let stripe = if x % 6 < 3 { 0xF5A824 } else { 0xD97E0E };
        for y in 685 + trim..718 {
            let base = if (691..=694).contains(&y) {
                0xFAD05A
            } else {
                stripe
            };
            let shade = grip_shade(y - 685);
            canvas.set_pixel(x, y, scale(base, shade));
        }
    }
    // Metal ferrule at the right end of the grip.
    for y in 694..713 {
        let t = ((y - 694) * 255 / 18) as u32;
        canvas.line(828, y, 854, y, 1, mix(0xC6C6C8, 0x8C8C8E, t, 255));
    }
    // Shadow the grip casts on the silver rod below it.
    for y in 727..737 {
        let t = ((y - 727) * 255 / 9) as u32;
        canvas.line(650, y, 832, y, 1, mix(0xB6B6B8, 0x525254, t, 255));
    }
}

/// Vertical brightness profile of the grip (255 = full).
fn grip_shade(row: usize) -> u32 {
    const SHADES: [u32; 33] = [
        60, 100, 130, 148, 160, 168, 175, 177, 192, 210, 190, 165, 155, 150, 145, 140, 137, 133,
        132, 131, 132, 130, 126, 120, 114, 107, 100, 90, 78, 63, 40, 18, 5,
    ];
    SHADES.get(row).copied().unwrap_or(5)
}

/// Silver deck with the recessed brand panel.
fn draw_deck_body(canvas: &mut Canvas) {
    let top = 736;
    let height = 1404 - top;
    for row in 0..height {
        let t = (row * 255 / height) as u32;
        let color = mix(DECK_TOP, DECK_BOT, t, 255);
        canvas.line(5, top + row, 1081, top + row, 1, color);
    }
    // Rounded bottom corners: trim outside the corner arcs with background.
    for row in 0..45usize {
        let y = 1404 - 45 + row;
        let dx = 45 - isqrt((45 * 45 - (45 - row) * (45 - row)) as u32) as usize;
        fill_rect(
            canvas,
            Rect {
                x: 5,
                y,
                width: dx + 1,
                height: 1,
            },
            super::WINDOW_BACKGROUND,
        );
        fill_rect(
            canvas,
            Rect {
                x: 1081 - dx,
                y,
                width: dx + 1,
                height: 1,
            },
            super::WINDOW_BACKGROUND,
        );
    }
    // Side bevels.
    canvas.line(5, top, 5, 1399, 2, DECK_EDGE);
    canvas.line(1081, top, 1081, 1399, 2, DECK_EDGE);
    canvas.line(5, 1399, 1081, 1399, 3, DECK_EDGE);
}

/// Recessed panel with the script wordmark, speaker dots and the URL.
fn draw_brand_panel(canvas: &mut Canvas) {
    let panel = Rect {
        x: 28,
        y: 738,
        width: 510,
        height: 192,
    };
    for row in 0..panel.height {
        let t = (row * 255 / panel.height) as u32;
        let color = mix(PANEL_TOP, PANEL_BOT, t, 255);
        canvas.line(
            panel.x,
            panel.y + row,
            panel.x + panel.width - 1,
            panel.y + row,
            1,
            color,
        );
    }
    rounded_ring(canvas, panel, 12, 2, PANEL_EDGE, PANEL_TOP);

    // Script wordmark.
    draw_script_wordmark(canvas, 180, 842);
    // Speaker dot grid: 8 columns x 5 rows.
    for col in 0..8 {
        for row in 0..5 {
            let cx = 273 + col * 29;
            let cy = 783 + row * 20;
            canvas.circle(cx, cy, 3, DOT);
            canvas.circle(cx + 1, cy + 1, 2, PANEL_EDGE);
        }
    }
    canvas.text_centered("www.ggv.com.cn", 390, 896, 24, URL_INK);
}

/// Script 文曲星 wordmark.
fn draw_script_wordmark(canvas: &mut Canvas, cx: usize, cy: usize) {
    for (index, ch) in "文曲星".chars().enumerate() {
        let x = cx + index * 52 - 52;
        canvas.text_centered_bold(&ch.to_string(), x, cy, 58, SCRIPT_INK);
    }
}

/// One keyboard key: keycap, legend and the caption printed above it.
pub(super) fn draw_key(canvas: &mut Canvas, region: Rect, def: &KeyDef) {
    let (row, column) = (def.drow as usize, def.dcol as usize);
    let cx = region.x + region.width / 2;
    let cy = region.y + region.height / 2;
    match row {
        0 => {
            // Bezel pills are already drawn; re-stamp so pressed feedback
            // keeps a crisp disc.
            canvas.circle(cx, cy, 18, LID_BRIGHT);
            canvas.text_centered_bold(&format!("F{}", column + 1), cx, cy, 20, GLASS_INK);
        }
        1 | 2 => {
            let labels = if row == 1 {
                ["英汉", "测验", "时间", "ON/OFF"]
            } else {
                ["名片", "行程", "计算", "网络"]
            };
            let caption_row = if row == 1 {
                ["汉英", "游戏", "其他", ""]
            } else {
                ["通讯", "资料", "换算", ""]
            };
            let yellow = !(row == 1 && column == 3);
            if yellow {
                draw_yellow_key(canvas, cx, cy);
                canvas.text_centered_bold(labels[column], cx, cy - 1, 16, YELLOW_INK);
            } else {
                draw_pill(canvas, cx, cy, PINK_FACE);
                canvas.text_centered_bold("ON/OFF", cx, cy - 1, 12, RED_INK);
            }
            if !caption_row[column].is_empty() {
                canvas.text_centered(caption_row[column], cx, cy - 29, 16, CAPTION_INK);
            }
        }
        3 => {
            let labels = ["插入", "删除", "查找", "修改"];
            canvas.text_centered_bold(&format!("F{}", column + 1), cx, cy - 29, 16, RED_INK);
            draw_function_cap(canvas, cx, cy);
            text_spaced(canvas, labels[column], (cx, cy), 20, FCAP_INK, 24, true);
        }
        4..=7 => {
            draw_caption(canvas, cx, region.y, row - 4, column);
            draw_keycap(canvas, cx, cy);
            draw_legend(canvas, cx, cy, row - 4, column);
        }
        _ => {}
    }
}

/// Yellow function pill with outline and vertical shading.
fn draw_yellow_key(canvas: &mut Canvas, cx: usize, cy: usize) {
    let rect = Rect::centered(cx, cy, 76, 28);
    canvas.rounded_rect(rect, 13, YELLOW_OUTLINE);
    canvas.gradient_rounded_rect(
        Rect {
            x: rect.x + 2,
            y: rect.y + 2,
            width: rect.width - 4,
            height: rect.height - 4,
        },
        11,
        YELLOW_TOP,
        YELLOW_BOT,
    );
}

/// Pink/grey ON-OFF pill.
fn draw_pill(canvas: &mut Canvas, cx: usize, cy: usize, face: u32) {
    let rect = Rect::centered(cx, cy, 66, 28);
    canvas.rounded_rect(rect, 13, FCAP_OUTLINE);
    canvas.rounded_rect(
        Rect {
            x: rect.x + 2,
            y: rect.y + 2,
            width: rect.width - 4,
            height: rect.height - 4,
        },
        11,
        face,
    );
}

/// Grey editing cap: a rounded slab with outline and soft shadow.
fn draw_function_cap(canvas: &mut Canvas, cx: usize, cy: usize) {
    let rect = Rect::centered(cx, cy, 76, 36);
    canvas.rounded_rect(rect, 12, FCAP_OUTLINE);
    canvas.gradient_rounded_rect(
        Rect {
            x: rect.x + 2,
            y: rect.y + 2,
            width: rect.width - 4,
            height: rect.height - 4,
        },
        10,
        FCAP_TOP,
        FCAP_BOT,
    );
    canvas.line(cx - 38, cy + 19, cx + 38, cy + 19, 1, KEY_SHADOW);
}

/// One keypad cap: rounded cup with outline, halo, shadow and dished face.
fn draw_keycap(canvas: &mut Canvas, cx: usize, cy: usize) {
    let top = cy - KEY_H / 2;
    let half = KEY_W / 2;
    for row in 0..KEY_H {
        let y = top + row;
        let inset = key_inset(row);
        let x0 = cx - half + inset;
        let x1 = cx + half - inset;
        let bottom = KEY_H - 1 - row;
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
                let base = mix(
                    KEY_FACE_TOP,
                    KEY_FACE_BOT,
                    (KEY_H - 1 - row) as u32,
                    row as u32,
                );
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
            }
        }
    }
}

fn key_inset(row: usize) -> usize {
    if row < KEY_TOP_INSET.len() {
        KEY_TOP_INSET[row]
    } else if row + 28 >= KEY_H {
        let mirrored = KEY_H - 1 - row;
        KEY_TOP_INSET.get(mirrored).copied().unwrap_or(0).min(4)
    } else {
        0
    }
}

/// Light cap used by the 输入 MR key.
fn draw_light_keycap(canvas: &mut Canvas, cx: usize, cy: usize) {
    let top = cy - KEY_H / 2;
    let half = KEY_W / 2;
    for row in 0..KEY_H {
        let y = top + row;
        let inset = key_inset(row);
        let x0 = cx - half + inset;
        let x1 = cx + half - inset;
        let bottom = KEY_H - 1 - row;
        for x in x0..=x1 {
            let edge = (x - x0).min(x1 - x).min(row).min(bottom);
            let color = if edge < 5 || bottom < 7 {
                KEY_OUTLINE
            } else {
                let inner = (edge - 5) as u32;
                let shade = if inner >= 7 { 255 } else { 150 + 15 * inner };
                let base = mix(
                    LIGHT_FACE_TOP,
                    LIGHT_FACE_BOT,
                    (KEY_H - 1 - row) as u32,
                    row as u32,
                );
                scale(base, shade)
            };
            canvas.set_pixel(x, y, color);
        }
    }
}

/// Legend inside a keypad cap.
fn draw_legend(canvas: &mut Canvas, cx: usize, cy: usize, row: usize, column: usize) {
    match (row, column) {
        // Letter keys with a sublabel.
        (0, 0..=3) | (0, 7..=9) | (1, 0..=3) | (1, 7..=8) | (2, 0..=3) => {
            let (letter, sub, ink) = match (row, column) {
                (0, 0) => ("Q", "sin", SUB_INK),
                (0, 1) => ("W", "cos", SUB_INK),
                (0, 2) => ("E", "tan", SUB_INK),
                (0, 3) => ("R", "1/X", SUB_INK),
                (0, 7) => ("I", "%", WHITE_INK),
                (0, 8) => ("O", "÷", WHITE_INK),
                (0, 9) => ("P", "MC", WHITE_INK),
                (1, 0) => ("A", "log", SUB_INK),
                (1, 1) => ("S", "ln", SUB_INK),
                (1, 2) => ("D", "xʸ", SUB_INK),
                (1, 3) => ("F", "√", SUB_INK),
                (1, 7) => ("K", "+/-", SUB_INK),
                (1, 8) => ("L", "×", WHITE_INK),
                (2, 0) => ("Z", "(", SUB_INK),
                (2, 1) => ("X", "π", SUB_INK),
                (2, 2) => ("C", "EXP", SUB_INK),
                _ => ("V", "C", 0xE0C832),
            };
            canvas.text_centered_bold(letter, cx - 15, cy - 2, 36, WHITE_INK);
            let sub_x = if sub == "EXP" { 9 } else { 13 };
            canvas.text_centered(sub, cx + sub_x, cy + 4, 20, ink);
        }
        // Number keys: letter on the left, digit in a tilted oval.
        (0, 4..=6) | (1, 4..=6) | (2, 4..=6) => {
            let (letter, digit) = match (row, column) {
                (0, 4) => ("T", "7"),
                (0, 5) => ("Y", "8"),
                (0, 6) => ("U", "9"),
                (1, 4) => ("G", "4"),
                (1, 5) => ("H", "5"),
                (1, 6) => ("J", "6"),
                (2, 4) => ("B", "1"),
                (2, 5) => ("N", "2"),
                _ => ("M", "3"),
            };
            let yellow = row == 2;
            canvas.text_centered_bold(letter, cx - 15, cy - 2, 36, WHITE_INK);
            draw_number_oval(canvas, cx + 14, cy + 2, yellow);
            canvas.text_centered_italic(digit, cx + 14, cy + 2, 32, OVAL_INK);
            canvas.text_centered_italic(digit, cx + 15, cy + 2, 32, OVAL_INK);
        }
        // Enter key on a light cap with the pale MR suffix.
        (1, 9) => {
            draw_light_keycap(canvas, cx, cy);
            canvas.text_centered_bold("输入", cx - 6, cy - 9, 24, FCAP_INK);
            canvas.text_centered("MR", cx + 14, cy + 13, 20, FCAP_INK);
        }
        // Tax key: yellow double arrow with 税.
        (2, 7) => {
            canvas.triangle(cx - 16, cy - 10, 6, (0, -1), 0xE0C832);
            canvas.triangle(cx - 16, cy + 1, 6, (0, 1), 0xE0C832);
            canvas.text_centered_bold("税", cx + 14, cy - 1, 24, WHITE_INK);
        }
        (2, 8) => {
            canvas.triangle(cx - 14, cy - 4, 9, (0, -1), 0xE0C832);
            canvas.text_centered("−", cx + 16, cy + 5, 20, WHITE_INK);
        }
        (2, 9) => {
            canvas.triangle(cx - 15, cy - 10, 6, (0, 1), 0xE0C832);
            canvas.text_centered("M−", cx + 16, cy + 9, 20, WHITE_INK);
        }
        // Bottom row.
        (3, 0) => {
            text_spaced(canvas, "求助", (cx - 3, cy), 24, 0xE0C832, 26, true);
        }
        (3, 1) => {
            text_spaced(canvas, "中英数", (cx - 3, cy), 20, WHITE_INK, 19, true);
        }
        (3, 2) => {
            text_spaced(canvas, "输入法", (cx - 3, cy), 20, WHITE_INK, 19, true);
        }
        (3, 3) => {
            text_spaced(canvas, "跳出", (cx - 3, cy - 8), 24, WHITE_INK, 26, true);
            canvas.text_centered("AC", cx + 15, cy + 13, 20, 0xE0C832);
        }
        (3, 4) => {
            canvas.text_centered("符", cx - 16, cy - 10, 20, WHITE_INK);
            canvas.text_centered("号", cx - 16, cy + 11, 20, WHITE_INK);
            draw_number_oval(canvas, cx + 16, cy + 1, false);
            canvas.text_centered_italic("0", cx + 16, cy + 1, 32, OVAL_INK);
            canvas.text_centered_italic("0", cx + 17, cy + 1, 32, OVAL_INK);
        }
        (3, 5) => {
            draw_number_oval(canvas, cx + 17, cy, false);
            canvas.circle(cx + 17, cy, 4, OVAL_INK);
            canvas.text_centered(".", cx - 16, cy + 2, 24, WHITE_INK);
        }
        (3, 6) => {
            text_spaced(canvas, "空格", (cx + 1, cy - 10), 20, WHITE_INK, 25, false);
            canvas.text_centered("=", cx + 18, cy + 10, 20, WHITE_INK);
        }
        (3, 7) => {
            canvas.triangle(cx - 11, cy - 8, 10, (-1, 0), 0xE0C832);
        }
        (3, 8) => {
            canvas.triangle(cx - 13, cy - 6, 10, (0, 1), 0xE0C832);
            canvas.text_centered("+", cx + 16, cy + 6, 20, WHITE_INK);
        }
        (3, 9) => {
            canvas.triangle(cx - 12, cy - 8, 10, (1, 0), 0xE0C832);
            canvas.text_centered("M+", cx + 18, cy + 6, 20, WHITE_INK);
        }
        _ => {}
    }
}

/// Tilted oval carrying a number legend.
fn draw_number_oval(canvas: &mut Canvas, cx: usize, cy: usize, yellow: bool) {
    let (top, bottom) = if yellow {
        (OVAL_YELLOW_TOP, OVAL_YELLOW_BOT)
    } else {
        (OVAL_BLUE_TOP, OVAL_BLUE_BOT)
    };
    let (sin, cos) = 17f64.to_radians().sin_cos();
    for y in cy.saturating_sub(22)..=cy + 22 {
        for x in cx.saturating_sub(16)..=cx + 16 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - cy as f64;
            let major = dx * sin - dy * cos;
            let minor = dx * cos + dy * sin;
            if (major / 20.0).powi(2) + (minor / 13.0).powi(2) <= 1.0 {
                let t = ((dy + 20.0) * 255.0 / 40.0).clamp(0.0, 255.0) as u32;
                canvas.set_pixel(x, y, mix(top, bottom, 255 - t, t));
            }
        }
    }
}

/// Caption printed on the shell above a keypad key.
fn draw_caption(canvas: &mut Canvas, cx: usize, top: usize, row: usize, column: usize) {
    let y = top as i32 + CAPTION_OFFSET;
    let y = y.max(12) as usize;
    match (row, column) {
        (0, 0) => canvas.text_centered_bold("sin⁻¹", cx + 16, y, 20, MAROON),
        (0, 1) => canvas.text_centered_bold("cos⁻¹", cx + 18, y, 20, MAROON),
        (0, 2) => canvas.text_centered_bold("tan⁻¹", cx + 16, y, 20, MAROON),
        (0, 3) => canvas.text_centered_bold("hyp", cx + 25, y, 20, MAROON),
        (0, 8) => canvas.text_centered_bold("#", cx + 7, y, 20, BLACK_INK),
        (0, 9) => draw_handset(canvas, cx + 15, y),
        (1, 0) => canvas.text_centered_bold("10ˣ", cx + 20, y, 20, MAROON),
        (1, 1) => canvas.text_centered_bold("eˣ", cx + 20, y, 20, MAROON),
        (1, 2) => {
            canvas.text_centered_bold("x√x", cx + 20, y, 20, MAROON);
            canvas.line(cx + 22, y - 8, cx + 34, y - 8, 3, MAROON);
        }
        (1, 3) => canvas.text_centered_bold("x²", cx + 19, y, 20, BLACK_INK),
        (1, 7) => canvas.text_centered_bold("?", cx + 16, y, 20, BLACK_INK),
        (1, 8) => canvas.text_centered_bold("*", cx + 20, y, 20, BLACK_INK),
        (2, 0) => canvas.text_centered_bold(")", cx + 19, y, 20, MAROON),
        (2, 1) => canvas.text_centered_bold("X!", cx + 19, y, 20, MAROON),
        (2, 2) => draw_degrees(canvas, cx + 12, y),
        (3, 1) => canvas.text_centered_bold("SHIFT", cx, y, 20, MAROON),
        (3, 2) => canvas.text_centered_bold("CAPS", cx, y, 20, MAROON),
        (3, 4) => text_spaced(canvas, "继续", (cx, y), 20, MAROON, 20, true),
        (3, 5) => canvas.text_centered_bold("−", cx - 1, y - 1, 20, BLACK_INK),
        (3, 6) => {
            canvas.line(cx - 34, y + 1, cx - 24, y + 7, 3, BLACK_INK);
            canvas.line(cx - 24, y + 7, cx - 4, y - 7, 3, BLACK_INK);
        }
        _ => {}
    }
}

/// Text centred on `(cx, cy)` with each character on its own measured slot.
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
        let x = cx as i32 + offset - super::text_width(&glyph, size) / 2;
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

/// Degree / minute / second marks above the C key.
fn draw_degrees(canvas: &mut Canvas, cx: usize, cy: usize) {
    canvas.ring(cx - 12, cy - 1, 4, 2, BLACK_INK);
    canvas.line(cx - 2, cy - 8, cx - 5, cy + 7, 3, BLACK_INK);
    canvas.line(cx + 9, cy - 8, cx + 6, cy + 7, 3, BLACK_INK);
    canvas.line(cx + 14, cy - 8, cx + 11, cy + 7, 3, BLACK_INK);
}

/// Telephone handset printed above the P key.
fn draw_handset(canvas: &mut Canvas, cx: usize, cy: usize) {
    canvas.ellipse(cx, cy + 4, 10, 5, 0x14161A);
    canvas.ellipse(cx, cy + 4, 6, 2, 0xD0D0D0);
    canvas.line(cx - 11, cy - 4, cx - 4, cy - 8, 3, 0x14161A);
    canvas.line(cx - 4, cy - 8, cx + 4, cy - 8, 3, 0x14161A);
    canvas.line(cx + 4, cy - 8, cx + 11, cy - 4, 3, 0x14161A);
}

/// Solid filled rectangle.
fn fill_rect(canvas: &mut Canvas, rect: Rect, color: u32) {
    for row in 0..rect.height {
        canvas.line(
            rect.x,
            rect.y + row,
            rect.x + rect.width - 1,
            rect.y + row,
            1,
            color,
        );
    }
}

/// Rounded rectangle outline: edge colour filled, then face inset over it.
fn rounded_ring(
    canvas: &mut Canvas,
    rect: Rect,
    radius: usize,
    width: usize,
    edge: u32,
    face: u32,
) {
    canvas.rounded_rect(rect, radius, edge);
    let inner = Rect {
        x: rect.x + width,
        y: rect.y + width,
        width: rect.width - width * 2,
        height: rect.height - width * 2,
    };
    canvas.rounded_rect(inner, radius.saturating_sub(width), face);
}

fn scale(color: u32, factor: u32) -> u32 {
    let (r, g, b) = (color >> 16 & 0xFF, color >> 8 & 0xFF, color & 0xFF);
    let clamped = |v: u32| v.min(255);
    (clamped(r * factor / 255) << 16) | (clamped(g * factor / 255) << 8) | clamped(b * factor / 255)
}

fn isqrt(v: u32) -> u32 {
    (v as f64).sqrt().round() as u32
}
