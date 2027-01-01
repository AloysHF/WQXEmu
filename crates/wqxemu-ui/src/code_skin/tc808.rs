//! TC808 code-drawn device skin: red frame, silver shell and pale blue
//! rounded keycaps.

use wqxemu_core::KeyDef;

use super::{draw_gradient_button, Canvas, Rect, SZ_INFO, SZ_KEY};

const COLUMNS: [usize; 10] = [119, 213, 307, 401, 495, 589, 683, 778, 872, 966];
const ROWS: [usize; 4] = [1067, 1152, 1238, 1323];
const YELLOW_X: [usize; 6] = [401, 495, 589, 683, 778, 872];
const FKEY_X: [usize; 4] = [504, 598, 691, 784];
const YELLOW_LABELS: [&str; 7] = ["英汉", "剑桥", "新华", "辞库", "学习", "网络", "目录"];
const CATEGORY_LABELS: [&str; 6] = ["汉英", "计算", "时间", "娱乐", "助理", "系统"];
const FKEY_CAPTIONS: [&str; 4] = ["F1 插入", "F2 删除", "F3 查找", "F4 修改"];
const LCD_LABELS: [&str; 4] = ["同反义", "相关字", "辨析", "例句"];
const LCD_LABEL_Y: [usize; 4] = [182, 216, 250, 285];
const PILL_LABELS: [&str; 6] = ["同反义", "相关字", "辨析", "例句", "美式发音", "英式发音"];
const PILL_Y: [usize; 6] = [182, 216, 250, 285, 320, 354];

const LCD_BG: u32 = 0x6B7665;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => Some(Rect::centered(YELLOW_X[col as usize], 977, 73, 45)),
        (0, 6) => Some(Rect::centered(971, 977, 73, 45)),
        (1, col @ 2..=5) => Some(Rect::centered(FKEY_X[col as usize - 2], 594, 72, 46)),
        (1, 8) => Some(Rect::centered(208, 594, 72, 48)),
        (1, 9) => Some(Rect::centered(210, 977, 73, 45)),
        (row @ 2..=5, col @ 0..=9) => Some(Rect::centered(
            COLUMNS[col as usize],
            ROWS[(row - 2) as usize],
            72,
            62,
        )),
        _ => None,
    }
}

fn rounded_key(canvas: &mut Canvas, region: Rect, border: u32, top: u32, bottom: u32) -> Rect {
    draw_gradient_button(canvas, region, 11, border, top, bottom)
}

pub(super) fn draw(canvas: &mut Canvas, _screen: Rect, layout: &[KeyDef]) {
    // Lower silver shell first, then the red-framed upper cover.
    canvas.gradient_rounded_rect(
        Rect {
            x: 53,
            y: 710,
            width: 980,
            height: 723,
        },
        30,
        0xE9E7E7,
        0xEBE8E7,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 49,
            y: 0,
            width: 988,
            height: 650,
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
        0xB8B8BE,
        0xBEBFC4,
    );
    canvas.rounded_rect(
        Rect {
            x: 70,
            y: 32,
            width: 944,
            height: 588,
        },
        14,
        0xBCBDC2,
    );
    // Top latch.
    canvas.rounded_rect(Rect::centered(548, 4, 72, 30), 12, 0xE4E4E6);
    canvas.rounded_rect(Rect::centered(548, 8, 40, 14), 5, 0xB0B2B6);

    canvas.text_centered("全真人发音", 202, 48, 24, 0x2A2C30);

    // LCD recess with the printed label margin.
    let panel = Rect {
        x: 141,
        y: 83,
        width: 803,
        height: 369,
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
        let rect = Rect::centered(978, PILL_Y[index], 82, 28);
        canvas.rounded_rect(rect, 3, 0x394359);
        canvas.text_centered(
            label,
            rect.x + rect.width / 2,
            rect.y + rect.height / 2,
            if label.chars().count() > 4 { 14 } else { 16 },
            0xF0F2F6,
        );
    }

    // Number strip under the screen.
    let strip = Rect::centered(541, 484, 610, 34);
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
            291 + ((number - 1) * 63) as usize,
            484,
            SZ_INFO,
            0x1C1E22,
        );
    }

    // Upper-shell buttons: power and F1-F4.
    canvas.text_centered("ON/OFF", 208, 549, SZ_KEY, 0x2A2C30);
    draw_upper_button(canvas, Rect::centered(208, 594, 72, 48));
    for (index, caption) in FKEY_CAPTIONS.iter().enumerate() {
        canvas.text_centered(caption, FKEY_X[index], 549, SZ_KEY, 0x2A2C30);
        draw_upper_button(canvas, Rect::centered(FKEY_X[index], 594, 72, 46));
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
        0xFCFCFE,
    );
    canvas.rounded_rect(
        Rect {
            x: inset.x + 10,
            y: inset.y + 7,
            width: inset.width - 20,
            height: inset.height - 14,
        },
        3,
        0xAFB1B5,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    super::barrel(
        canvas,
        Rect::centered(543, 667, 741, 20),
        5,
        0x721212,
        0xFF5050,
    );
    for x in [89, 997] {
        super::barrel(
            canvas,
            Rect::centered(x, 676, 80, 54),
            8,
            0x827F7F,
            0xFFFFFF,
        );
    }
    for x in [199, 887] {
        super::barrel(
            canvas,
            Rect::centered(x, 676, 145, 57),
            19,
            0x720303,
            0xF7191E,
        );
    }
    super::barrel(
        canvas,
        Rect::centered(369, 674, 164, 34),
        3,
        0x918786,
        0xFFFFFF,
    );
}

fn draw_lower_cover(canvas: &mut Canvas, layout: &[KeyDef]) {
    // Speaker grille.
    for row in 0..9 {
        canvas.dot_grid((136, 744 + row * 177 / 10), 16, 1, 19, 5, 0x58585D);
    }
    canvas.rounded_rect(Rect::centered(543, 1402, 110, 26), 3, 0x8E8480);
    canvas.rounded_rect(Rect::centered(543, 1402, 100, 18), 2, 0x241C18);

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
            Rect::centered(x, 977, 73, 45),
            12,
            0x8A3A5E,
            0xFAB0D6,
            0xE87FB4,
        );
        canvas.text_centered(label, x, 977, 20, 0x3A1626);
    }
    // Reset pinhole.
    canvas.text_centered("RESET", 305, 964, SZ_KEY, 0x2A2C30);
    canvas.circle(305, 993, 9, 0x16171A);

    // Yellow shortcut keys with category captions.
    for (index, x) in YELLOW_X.iter().enumerate() {
        canvas.text_centered(CATEGORY_LABELS[index], *x, 937, SZ_KEY, 0x2A2C30);
    }
    for (index, x) in YELLOW_X.iter().chain([971usize].iter()).enumerate() {
        let region = Rect::centered(*x, 977, 73, 45);
        draw_gradient_button(canvas, region, 12, 0x2A2C30, 0xF8E4A2, 0xDEC060);
        canvas.text_centered(YELLOW_LABELS[index], *x, 977, 20, 0x1A1C20);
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
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    if (def.drow, def.dcol) == (3, 9) {
        rounded_key(canvas, region, 0x382034, 0xF9B4D8, 0xE98BAE);
        let (x, y) = (region.x + region.width / 2, region.y + region.height / 2);
        canvas.text_centered("输入", x - 4, y - 7, 20, 0x2D1724);
        canvas.text_centered("MR", x + 11, y + 13, 16, 0x223582);
    } else {
        rounded_key(canvas, region, 0x1B1E25, 0xEBFBFC, 0xAFD3DB);
        super::tc1000::tc808_legend(canvas, def, region);
    }
}
