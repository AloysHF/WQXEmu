//! TC800 code-drawn device skin: silver body with yellow-striped lid,
//! 16-gray LCD, blue number pills, white QWERTY keys and orange action row.

use wqxemu_core::KeyDef;

use super::{draw_gradient_button, Canvas, Rect, SZ_INFO, SZ_KEY, SZ_LOGO, SZ_NUM, SZ_TEXT, WHITE};

const LCD_BG: u32 = 0x6B7665;

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    let rect = match (def.drow, def.dcol) {
        // Column 0: top shortcut cluster and power.
        (0, 0) => Rect::centered(334, 840, 80, 46),
        (1, 0) => Rect::centered(334, 780, 80, 46),
        (2, 0) => Rect::centered(436, 776, 78, 46),
        (3, 0) => Rect::centered(536, 776, 78, 46),
        (4, 0) => Rect::centered(634, 776, 78, 46),
        (5, 0) => Rect::centered(732, 776, 78, 46),
        (6, 0) => Rect::centered(88, 1296, 80, 52),
        (7, 0) => Rect::centered(222, 811, 80, 54),
        // Column 1: F1-F4 and 1-4.
        (row @ 0..=3, 1) => Rect::centered([436, 535, 634, 732][row as usize], 842, 70, 42),
        (row @ 4..=7, 1) => Rect::centered([128, 220, 312, 406][row as usize - 4], 910, 72, 44),
        // Column 2: 5-0, Q, W.
        (row @ 0..=5, 2) => {
            Rect::centered([498, 590, 682, 775, 867, 959][row as usize], 910, 72, 44)
        }
        (6, 2) => Rect::centered(88, 992, 74, 58),
        (7, 2) => Rect::centered(180, 992, 74, 58),
        // Column 3: E-P.
        (row @ 0..=7, 3) => Rect::centered(
            [270, 360, 450, 540, 630, 722, 812, 902][row as usize],
            992,
            74,
            58,
        ),
        // Column 4: A-K.
        (row @ 0..=7, 4) => Rect::centered(
            [88, 180, 270, 360, 450, 540, 630, 722][row as usize],
            1092,
            74,
            58,
        ),
        // Column 5: L, ., Z-N.
        (0, 5) => Rect::centered(812, 1092, 74, 58),
        (1, 5) => Rect::centered(902, 1092, 74, 58),
        (row @ 2..=7, 5) => Rect::centered(
            [88, 180, 270, 360, 450, 540][row as usize - 2],
            1192,
            74,
            58,
        ),
        // Column 6: M, -, orange row keys, F-key area pronunciation key.
        (0, 6) => Rect::centered(630, 1192, 74, 58),
        (1, 6) => Rect::centered(722, 1192, 74, 58),
        (2, 6) => Rect::centered(378, 1297, 84, 56),
        (3, 6) => Rect::centered(282, 1296, 78, 54),
        (4, 6) => Rect::centered(864, 806, 82, 46),
        (5, 6) => Rect::centered(186, 1296, 78, 54),
        (6, 6) => Rect::centered(476, 1297, 78, 54),
        (7, 6) => Rect::centered(572, 1296, 78, 54),
        // Column 7: enter, navigation, page keys and help.
        (0, 7) => Rect::centered(688, 1296, 116, 54),
        (1, 7) => Rect::centered(882, 1246, 64, 62),
        (2, 7) => Rect::centered(882, 1382, 64, 62),
        (3, 7) => Rect::centered(814, 1313, 64, 62),
        (4, 7) => Rect::centered(949, 1313, 64, 62),
        (5, 7) => Rect::centered(992, 1096, 72, 66),
        (6, 7) => Rect::centered(992, 1194, 72, 62),
        (7, 7) => Rect::centered(992, 993, 74, 58),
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
    canvas.gradient_rounded_rect(
        Rect {
            x: 16,
            y: 0,
            width: 1038,
            height: 672,
        },
        34,
        0xDCDCDE,
        0xA4A4A8,
    );
    // Yellow striped lid.
    canvas.gradient_rounded_rect(
        Rect {
            x: 30,
            y: 12,
            width: 1026,
            height: 640,
        },
        26,
        0xF6E6B8,
        0xEBD296,
    );
    let mut x = 44;
    while x < 1040 {
        canvas.rounded_rect(
            Rect {
                x,
                y: 26,
                width: 9,
                height: 612,
            },
            0,
            0xEACF98,
        );
        x += 18;
    }

    // LCD with silver bezel.
    canvas.rounded_rect(
        Rect {
            x: screen.x - 22,
            y: screen.y - 22,
            width: screen.width + 44,
            height: screen.height + 44,
        },
        24,
        0xC2C2C6,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 14,
            y: screen.y - 14,
            width: screen.width + 28,
            height: screen.height + 28,
        },
        18,
        0xEFEFF1,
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
    canvas.rounded_rect(screen, 6, LCD_BG);
    canvas.rounded_rect(
        Rect {
            x: screen.x + 6,
            y: screen.y + 2,
            width: screen.width - 12,
            height: 6,
        },
        3,
        super::mix(LCD_BG, 0x000000, 5, 1),
    );

    canvas.text_centered("文曲星", 205, 48, 40, 0xC42026);
    canvas.text_centered("www.ggv.com.cn", 410, 58, 20, 0x2A2A2A);

    for (label, y) in [("同反义", 268), ("相关", 308), ("辨析", 348), ("例句", 388)] {
        canvas.text_centered(label, 72, y, SZ_KEY, 0x24262A);
    }

    for (index, x) in [253usize, 302, 351, 400, 450, 500, 550, 600, 650, 700]
        .into_iter()
        .enumerate()
    {
        canvas.rounded_rect(Rect::centered(x, 573, 24, 24), 6, 0x16171A);
        let digit = if index == 9 {
            "0".to_owned()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered(&digit, x, 573, SZ_TEXT, WHITE);
    }
    canvas.text_centered("TC", 951, 573, 32, 0xC42026);
    canvas.text_centered("800", 1005, 573, 32, 0x1E1E20);

    draw_hinge(canvas);

    // Lower silver cover.
    canvas.gradient_rounded_rect(
        Rect {
            x: 30,
            y: 718,
            width: 1026,
            height: 730,
        },
        28,
        0xE3E0DC,
        0xCBC7C2,
    );
}

fn draw_hinge(canvas: &mut Canvas) {
    for x in [110, 978] {
        canvas.gradient_rounded_rect(Rect::centered(x, 672, 196, 58), 28, 0xE4E4E6, 0xA6A6AA);
        canvas.rounded_rect(Rect::centered(x, 662, 150, 8), 4, 0xFFFFFF);
    }
    for x in [240, 846] {
        canvas.gradient_rounded_rect(Rect::centered(x, 676, 84, 74), 8, 0xDCDCDE, 0xB6B6BA);
    }
    canvas.gradient_rounded_rect(Rect::centered(543, 670, 520, 64), 20, 0x26272A, 0x0B0C0E);
    canvas.rounded_rect(Rect::centered(543, 650, 470, 6), 3, 0x45474C);
}

fn draw_keyboard(canvas: &mut Canvas, layout: &[KeyDef]) {
    // Speaker slots on both sides of the top cluster.
    for x in [111, 123, 135, 147, 949, 961, 973, 985] {
        for y in [787, 848] {
            canvas.rounded_rect(Rect::centered(x, y, 7, 36), 3, 0x2A2A2C);
        }
    }

    // Captions around the top cluster.
    for (label, x) in [("汉英", 436), ("学习", 536), ("词库", 634), ("娱乐", 732)] {
        canvas.text_centered(label, x, 746, SZ_TEXT, 0x2A2E32);
    }
    for (label, x) in [("插入", 436), ("删除", 533), ("查找", 632), ("修改", 730)] {
        canvas.text_centered(label, x, 813, SZ_TEXT, 0x55585C);
    }
    for (label, x) in [("Caps", 88), ("续查", 282), ("反查", 378)] {
        canvas.text_centered(label, x, 1250, SZ_TEXT, 0x55585C);
    }
    canvas.circle(805, 1180, 7, 0x1A1A1C);
    canvas.text_centered("RESET", 862, 1180, SZ_TEXT, 0x55585C);

    // Interface slot at the bottom edge.
    canvas.rounded_rect(Rect::centered(543, 1418, 132, 28), 8, 0x9A9A9E);
    canvas.rounded_rect(Rect::centered(543, 1418, 104, 18), 6, 0x3A3A3E);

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
            orange_key(canvas, region, "Shift", 18);
        }
        (7, 0) => {
            draw_gradient_button(canvas, region, 13, 0x7A3052, 0xF5A8CC, 0xE27FB0);
            canvas.text_centered(
                "开关",
                region.x + region.width / 2,
                region.y + region.height / 2,
                20,
                0x3A1626,
            );
        }
        (row @ 0..=3, 1) => {
            draw_gradient_button(canvas, region, 12, 0x2A2C30, 0xFAF9F2, 0xDCDAD0);
            canvas.text_centered(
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
            draw_gradient_button(canvas, region, 13, 0x7A3410, 0xF8A15B, 0xE2702A);
            canvas.text_centered(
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
                0x1E3A66,
            );
        }
        (5, 7) | (6, 7) => {
            draw_blue_nav(canvas, region);
            let direction = if def.drow == 5 { (0, -1) } else { (0, 1) };
            let cx = region.x + region.width / 2;
            let cy = region.y + region.height / 2;
            canvas.triangle(cx, cy - 11, 9, direction, 0x1E3A66);
            canvas.triangle(cx, cy + 11, 9, direction, 0x1E3A66);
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

    draw_gradient_button(canvas, region, 14, 0x2A2C30, 0xFAF9EF, 0xDCD9CC);
    let label = main_label(def);
    let sub = sublabel(def);
    let is_cjk = label.chars().any(|ch| ch as u32 > 0x7F);
    let label_x = if sub.is_some() {
        region.x + region.width * 34 / 100
    } else {
        region.x + region.width / 2
    };
    canvas.text_centered(
        label,
        label_x,
        region.y + region.height / 2,
        if is_cjk { SZ_INFO } else { SZ_LOGO },
        0x22262A,
    );
    if let Some(text) = sub {
        canvas.text_centered(
            text,
            region.x + region.width * 70 / 100,
            region.y + region.height * 68 / 100,
            SZ_TEXT,
            0x2F60B0,
        );
    }
    if let Some(sup) = superscript(def) {
        canvas.text_centered(
            sup,
            region.x + region.width / 2,
            region.y - 12,
            SZ_KEY,
            0x24262A,
        );
    }
}

fn white_pill(canvas: &mut Canvas, region: Rect, label: &str, size: u8) {
    draw_gradient_button(
        canvas,
        region,
        region.height / 2,
        0x2A2C30,
        0xFAF9F2,
        0xDCDAD0,
    );
    canvas.text_centered(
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
    canvas.text_centered(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        20,
        0xF0ECC8,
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
    canvas.text_centered(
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
    draw_gradient_button(canvas, region, 18, 0x7A3410, 0xF8A15B, 0xE2702A);
    canvas.text_centered(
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
        (1, 6) => "−",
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
        (6, 5) => Some("AC"),
        (7, 5) => Some("c"),
        _ => None,
    }
}

fn superscript(def: &KeyDef) -> Option<&'static str> {
    match (def.drow, def.dcol) {
        (6, 2) => Some("sin⁻¹"),
        (7, 2) => Some("cos⁻¹"),
        (0, 3) => Some("tan⁻¹"),
        (1, 3) => Some("hyp"),
        (7, 3) => Some("#"),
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
