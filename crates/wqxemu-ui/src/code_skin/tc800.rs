//! TC800 code-drawn device skin: silver body with yellow-striped lid,
//! 16-gray LCD, blue number pills, white QWERTY keys and orange action row.

use wqxemu_core::KeyDef;

use super::{draw_gradient_button, Canvas, Rect, SZ_INFO, SZ_LOGO, SZ_NUM, SZ_TEXT, WHITE};

const LCD_BG: u32 = 0x6B7665;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let rect = match (def.drow, def.dcol) {
        // Column 0: top shortcut cluster and power.
        (0, 0) => Rect::centered(334, 845, 66, 46),
        (1, 0) => Rect::centered(334, 780, 66, 46),
        (2, 0) => Rect::centered(436, 779, 69, 46),
        (3, 0) => Rect::centered(536, 779, 69, 46),
        (4, 0) => Rect::centered(634, 779, 69, 46),
        (5, 0) => Rect::centered(732, 779, 69, 46),
        (6, 0) => Rect::centered(88, 1300, 80, 64),
        (7, 0) => Rect::centered(222, 811, 80, 54),
        // Column 1: F1-F4 and 1-4.
        (row @ 0..=3, 1) => Rect::centered([436, 535, 634, 732][row as usize], 845, 66, 42),
        (row @ 4..=7, 1) => Rect::centered([128, 220, 312, 406][row as usize - 4], 908, 71, 44),
        // Column 2: 5-0, Q, W.
        (row @ 0..=5, 2) => {
            Rect::centered([498, 590, 682, 775, 867, 959][row as usize], 908, 71, 44)
        }
        (6, 2) => Rect::centered(88, 996, 74, 65),
        (7, 2) => Rect::centered(180, 996, 74, 65),
        // Column 3: E-P.
        (row @ 0..=7, 3) => Rect::centered(
            [270, 360, 450, 540, 630, 722, 812, 902][row as usize],
            996,
            74,
            65,
        ),
        // Column 4: A-K.
        (row @ 0..=7, 4) => Rect::centered(
            [88, 180, 270, 360, 450, 540, 630, 722][row as usize],
            1096,
            74,
            65,
        ),
        // Column 5: L, ., Z-N.
        (0, 5) => Rect::centered(812, 1096, 74, 65),
        (1, 5) => Rect::centered(902, 1096, 74, 65),
        (row @ 2..=7, 5) => Rect::centered(
            [88, 180, 270, 360, 450, 540][row as usize - 2],
            1196,
            74,
            65,
        ),
        // Column 6: M, -, orange row keys, F-key area pronunciation key.
        (0, 6) => Rect::centered(630, 1196, 74, 65),
        (1, 6) => Rect::centered(722, 1196, 74, 65),
        (2, 6) => Rect::centered(378, 1300, 84, 64),
        (3, 6) => Rect::centered(282, 1300, 78, 64),
        (4, 6) => Rect::centered(864, 810, 78, 56),
        (5, 6) => Rect::centered(186, 1300, 78, 64),
        (6, 6) => Rect::centered(476, 1300, 78, 64),
        (7, 6) => Rect::centered(572, 1300, 78, 64),
        // Column 7: enter, navigation, page keys and help.
        (0, 7) => Rect::centered(688, 1300, 116, 64),
        (1, 7) => Rect::centered(882, 1246, 64, 62),
        (2, 7) => Rect::centered(882, 1382, 64, 62),
        (3, 7) => Rect::centered(814, 1313, 64, 62),
        (4, 7) => Rect::centered(949, 1313, 64, 62),
        (5, 7) => Rect::centered(992, 1096, 72, 66),
        (6, 7) => Rect::centered(992, 1194, 72, 62),
        (7, 7) => Rect::centered(992, 996, 74, 65),
        _ => return None,
    };
    Some(rect)
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_shell(canvas, screen);
    draw_keyboard(canvas, layout);
}

fn draw_shell(canvas: &mut Canvas, screen: Rect) {
    // Outer silver frame.
    for (n, col) in [
        (0, 0xC5BCB6),
        (5, 0xE7E6E5),
        (12, 0x766E66),
        (16, 0x332E28),
        (20, 0xF1E6D4),
    ] {
        canvas.rounded_rect(
            Rect::centered(543, 332, 1045 - 2 * n, 664 - 2 * n),
            48 - n,
            col,
        );
    }
    for col in 0..48 {
        let x = 56 + col * 21;
        let h = if (92..997).contains(&x) { 53 } else { 617 };
        canvas.gradient_rounded_rect(Rect::centered(x, 21 + h / 2, 15, h), 1, 0xF1D48D, 0xF9DB90);
        if h == 53 {
            canvas.rounded_rect(Rect::centered(x, 605, 15, 77), 1, 0xF9DC96);
        }
    }
    super::barrel(
        canvas,
        Rect::centered(545, 22, 78, 35),
        5,
        0x564735,
        0xFFFFFF,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 22,
            y: screen.y - 22,
            width: screen.width + 44,
            height: screen.height + 44,
        },
        10,
        0xD2C7B9,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 14,
            y: screen.y - 14,
            width: screen.width + 28,
            height: screen.height + 28,
        },
        8,
        0xF6EFE1,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 4,
            y: screen.y - 4,
            width: screen.width + 8,
            height: screen.height + 8,
        },
        10,
        0x232528,
    );
    super::nc_glass(canvas, screen, 0x6D7868, LCD_BG);
    canvas.text_centered_bold("文曲星", 205, 54, 48, 0xC42026);
    canvas.text_centered_bold("www.ggv.com.cn", 403, 65, 24, 0x2A2A2A);

    for (label, y) in [("同反义", 268), ("相关", 308), ("辨析", 348), ("例句", 388)] {
        if label == "同反义" {
            canvas.text_centered_bold(label, 75, y + 6, 20, 0x24262A);
        } else {
            for (i, ch) in label.chars().enumerate() {
                canvas.text_centered_bold(&ch.to_string(), 58 + 36 * i, y + 6, 20, 0x24262A);
            }
        }
    }

    for (index, x) in [257usize, 323, 390, 456, 522, 588, 654, 720, 786, 852]
        .into_iter()
        .enumerate()
    {
        canvas.rounded_rect(Rect::centered(x, 573, 24, 24), 6, 0x16171A);
        let digit = if index == 9 {
            "0".to_owned()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&digit, x, 574, 20, WHITE);
    }
    canvas.text_centered_bold("TC", 959, 568, 36, 0xC42026);
    canvas.text_centered_bold("800", 1014, 574, 28, 0x1E1E20);

    // Lower silver cover.
    canvas.gradient_rounded_rect(
        Rect {
            x: 30,
            y: 715,
            width: 1026,
            height: 718,
        },
        48,
        0xE1DCD8,
        0xD5CFCA,
    );
    draw_hinge(canvas);
    super::barrel(
        canvas,
        Rect::centered(543, 1437, 136, 20),
        6,
        0x7D756F,
        0xEFEFEF,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    super::barrel(
        canvas,
        Rect::centered(543, 711, 926, 42),
        9,
        0x504940,
        0xE4DCD5,
    );
    for x in [118, 970] {
        super::barrel(
            canvas,
            Rect::centered(x, 681, 194, 58),
            21,
            0x60554D,
            0xFFFFFF,
        );
    }
    for x in [244, 848] {
        super::barrel(
            canvas,
            Rect::centered(x, 681, 86, 68),
            4,
            0x89827B,
            0xF1ECEA,
        );
    }
    super::barrel(
        canvas,
        Rect::centered(547, 681, 522, 67),
        5,
        0x08080A,
        0x29292D,
    );
}
fn draw_keyboard(canvas: &mut Canvas, layout: &[KeyDef]) {
    for x in [72, 95, 119, 142, 942, 965, 988, 1011] {
        for y in [789, 846] {
            canvas.rounded_rect(Rect::centered(x, y, 12, 46), 6, 0x292932);
        }
    }
    for (label, x) in [("汉英", 436), ("学习", 536), ("词库", 634), ("娱乐", 732)] {
        canvas.text_centered_bold(label, x + 33, 743, 20, 0x2A2E32);
    }
    for (label, x) in [("插入", 436), ("删除", 533), ("查找", 632), ("修改", 730)] {
        canvas.text_centered_bold(label, x + 33, 811, 20, 0x55585C);
    }
    for (label, x) in [("Caps", 88), ("续查", 197), ("反查", 294), ("=", 700)] {
        canvas.text_centered_bold(label, x, 1251, 20, 0x55585C);
    }
    canvas.circle(808, 1190, 12, 0x1A1A1C);
    canvas.text_centered_bold("RESET", 872, 1190, SZ_TEXT, 0x55585C);

    // Interface slot at the bottom edge.
    canvas.rounded_rect(Rect::centered(543, 1404, 98, 42), 8, 0x9A9A9E);
    canvas.rounded_rect(Rect::centered(543, 1404, 90, 32), 6, 0x3A3A3E);

    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    match (def.drow, def.dcol) {
        // Top shortcut cluster.
        (0, 0) => white_pill(canvas, region, "目录", 20),
        (1, 0) => white_pill(canvas, region, "网络", 20),
        (2, 0) => dark_pill(canvas, region, "英汉"),
        (3, 0) => dark_pill(canvas, region, "剑桥"),
        (4, 0) => dark_pill(canvas, region, "新华"),
        (5, 0) => dark_pill(canvas, region, "时间"),
        (6, 0) => {
            orange_key(canvas, region, "Shift", 24);
        }
        (7, 0) => {
            draw_gradient_button(canvas, region, 13, 0x191625, 0xF5A8CC, 0xE27FB0);
            canvas.text_centered_bold(
                "开关",
                region.x + region.width / 2,
                region.y + region.height / 2,
                20,
                0x3A1626,
            );
        }
        (row @ 0..=3, 1) => {
            draw_gradient_button(canvas, region, 21, 0x2A2C30, 0xFAF9F2, 0xDCDAD0);
            canvas.text_centered_bold(
                &format!("F{}", row + 1),
                region.x + region.width / 2,
                region.y + region.height / 2,
                SZ_INFO,
                0x22262A,
            );
        }
        (row @ 4..=7, 1) => blue_pill(canvas, region, ["1", "2", "3", "4"][row as usize - 4]),
        (row @ 0..=5, 2) => blue_pill(canvas, region, ["5", "6", "7", "8", "9", "0"][row as usize]),
        (4, 6) => {
            draw_gradient_button(canvas, region, 13, 0x191625, 0xFFA856, 0xC54818);
            canvas.text_centered_bold(
                "发音",
                region.x + region.width / 2,
                region.y + region.height / 2,
                20,
                WHITE,
            );
        }
        (1..=4, 7) => {
            draw_blue_nav(canvas, region);
            let direction = match def.drow {
                1 => (0isize, -1isize),
                2 => (0, 1),
                3 => (-1, 0),
                _ => (1, 0),
            };
            canvas.triangle(
                region.x + region.width / 2,
                region.y + region.height / 2,
                13,
                direction,
                0x15386A,
            );
        }
        (5, 7) | (6, 7) => {
            draw_blue_nav(canvas, region);
            let cx = region.x + region.width / 2;
            let cy = region.y + region.height / 2;
            for y in [cy - 5, cy + 5] {
                let tip = if def.drow == 5 { y - 5 } else { y + 5 };
                canvas.line(cx - 14, 2 * y - tip, cx, tip, 5, 0x15386A);
                canvas.line(cx, tip, cx + 14, 2 * y - tip, 5, 0x15386A);
            }
        }
        _ => draw_letter_key(canvas, def, region),
    }
}

fn draw_letter_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let is_orange = matches!(
        (def.drow, def.dcol),
        (2, 6) | (3, 6) | (5, 6) | (6, 6) | (7, 6) | (0, 7)
    );
    if is_orange {
        let label = match (def.drow, def.dcol) {
            (2, 6) => "中/英",
            (3, 6) => "输入法",
            (5, 6) => "符号",
            (6, 6) => "返回",
            (7, 6) => "空格",
            _ => "输入",
        };
        let size = if matches!((def.drow, def.dcol), (0, 7)) {
            22
        } else {
            20
        };
        orange_key(canvas, region, label, size);
        return;
    }

    draw_gradient_button(canvas, region, 14, 0x2A2C30, 0xFAF9EF, 0xCFCDBD);
    if (def.drow, def.dcol) == (1, 6) {
        canvas.rounded_rect(
            Rect::centered(region.x + 37, region.y + 31, 26, 3),
            1,
            0x151628,
        );
        return;
    }
    let label = main_label(def);
    let sub = sublabel(def);
    let is_cjk = label.chars().any(|ch| ch as u32 > 0x7F);
    let label_x = if sub.is_some() {
        region.x + region.width * 28 / 100
    } else {
        region.x + region.width / 2
    };
    canvas.text_centered_bold(
        label,
        label_x,
        region.y + region.height / 2,
        if is_cjk { SZ_INFO } else { SZ_LOGO },
        0x22262A,
    );
    if let Some(text) = sub {
        canvas.text_centered_bold(
            text,
            region.x + region.width * 70 / 100,
            region.y + region.height * 56 / 100,
            if text.chars().count() == 1 { 24 } else { 16 },
            0x141520,
        );
    }
    if let Some(sup) = superscript(def) {
        canvas.text_centered_bold(
            sup,
            region.x + region.width / 2,
            region.y - 14,
            20,
            0x24262A,
        );
    }
}

fn white_pill(canvas: &mut Canvas, region: Rect, label: &str, size: u8) {
    draw_gradient_button(canvas, region, 10, 0x2A2C30, 0xFAF9F2, 0xDCDAD0);
    canvas.text_centered_bold(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        0x22262A,
    );
}

fn dark_pill(canvas: &mut Canvas, region: Rect, label: &str) {
    draw_gradient_button(
        canvas,
        region,
        region.height / 2,
        0x101214,
        0x50545C,
        0x2E3238,
    );
    canvas.text_centered_bold(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        20,
        0xFFFFFF,
    );
}

fn blue_pill(canvas: &mut Canvas, region: Rect, digit: &str) {
    draw_gradient_button(
        canvas,
        region,
        region.height / 2,
        0x14294A,
        0x7FB0E8,
        0x3D73C4,
    );
    canvas.text_centered_bold(
        digit,
        region.x + region.width / 2,
        region.y + region.height / 2,
        SZ_NUM,
        WHITE,
    );
}

fn draw_blue_nav(canvas: &mut Canvas, region: Rect) {
    draw_gradient_button(canvas, region, 14, 0x14294A, 0x7FB0E8, 0x3D73C4);
}

fn orange_key(canvas: &mut Canvas, region: Rect, label: &str, size: u8) {
    draw_gradient_button(canvas, region, 18, 0x191625, 0xFFA856, 0xC54818);
    canvas.text_centered_bold(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        WHITE,
    );
}

fn main_label(def: &KeyDef) -> &'static str {
    match (def.drow, def.dcol) {
        (6, 2) => "Q",
        (7, 2) => "W",
        (row @ 0..=7, 3) => ["E", "R", "T", "Y", "U", "I", "O", "P"][row as usize],
        (row @ 0..=7, 4) => ["A", "S", "D", "F", "G", "H", "J", "K"][row as usize],
        (0, 5) => "L",
        (1, 5) => ".",
        (row @ 2..=7, 5) => ["Z", "X", "C", "V", "B", "N"][row as usize - 2],
        (0, 6) => "M",

        (7, 7) => "帮助",
        _ => def.label,
    }
}

fn sublabel(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (6, 2) => Some("sin"),
        (7, 2) => Some("cos"),
        (0, 3) => Some("tan"),
        (1, 3) => Some("1/x"),
        (2, 3) => Some("+"),
        (3, 3) => Some("−"),
        (4, 3) => Some("×"),
        (5, 3) => Some("÷"),
        (6, 3) => Some("±"),
        (7, 3) => Some("%"),
        (0, 4) => Some("log"),
        (1, 4) => Some("ln"),
        (2, 4) => Some("xʸ"),
        (3, 4) => Some("√"),
        (4, 4) => Some("M+"),
        (5, 4) => Some("M−"),
        (6, 4) => Some("MR"),
        (7, 4) => Some("MC"),
        (2, 5) => Some("("),
        (3, 5) => Some("π"),
        (4, 5) => Some("exp"),
        (7, 5) => Some("AC"),
        (0, 6) => Some("C"),
        _ => None,
    }
}

fn superscript(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (6, 2) => Some("sin⁻¹"),
        (7, 2) => Some("cos⁻¹"),
        (0, 3) => Some("tan⁻¹"),
        (1, 3) => Some("hyp"),

        (0, 4) => Some("10ˣ"),
        (1, 4) => Some("eˣ"),
        (2, 4) => Some("ʸ√x"),
        (3, 4) => Some("x²"),
        (7, 4) => Some("?"),
        (0, 5) => Some("*"),
        (2, 5) => Some(")"),
        (3, 5) => Some("X!"),
        (4, 5) => Some("角度"),
        _ => None,
    }
}
