//! CC100 code-drawn device skin (device-shell preview only).
//!
//! The CC100 is a landscape clamshell-free body: title strip and LCD on
//! the left, a cream function panel on the right and a 9x4 navy keypad
//! below. The shell is aspect-fitted into the portrait canvas, so the
//! top and bottom margins stay in the window background colour.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const LCD_BG: u32 = 0x8D9C89;
const BODY_TOP: u32 = 0x3A3D41;
const BODY_BOTTOM: u32 = 0x26292D;
const KEY_TOP: u32 = 0x2C2E3E;
const KEY_BOTTOM: u32 = 0x1E2030;
const KEY_EDGE: u32 = 0x101218;
const TEXT_WHITE: u32 = 0xE5E3DE;
const TEXT_BLUE: u32 = 0x7EBEEB;
const TEXT_RED: u32 = 0xCD637C;
const BLUE_KEY_TOP: u32 = 0x59637F;
const BLUE_KEY_BOTTOM: u32 = 0x474F6B;
const POWER_KEY_TOP: u32 = 0xB8405F;
const POWER_KEY_BOTTOM: u32 = 0x9C2F4B;

/// Key grid of the CC100 body: nine columns and four rows.
const COLUMNS: [usize; 9] = [71, 193, 311, 430, 548, 666, 785, 903, 1023];
const ROWS: [usize; 4] = [761, 844, 927, 1011];
const KEY_WIDTH: usize = 118;
const KEY_HEIGHT: usize = 79;

/// Top edge of the aspect-fitted landscape body inside the portrait canvas.
const BODY_TOP_Y: usize = 385;
const BODY_HEIGHT: usize = 678;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let column = *COLUMNS.get(def.dcol as usize)?;
    let row = *ROWS.get(def.drow as usize)?;
    Some(Rect::centered(column, row, KEY_WIDTH, KEY_HEIGHT))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas, screen);
    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn draw_shell(canvas: &mut Canvas, screen: Rect) {
    // Body: landscape 1086 x 678 body, centred vertically on the canvas.
    canvas.gradient_rounded_rect(
        Rect {
            x: 0,
            y: BODY_TOP_Y,
            width: 1086,
            height: BODY_HEIGHT,
        },
        20,
        BODY_TOP,
        BODY_BOTTOM,
    );

    // Title strip.
    canvas.text_centered("GLOBAL VIEW", 152, 420, 24, 0xD2D4D6);
    canvas.text_centered("CC-100", 323, 420, 24, 0xD2D4D6);
    canvas.rounded_rect(Rect::centered(942, 424, 214, 30), 4, 0x1E2024);
    canvas.text_centered("文曲星電子字典", 942, 424, 16, 0xE8E6E0);

    // Weekday strip between the title and the display bezel.
    canvas.line(52, 440, 430, 440, 3, 0xB4B7BA);
    canvas.line(748, 440, 786, 440, 3, 0xB4B7BA);
    canvas.text_centered("日 一 二 三 四 五 六", 590, 440, 20, 0xB4B7BA);

    // Display bezel: light ring, dark recess, LCD glass.
    canvas.rounded_rect(Rect::centered(421, 582, 760, 260), 28, 0xB9BBBC);
    canvas.rounded_rect(Rect::centered(421, 582, 742, 242), 22, 0x222528);
    canvas.rounded_rect(screen, 8, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: screen.x + 8,
            y: screen.y + 2,
            width: screen.width - 16,
            height: 6,
        },
        3,
        mix(LCD_BG, 0x000000, 5, 1),
    );

    // Column markers printed below the display.
    for (index, x) in [130, 217, 304, 391, 478, 562, 643].into_iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), x, 696, 20, 0xC0C3C6);
    }

    // Cream function panel with its 2 x 4 navy key block.
    canvas.rounded_rect(Rect::centered(945, 575, 230, 218), 14, 0xDED3B8);
    let labels = [
        ["計算", "英漢"],
        ["換算", "漢英"],
        ["時間", "電話"],
        ["其他", "遊戲"],
    ];
    for (row, pair) in labels.iter().enumerate() {
        for (column, label) in pair.iter().enumerate() {
            let center = Rect::centered([895, 1000][column], [501, 549, 597, 645][row], 98, 38);
            canvas.gradient_rounded_rect(center, 3, 0x2A2C42, 0x1D1F30);
            let color = if row % 2 == 0 { TEXT_WHITE } else { TEXT_BLUE };
            canvas.text_centered(label, center.x + 49, center.y + 19, 22, color);
        }
    }
}

fn key_face(canvas: &mut Canvas, region: Rect, top: u32, bottom: u32) {
    canvas.rounded_rect(region, 6, KEY_EDGE);
    let inset = Rect {
        x: region.x + 2,
        y: region.y + 2,
        width: region.width - 4,
        height: region.height - 5,
    };
    canvas.gradient_rounded_rect(inset, 4, top, bottom);
    canvas.rounded_rect(
        Rect {
            x: inset.x + 4,
            y: inset.y + 2,
            width: inset.width - 8,
            height: 2,
        },
        1,
        mix(top, 0xFFFFFF, 7, 1),
    );
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let legend = (def.drow, def.dcol);
    match legend {
        (3, 0) => {
            key_face(canvas, region, POWER_KEY_TOP, POWER_KEY_BOTTOM);
            canvas.text_centered(
                "ON/OFF",
                region.x + region.width / 2,
                region.y + region.height / 2,
                24,
                0xFFFDF5,
            );
        }
        (3, 1) | (3, 2) | (3, 3) => {
            key_face(canvas, region, BLUE_KEY_TOP, BLUE_KEY_BOTTOM);
            match legend {
                (3, 1) => canvas.text_centered(
                    "求助",
                    region.x + region.width / 2,
                    region.y + region.height / 2,
                    28,
                    TEXT_WHITE,
                ),
                (3, 2) => {
                    canvas.text_centered(
                        "中 英 數",
                        region.x + region.width / 2,
                        region.y + region.height * 62 / 100,
                        24,
                        TEXT_WHITE,
                    );
                    canvas.text_centered(
                        "SHIFT",
                        region.x + region.width / 2,
                        region.y + region.height * 26 / 100,
                        16,
                        TEXT_RED,
                    );
                }
                _ => {
                    canvas.text_centered(
                        "跳出",
                        region.x + region.width * 42 / 100,
                        region.y + region.height * 42 / 100,
                        24,
                        TEXT_WHITE,
                    );
                    canvas.text_centered(
                        "AC",
                        region.x + region.width * 70 / 100,
                        region.y + region.height * 74 / 100,
                        20,
                        TEXT_RED,
                    );
                }
            }
        }
        (row, column) if row < 3 && (4..=6).contains(&column) => {
            // Blue numeric keys (7 8 9 / 4 5 6 / 1 2 3).
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            for y in (region.y + 3..region.y + region.height - 2).step_by(5) {
                canvas.line(region.x + 2, y, region.x + region.width - 2, y, 1, 0x4C5060);
            }
            let digit = match (row, column) {
                (0, 4) => "7",
                (0, 5) => "8",
                (0, 6) => "9",
                (1, 4) => "4",
                (1, 5) => "5",
                (1, 6) => "6",
                (2, 4) => "1",
                (2, 5) => "2",
                _ => "3",
            };
            canvas.text_centered(
                digit,
                region.x + region.width * 73 / 100,
                region.y + region.height * 62 / 100,
                46,
                TEXT_BLUE,
            );
        }
        (2, 7) => {
            // Up triangle with its minus sub-label.
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            outline_arrow(canvas, region, (0, -1));
            canvas.text_centered(
                "-",
                region.x + region.width * 72 / 100,
                region.y + region.height * 74 / 100,
                20,
                TEXT_BLUE,
            );
        }
        (3, 6) | (3, 7) | (3, 8) => {
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            let direction = [(-1isize, 0isize), (0, 1), (1, 0)][(def.dcol - 6) as usize];
            outline_arrow(canvas, region, direction);
            let sub = ["=", "+", "M+"][(def.dcol - 6) as usize];
            canvas.text_centered(
                sub,
                region.x + region.width * 70 / 100,
                region.y + region.height * 74 / 100,
                20,
                TEXT_BLUE,
            );
        }
        (3, 4) => {
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered(
                "P",
                region.x + region.width * 20 / 100,
                region.y + region.height * 29 / 100,
                32,
                TEXT_WHITE,
            );
            canvas.text_centered(
                "0",
                region.x + region.width * 73 / 100,
                region.y + region.height * 66 / 100,
                46,
                TEXT_BLUE,
            );
        }
        (3, 5) => {
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered(
                "-",
                region.x + region.width * 70 / 100,
                region.y + region.height * 28 / 100,
                20,
                TEXT_RED,
            );
            canvas.text_centered(
                "·",
                region.x + region.width / 2,
                region.y + region.height * 62 / 100,
                46,
                TEXT_BLUE,
            );
        }
        (2, 8) => {
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            canvas.text_centered(
                "輸入",
                region.x + region.width * 40 / 100,
                region.y + region.height * 42 / 100,
                24,
                TEXT_WHITE,
            );
            canvas.text_centered(
                "M-",
                region.x + region.width * 72 / 100,
                region.y + region.height * 74 / 100,
                20,
                TEXT_BLUE,
            );
        }
        _ => {
            key_face(canvas, region, KEY_TOP, KEY_BOTTOM);
            let (main, sup, sub) = legends(def);
            if legend == (0, 8) {
                let (x, y) = (region.x + 85, region.y + 18);
                canvas.ellipse(x, y, 10, 6, TEXT_RED);
                canvas.ellipse(x, y + 1, 6, 4, KEY_TOP);
                canvas.line(x - 9, y - 7, x + 9, y - 7, 3, TEXT_RED);
            }
            canvas.text_centered(
                main,
                region.x + region.width * 20 / 100,
                region.y + region.height * 29 / 100,
                36,
                TEXT_WHITE,
            );
            if let Some(sup) = sup {
                canvas.text_centered(
                    sup,
                    region.x + region.width * 72 / 100,
                    region.y + region.height * 28 / 100,
                    16,
                    TEXT_RED,
                );
            }
            if let Some(sub) = sub {
                canvas.text_centered(
                    sub,
                    region.x + region.width * 72 / 100,
                    region.y + region.height * 72 / 100,
                    if main == "V" { 32 } else { 20 },
                    if main == "V" { TEXT_RED } else { TEXT_BLUE },
                );
            }
        }
    }
}

/// Letter key legend: face letter, red superscript and blue sub-label.
fn legends(def: &KeyDef) -> (&'static str, Option<&'static str>, Option<&'static str>) {
    match (def.drow, def.dcol) {
        (0, 0) => ("Q", Some("sin⁻¹"), Some("sin")),
        (0, 1) => ("W", Some("cos⁻¹"), Some("cos")),
        (0, 2) => ("E", Some("tan⁻¹"), Some("tan")),
        (0, 3) => ("R", Some("hyp"), Some("%")),
        (0, 7) => ("I", Some("#"), Some("÷")),
        (0, 8) => ("O", None, Some("Mc")),
        (1, 0) => ("A", Some("10ˣ"), Some("log")),
        (1, 1) => ("S", Some("eˣ"), Some("ln")),
        (1, 2) => ("D", Some("x²"), Some("√x")),
        (1, 3) => ("F", Some("1/x"), Some("+/−")),
        (1, 7) => ("K", Some("*"), Some("×")),
        (1, 8) => ("L", Some("?"), Some("MR")),
        (2, 0) => ("Z", Some("ʸ√x"), Some("xʸ")),
        (2, 1) => ("X", Some("x!"), Some("π")),
        (2, 2) => ("C", Some("° ' \""), Some("EXP")),
        (2, 3) => ("V", None, Some("C")),
        _ => (def.label, None, None),
    }
}

fn outline_arrow(canvas: &mut Canvas, rect: Rect, dir: (isize, isize)) {
    let (x, y) = (rect.x + 23, rect.y + 22);
    canvas.triangle(x, y, 16, dir, TEXT_RED);
    canvas.triangle(x, y, 13, dir, KEY_TOP);
}
