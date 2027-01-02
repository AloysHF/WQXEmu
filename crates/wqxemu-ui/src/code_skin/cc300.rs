//! CC300 code-drawn device skin (device-shell preview only).
//!
//! Periwinkle clamshell: cream display panel with four F-keys beside the
//! LCD, a dark hinge, six pink hotkeys, four F-keys and a 10x4 keypad.

use wqxemu_core::KeyDef;

use super::{mix, Canvas, Rect};

const LCD_BG: u32 = 0x8E9E8A;
const PANEL: u32 = 0xE5DFD9;
const KEY_FACE: u32 = 0x777675;
const KEY_EDGE: u32 = 0x2A2A30;
const INK: u32 = 0x22242A;
const PINK_TOP: u32 = 0xFFACB2;
const PINK_BOTTOM: u32 = 0xB35769;
const BLUE_TOP: u32 = 0x8C96BB;
const BLUE_BOTTOM: u32 = 0x6A78A4;

/// drow, dcol, centre x, centre y, width, height (source canvas pixels).
const KEYS: &[(u8, u8, usize, usize, usize, usize)] = &[
    // Row 0: Q W E R T Y U I O P
    (0, 0, 89, 1018, 80, 65),
    (0, 1, 190, 1018, 80, 65),
    (0, 2, 291, 1018, 80, 65),
    (0, 3, 392, 1018, 80, 65),
    (0, 4, 493, 1018, 80, 65),
    (0, 5, 594, 1018, 80, 65),
    (0, 6, 695, 1018, 80, 65),
    (0, 7, 796, 1018, 80, 65),
    (0, 8, 897, 1018, 80, 65),
    (0, 9, 998, 1018, 80, 65),
    // Row 1: A S D F G H J K L MR
    (1, 0, 89, 1113, 80, 65),
    (1, 1, 190, 1113, 80, 65),
    (1, 2, 291, 1113, 80, 65),
    (1, 3, 392, 1113, 80, 65),
    (1, 4, 493, 1113, 80, 65),
    (1, 5, 594, 1113, 80, 65),
    (1, 6, 695, 1113, 80, 65),
    (1, 7, 796, 1113, 80, 65),
    (1, 8, 897, 1113, 80, 65),
    (1, 9, 998, 1113, 80, 65),
    // Row 2: Z X C V B N M, 增值税, 输入
    (2, 0, 89, 1207, 80, 65),
    (2, 1, 190, 1207, 80, 65),
    (2, 2, 291, 1207, 80, 65),
    (2, 3, 392, 1207, 80, 65),
    (2, 4, 493, 1207, 80, 65),
    (2, 5, 594, 1207, 80, 65),
    (2, 6, 695, 1207, 80, 65),
    (2, 7, 796, 1207, 80, 65),
    (2, 8, 897, 1207, 80, 65),
    (2, 9, 998, 1207, 80, 65),
    // Row 3: 求助 中英数 输入法 跳出 符号 0 … 空格
    (3, 0, 89, 1302, 80, 65),
    (3, 1, 190, 1302, 80, 65),
    (3, 2, 291, 1302, 80, 65),
    (3, 3, 392, 1302, 80, 65),
    (3, 4, 493, 1302, 80, 65),
    (3, 5, 594, 1302, 80, 65),
    (3, 6, 695, 1302, 80, 65),
    (3, 7, 796, 1302, 80, 65),
    (3, 8, 897, 1302, 80, 65),
    (3, 9, 998, 1302, 80, 65),
    // Row 4: six pink hotkeys.
    (4, 0, 192, 852, 118, 51),
    (4, 1, 333, 852, 118, 51),
    (4, 2, 475, 852, 118, 51),
    (4, 3, 616, 852, 118, 51),
    (4, 4, 757, 852, 118, 51),
    (4, 5, 898, 852, 118, 51),
    // Row 5: four F-keys and the power key.
    (5, 0, 326, 938, 88, 48),
    (5, 1, 463, 938, 88, 48),
    (5, 2, 601, 938, 88, 48),
    (5, 3, 739, 938, 88, 48),
    (5, 4, 898, 938, 52, 52),
];

pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    KEYS.iter()
        .find(|key| key.0 == def.drow && key.1 == def.dcol)
        .map(|key| Rect::centered(key.2, key.3, key.4, key.5))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    draw_lid(canvas, screen);
    draw_lower_shell(canvas);
    for def in layout {
        if let Some(region) = key_region(def) {
            draw_key(canvas, def, region);
        }
    }
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    canvas.gradient_rounded_rect(Rect::centered(543, 378, 1078, 662), 40, 0x9AB3E6, 0x263968);
    canvas.gradient_rounded_rect(Rect::centered(543, 378, 1052, 626), 34, 0xA4B8DC, 0x94ABCF);

    // Cream display panel.
    canvas.rounded_rect(Rect::centered(481, 288, 818, 346), 26, PANEL);
    canvas.text_centered("日 一 二 三 四 五 六", 540, 147, 22, INK);
    canvas.rounded_rect(
        Rect {
            x: screen.x - 5,
            y: screen.y - 5,
            width: screen.width + 10,
            height: screen.height + 10,
        },
        12,
        0x5E6B58,
    );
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
    for (index, x) in [216, 285, 353, 421, 490, 558, 626].into_iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), x, 434, 28, INK);
    }

    // Function key column printed beside the LCD.
    for (index, (label, y)) in [("同义", 230), ("反义", 270), ("时态", 310), ("片语", 350)]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(label, 761, y, 28, INK);
        canvas.ellipse(832, y, 26, 16, 0x1E2024);
        canvas.text_centered(&format!("F{}", index + 1), 832, y, 24, 0xF0F0F0);
    }

    // Faint alphabet watermark printed across the lower lid.
    for (index, line) in ["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(line, 300, 578 + index * 35, 36, 0xC4D2E4);
    }
    // Top clip.
    canvas.rounded_rect(Rect::centered(543, 68, 70, 62), 10, 0x3A4E8A);

    // Brand block under the panel.
    canvas.text_centered("文曲星", 690, 582, 58, 0x1B2E86);
    canvas.text_centered("GLOBAL VIEW", 694, 634, 24, 0x1B2E86);
    canvas.text_centered("CC300", 917, 615, 50, 0x1B2E86);

    super::barrel(
        canvas,
        Rect::centered(543, 731, 1024, 34),
        9,
        0x283E74,
        0x9BB5EA,
    );
    for x in [73, 1013] {
        super::barrel(
            canvas,
            Rect::centered(x, 730, 84, 52),
            7,
            0x142249,
            0x93A9D6,
        );
    }
    for x in [162, 922] {
        super::barrel(
            canvas,
            Rect::centered(x, 730, 106, 52),
            20,
            0x524E4B,
            0xFFFFFF,
        );
    }
    super::barrel(
        canvas,
        Rect::centered(540, 730, 318, 46),
        4,
        0x090B10,
        0x373A40,
    );
}

fn draw_lower_shell(canvas: &mut Canvas) {
    canvas.gradient_rounded_rect(Rect::centered(543, 1083, 1076, 650), 56, 0xE2E1E4, 0x9A989A);
    canvas.rounded_rect(Rect::centered(543, 1083, 1065, 635), 47, 0xF5F4F4);
    canvas.gradient_rounded_rect(Rect::centered(543, 1083, 1054, 621), 39, 0x504D4C, 0xF1F0F1);
    canvas.gradient_rounded_rect(Rect::centered(543, 1086, 1048, 612), 35, 0xDAD9DA, 0xC7C6CA);
    canvas.rounded_rect(Rect::centered(543, 1378, 74, 28), 3, 0x101B2F);
    // Hotkey captions.
    for (index, label) in ["汉英", "记事", "换算", "测验", "游戏", "其他"]
        .into_iter()
        .enumerate()
    {
        canvas.text_centered(label, [192, 333, 475, 616, 757, 898][index], 791, 22, INK);
    }
    // F-key captions.
    for (index, label) in ["插入", "删除", "查找", "修改"].into_iter().enumerate() {
        canvas.text_centered(label, [326, 463, 601, 739][index], 900, 20, INK);
    }
    canvas.text_centered("RESET", 130, 938, 16, INK);
    canvas.circle(208, 938, 11, 0x50525A);
    canvas.text_centered("ON/OFF", 972, 938, 16, INK);
}

fn draw_key(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    let region = if def.drow >= 4 {
        canvas.rounded_rect(region, 22, KEY_EDGE);
        Rect {
            x: region.x + 4,
            y: region.y + 5,
            width: region.width - 8,
            height: region.height - 9,
        }
    } else {
        region
    };
    match (def.drow, def.dcol) {
        (4, _) => {
            canvas.gradient_rounded_rect(region, 26, PINK_TOP, PINK_BOTTOM);
            let label = ["英汉", "名片", "计算", "提醒", "资料", "时间"][def.dcol as usize];
            canvas.text_centered(
                label,
                region.x + region.width / 2,
                region.y + region.height / 2,
                24,
                0xFFF4F6,
            );
        }
        (5, col @ 0..=3) => {
            canvas.gradient_rounded_rect(region, 24, BLUE_TOP, BLUE_BOTTOM);
            canvas.text_centered(
                &format!("F{}", col + 1),
                region.x + region.width / 2,
                region.y + region.height / 2,
                24,
                0xF2F6FF,
            );
        }
        (5, _) => {
            canvas.gradient_rounded_rect(region, 26, PINK_TOP, PINK_BOTTOM);
        }
        _ => {
            canvas.rounded_rect(region, 14, KEY_EDGE);
            canvas.gradient_rounded_rect(
                Rect {
                    x: region.x + 5,
                    y: region.y + 6,
                    width: region.width - 10,
                    height: region.height - 12,
                },
                9,
                if (def.drow, def.dcol) == (2, 9) {
                    BLUE_TOP
                } else {
                    KEY_FACE
                },
                if (def.drow, def.dcol) == (2, 9) {
                    BLUE_BOTTOM
                } else {
                    0x504D4D
                },
            );
            super::cc_legend(canvas, def, region, false);
        }
    }
}
