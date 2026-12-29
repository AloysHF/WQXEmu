//! TC808 code-drawn device skin: red frame, silver shell and pale blue
//! rounded keycaps.

use wqxemu_core::KeyDef;

use super::{draw_gradient_button, Canvas, Rect, SZ_INFO, SZ_KEY, SZ_LOGO, SZ_TAG, SZ_TEXT, WHITE};

const COLUMNS: [usize; 10] = [114, 210, 305, 400, 496, 590, 686, 781, 876, 972];
const ROWS: [usize; 4] = [1076, 1163, 1249, 1335];
const YELLOW_X: [usize; 6] = [400, 495, 591, 686, 781, 876];
const FKEY_X: [usize; 4] = [504, 598, 693, 787];
const YELLOW_LABELS: [&str; 7] = ["英汉", "剑桥", "新华", "辞库", "学习", "网络", "目录"];
const CATEGORY_LABELS: [&str; 6] = ["汉英", "计算", "时间", "娱乐", "助理", "系统"];
const FKEY_CAPTIONS: [&str; 4] = ["F1 插入", "F2 删除", "F3 查找", "F4 修改"];
const LCD_LABELS: [&str; 4] = ["同反义", "相关字", "辨析", "例句"];
const LCD_LABEL_Y: [usize; 4] = [182, 216, 250, 285];
const PILL_LABELS: [&str; 6] = ["同反义", "相关字", "辨析", "例句", "美式发音", "英式发音"];
const PILL_Y: [usize; 6] = [182, 216, 250, 285, 320, 354];

const LCD_BG: u32 = 0x687463;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => Some(Rect::centered(YELLOW_X[col as usize], 986, 78, 46)),
        (0, 6) => Some(Rect::centered(971, 986, 78, 46)),
        (1, col @ 2..=5) => Some(Rect::centered(FKEY_X[col as usize - 2], 596, 84, 46)),
        (1, 8) => Some(Rect::centered(205, 594, 84, 48)),
        (1, 9) => Some(Rect::centered(210, 987, 78, 46)),
        (row @ 2..=5, col @ 0..=9) => Some(Rect::centered(
            COLUMNS[col as usize],
            ROWS[(row - 2) as usize],
            78,
            70,
        )),
        _ => None,
    }
}

fn rounded_key(canvas: &mut Canvas, region: Rect, border: u32, top: u32, bottom: u32) -> Rect {
    draw_gradient_button(canvas, region, 15, border, top, bottom)
}

pub(super) fn draw(canvas: &mut Canvas, _screen: Rect, layout: &[KeyDef]) {
    // Lower silver shell first, then the red-framed upper cover.
    canvas.gradient_rounded_rect(
        Rect {
            x: 44,
            y: 708,
            width: 998,
            height: 740,
        },
        30,
        0xEFEEEE,
        0xD8D6D7,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 42,
            y: 0,
            width: 1002,
            height: 652,
        },
        30,
        0xD22424,
        0x9C0C0C,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 56,
            y: 18,
            width: 972,
            height: 616,
        },
        18,
        0xDBDCE0,
        0xBEC0C6,
    );
    canvas.rounded_rect(
        Rect {
            x: 70,
            y: 32,
            width: 944,
            height: 588,
        },
        14,
        super::mix(0xDBDCE0, 0xFFFFFF, 1, 1),
    );
    // Top latch.
    canvas.rounded_rect(Rect::centered(548, 4, 72, 30), 12, 0xE4E4E6);
    canvas.rounded_rect(Rect::centered(548, 8, 40, 14), 5, 0xB0B2B6);

    canvas.text_centered("全真人发音", 202, 48, 24, 0x2A2C30);

    // LCD recess with the printed label margin.
    let panel = Rect {
        x: 141,
        y: 89,
        width: 802,
        height: 362,
    };
    canvas.rounded_rect(
        Rect {
            x: panel.x - 12,
            y: panel.y - 12,
            width: panel.width + 24,
            height: panel.height + 24,
        },
        20,
        0xC2C4C8,
    );
    canvas.rounded_rect(
        Rect {
            x: panel.x - 4,
            y: panel.y - 4,
            width: panel.width + 8,
            height: panel.height + 8,
        },
        14,
        0x22262A,
    );
    canvas.rounded_rect(panel, 10, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: panel.x + 6,
            y: panel.y + 2,
            width: panel.width - 12,
            height: 6,
        },
        3,
        super::mix(LCD_BG, 0x000000, 5, 1),
    );

    for (index, _label) in LCD_LABELS.iter().enumerate() {
        canvas.text_centered(
            &format!("F{}", index + 1),
            916,
            LCD_LABEL_Y[index],
            SZ_KEY,
            0x2A2E32,
        );
    }
    for (index, label) in PILL_LABELS.iter().enumerate() {
        let rect = Rect::centered(984, PILL_Y[index], 88, 32);
        canvas.rounded_rect(
            Rect {
                x: rect.x + 2,
                y: rect.y + 3,
                ..rect
            },
            6,
            0x1A2A40,
        );
        canvas.rounded_rect(rect, 6, 0x2E4668);
        canvas.text_centered(
            label,
            rect.x + rect.width / 2,
            rect.y + rect.height / 2,
            if label.chars().count() > 4 { 14 } else { 16 },
            0xF0F2F6,
        );
    }

    // Number strip under the screen.
    let strip = Rect::centered(541, 490, 622, 34);
    canvas.rounded_rect(strip, 8, 0xD8D8DC);
    canvas.rounded_rect(
        Rect {
            x: strip.x,
            y: strip.y,
            width: strip.width,
            height: strip.height - 3,
        },
        8,
        0xF4F3F2,
    );
    for number in 1..=9 {
        canvas.text_centered(
            &number.to_string(),
            283 + ((number - 1) * 69) as usize,
            490,
            SZ_INFO,
            0x1C1E22,
        );
    }

    // Upper-shell buttons: power and F1-F4.
    canvas.text_centered("ON/OFF", 205, 549, SZ_KEY, 0x2A2C30);
    draw_upper_button(canvas, Rect::centered(205, 594, 84, 48));
    for (index, caption) in FKEY_CAPTIONS.iter().enumerate() {
        canvas.text_centered(caption, FKEY_X[index], 549, SZ_KEY, 0x2A2C30);
        draw_upper_button(canvas, Rect::centered(FKEY_X[index], 596, 84, 46));
    }

    draw_hinge(canvas);
    draw_lower_cover(canvas, layout);
}

fn draw_upper_button(canvas: &mut Canvas, region: Rect) {
    let inset = draw_gradient_button(canvas, region, 8, 0x2A2C30, 0xF4F4F6, 0xC4C6CA);
    // Recessed inner plate.
    canvas.rounded_rect(
        Rect {
            x: inset.x + 8,
            y: inset.y + 5,
            width: inset.width - 16,
            height: inset.height - 10,
        },
        4,
        0xCBCDCF,
    );
    canvas.rounded_rect(
        Rect {
            x: inset.x + 10,
            y: inset.y + 7,
            width: inset.width - 20,
            height: 6,
        },
        3,
        0x9EA2A6,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    for x in [82, 1004] {
        canvas.gradient_rounded_rect(Rect::centered(x, 672, 88, 52), 24, 0xE6E6E8, 0x9E9EA2);
    }
    for x in [190, 896] {
        canvas.gradient_rounded_rect(Rect::centered(x, 672, 172, 54), 26, 0xD82828, 0x980C0C);
        canvas.rounded_rect(Rect::centered(x, 660, 128, 8), 4, 0xEC5656);
    }
    canvas.gradient_rounded_rect(Rect::centered(550, 672, 600, 30), 14, 0xECECEE, 0xAEAEB2);
    canvas.rounded_rect(Rect::centered(550, 664, 540, 5), 2, 0xFFFFFF);
}

fn draw_lower_cover(canvas: &mut Canvas, layout: &[KeyDef]) {
    // Speaker grille.
    canvas.dot_grid((134, 762), 21, 10, 14, 4, 0x56585C);

    canvas.text_centered("文曲星", 862, 798, 34, 0xE8AE38);
    canvas.text_centered("www.ggv.com.cn", 575, 872, 20, 0x6E6E72);
    canvas.text_centered("数码辞典 TC808", 900, 868, 20, 0x6E6E72);
    canvas.rounded_rect(
        Rect {
            x: 70,
            y: 921,
            width: 946,
            height: 2,
        },
        1,
        0xC8C8CC,
    );

    // Pink pronunciation keys (英音 carries the NET layout key).
    for (x, label) in [(115usize, "美音"), (210usize, "英音")] {
        draw_gradient_button(
            canvas,
            Rect::centered(x, 987, 78, 46),
            12,
            0x8A3A5E,
            0xFAB0D6,
            0xE87FB4,
        );
        canvas.text_centered(label, x, 987, 20, 0x3A1626);
    }
    // Reset pinhole.
    canvas.text_centered("RESET", 305, 952, SZ_KEY, 0x2A2C30);
    canvas.circle(305, 994, 9, 0x16171A);

    // Yellow shortcut keys with category captions.
    for (index, x) in YELLOW_X.iter().enumerate() {
        canvas.text_centered(CATEGORY_LABELS[index], *x, 948, SZ_KEY, 0x2A2C30);
    }
    for (index, x) in YELLOW_X.iter().chain([971usize].iter()).enumerate() {
        let region = Rect::centered(*x, 986, 78, 46);
        draw_gradient_button(canvas, region, 12, 0x2A2C30, 0xF8E4A2, 0xDEC060);
        canvas.text_centered(YELLOW_LABELS[index], *x, 986, 16, 0x1A1C20);
    }

    for def in layout {
        let Some(region) = key_region(def) else {
            continue;
        };
        if def.drow < 2 {
            continue;
        }
        draw_key(canvas, def, region);
    }

    // Captions above the bottom key row.
    for (label, x, size) in [
        ("SHIFT", 207, SZ_TEXT),
        ("反查", 267, SZ_TEXT),
        ("CAPS", 331, SZ_TEXT),
        ("续查", 512, SZ_TEXT),
        ("−", 578, SZ_TEXT),
        ("√", 638, SZ_TEXT),
    ] {
        canvas.text_centered(label, x, 1291, size, 0x24262A);
    }
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let is_pink = matches!((def.drow, def.dcol), (3, 9));
    if is_pink {
        draw_gradient_button(canvas, region, 15, 0x8A3A5E, 0xFAB0D6, 0xE87FB4);
        canvas.text_centered(
            "输入",
            region.x + region.width / 2,
            region.y + region.height * 42 / 100,
            20,
            0x3A1626,
        );
        canvas.text_centered(
            "MR",
            region.x + region.width * 72 / 100,
            region.y + region.height * 72 / 100,
            SZ_TEXT,
            0x2F60B0,
        );
        return;
    }

    rounded_key(canvas, region, 0x3A3E42, 0xE9F7FA, 0xC9E6EB);

    if let Some(number) = numeric_legend(def) {
        draw_numeric(canvas, def, region, number);
        return;
    }
    if let Some(direction) = arrow_direction(def.label) {
        draw_arrow(canvas, region, def.label, direction);
        return;
    }

    let label = main_label(def);
    let label_color = if matches!((def.drow, def.dcol), (5, 0)) {
        0xD83A48
    } else {
        0x22262A
    };
    let sub = sublabel(def);
    let label_x = if sub.is_some() {
        region.x + region.width * 34 / 100
    } else {
        region.x + region.width / 2
    };
    canvas.text_centered(
        label,
        label_x,
        region.y + region.height / 2,
        if label.chars().any(|ch| ch as u32 > 0x7F) {
            SZ_INFO
        } else {
            SZ_LOGO
        },
        label_color,
    );
    if let Some((text, red)) = sub {
        canvas.text_centered(
            text,
            region.x + region.width * 70 / 100,
            region.y + region.height * 70 / 100,
            SZ_TEXT,
            if red { 0xC8303C } else { 0x2F60B0 },
        );
    }
    if let Some(sup) = superscript(def) {
        canvas.text_centered(
            sup,
            region.x + region.width / 2,
            region.y - 8,
            SZ_KEY,
            0x24262A,
        );
    }
}

fn draw_numeric(canvas: &mut Canvas, def: &KeyDef, region: Rect, number: &'static str) {
    let segment = Rect {
        x: region.x + region.width * 44 / 100,
        y: region.y + 8,
        width: region.width * 48 / 100,
        height: region.height - 16,
    };
    canvas.gradient_rounded_rect(segment, segment.height / 2, 0x2E68BE, 0x1A4A8E);
    let left = match (def.drow, def.dcol) {
        (5, 4) => "符号",
        (5, 5) => "·",
        _ => def.label,
    };
    let left_size = if left.chars().any(|ch| ch as u32 > 0x7F) {
        SZ_TEXT
    } else {
        SZ_LOGO
    };
    canvas.text_centered(
        left,
        region.x + region.width * 26 / 100,
        region.y + region.height / 2,
        left_size,
        0x22262A,
    );
    canvas.text_centered(
        number,
        segment.x + segment.width / 2,
        region.y + region.height / 2,
        SZ_LOGO,
        WHITE,
    );
}

fn draw_arrow(canvas: &mut Canvas, region: Rect, label: &str, direction: (isize, isize)) {
    let mark = match label {
        "PGUP" => "税",
        "UP" => "−",
        "PGDN" => "M−",
        "DN" => "+",
        "RT" => "M+",
        _ => "",
    };
    let center_x = region.x + region.width / 2;
    let center_y = region.y + region.height / 2;
    let arrow_x = if mark.is_empty() {
        center_x as isize
    } else {
        center_x as isize - 10
    };
    canvas.triangle(arrow_x.max(0) as usize, center_y, 12, direction, 0xD03A54);
    if !mark.is_empty() {
        let size = if mark.chars().any(|ch| ch as u32 > 0x7F) {
            16
        } else {
            SZ_TAG
        };
        canvas.text_centered(
            mark,
            region.x + region.width / 2 + 18,
            center_y + 2,
            size,
            0x22262A,
        );
    }
}

fn numeric_legend(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (2, 4..=6) => Some(["7", "8", "9"][(def.dcol - 4) as usize]),
        (3, 4..=6) => Some(["4", "5", "6"][(def.dcol - 4) as usize]),
        (4, 4..=6) => Some(["1", "2", "3"][(def.dcol - 4) as usize]),
        (5, 4) => Some("0"),
        (5, 5) => Some("•"),
        _ => None,
    }
}

fn arrow_direction(label: &str) -> Option<(isize, isize)> {
    match label {
        "LT" => Some((-1, 0)),
        "RT" => Some((1, 0)),
        "UP" | "PGUP" => Some((0, -1)),
        "DN" | "PGDN" => Some((0, 1)),
        _ => None,
    }
}

fn main_label(def: &KeyDef) -> &'static str {
    match (def.drow, def.dcol) {
        (3, 9) => "输入",
        (5, 0) => "求助",
        (5, 1) => "中英数",
        (5, 2) => "输入法",
        (5, 3) => "跳出",
        (5, 4) => "符号",
        (5, 6) => "空格",
        _ => def.label,
    }
}

fn sublabel(def: &KeyDef) -> Option<(&'static str, bool)> {
    match (def.drow, def.dcol) {
        (2, 0) => Some(("sin", false)),
        (2, 1) => Some(("cos", false)),
        (2, 2) => Some(("tan", false)),
        (2, 3) => Some(("1/x", false)),
        (2, 7) => Some(("%", false)),
        (2, 8) => Some(("÷", false)),
        (2, 9) => Some(("MC", false)),
        (3, 0) => Some(("log", false)),
        (3, 1) => Some(("ln", false)),
        (3, 2) => Some(("xʸ", false)),
        (3, 3) => Some(("√", false)),
        (3, 7) => Some(("±", false)),
        (3, 8) => Some(("×", false)),
        (4, 0) => Some(("(", false)),
        (4, 1) => Some(("π", false)),
        (4, 2) => Some(("EXP", false)),
        (4, 3) => Some(("c", true)),
        (5, 3) => Some(("AC", true)),
        (5, 6) => Some(("=", false)),
        _ => None,
    }
}

fn superscript(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (2, 0) => Some("sin⁻¹"),
        (2, 1) => Some("cos⁻¹"),
        (2, 2) => Some("tan⁻¹"),
        (2, 3) => Some("hyp"),
        (2, 8) => Some("#"),
        (3, 0) => Some("10ˣ"),
        (3, 1) => Some("eˣ"),
        (3, 2) => Some("ʸ√x"),
        (3, 3) => Some("x²"),
        (3, 7) => Some("?"),
        (3, 8) => Some("*"),
        (3, 9) => Some("MR"),
        (4, 0) => Some(")"),
        (4, 1) => Some("X!"),
        (4, 2) => Some("°"),
        _ => None,
    }
}
