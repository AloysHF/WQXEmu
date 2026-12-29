//! TC1000 / TC1000S code-drawn device skins.
//!
//! Both models share the same 6x10 + hotkey geometry and only differ in
//! shell colors, keycap shape (round vs rounded square) and trim details.

use wqxemu_core::{KeyDef, MachineModel};

use super::{
    draw_gradient_button, Canvas, Rect, SZ_INFO, SZ_KEY, SZ_LOGO, SZ_NUM, SZ_SMALL, SZ_TEXT,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Variant {
    Tc1000,
    Tc1000s,
}

const COLUMNS: [usize; 10] = [110, 206, 302, 398, 495, 591, 688, 784, 880, 976];
const ROWS: [usize; 4] = [1060, 1156, 1250, 1346];
const HOTKEY_X: [usize; 6] = [241, 354, 466, 578, 690, 802];
const FKEY_X: [usize; 4] = [216, 318, 422, 526];
const DOT_X: [usize; 9] = [266, 335, 404, 472, 542, 610, 680, 748, 816];
const HOTKEY_LABELS: [&str; 6] = ["英汉", "剑桥", "计算", "时间", "资讯", "新华"];
const CATEGORY_LABELS: [&str; 6] = ["汉英", "学习", "换算", "系统", "百科", "词库"];
const FKEY_LABELS: [&str; 4] = ["F1", "F2", "F3", "F4"];
const FKEY_CAPTIONS: [&str; 4] = ["插入", "删除", "查找", "修改"];
const LCD_LABELS: [&str; 4] = ["同反义", "相关字", "辨析", "例句"];
const LCD_LABEL_Y: [usize; 4] = [111, 181, 252, 323];

struct Palette {
    rim_top: u32,
    rim_bottom: u32,
    upper_top: u32,
    upper_bottom: u32,
    lower_top: u32,
    lower_bottom: u32,
    text: u32,
    brand: u32,
    caption: u32,
    caption_dim: u32,
    label_on_green: u32,
    dot_fill: u32,
    dot_text: u32,
    hinge_bar_top: u32,
    hinge_bar_bottom: u32,
    hinge_barrel_top: u32,
    hinge_barrel_bottom: u32,
    hinge_cap_top: u32,
    hinge_cap_bottom: u32,
    panel: u32,
    panel_decor: u32,
    hotkey_top: u32,
    hotkey_bottom: u32,
    hotkey_border: u32,
    pink_top: u32,
    pink_bottom: u32,
    pink_border: u32,
    pink_text: u32,
    fkey_top: u32,
    fkey_bottom: u32,
    key_top: u32,
    key_bottom: u32,
    key_border: u32,
    key_text: u32,
    blue_top: u32,
    blue_bottom: u32,
    sublabel: u32,
    superscript: u32,
    arrow: u32,
    lcd_background: u32,
}

fn palette(variant: Variant) -> Palette {
    match variant {
        Variant::Tc1000 => Palette {
            rim_top: 0xEBD5A0,
            rim_bottom: 0xC2A066,
            upper_top: 0xE1DBD0,
            upper_bottom: 0xD4CDC2,
            lower_top: 0xE2DCD1,
            lower_bottom: 0xCEC7BC,
            text: 0x2A2C30,
            brand: 0x544E46,
            caption: 0x2F3236,
            caption_dim: 0xA8ACB0,
            label_on_green: 0x33383A,
            dot_fill: 0x2E2E30,
            dot_text: 0xFFFFFF,
            hinge_bar_top: 0xE6CC90,
            hinge_bar_bottom: 0xBD9A5C,
            hinge_barrel_top: 0xE8E8EA,
            hinge_barrel_bottom: 0x9C9CA0,
            hinge_cap_top: 0xE2C588,
            hinge_cap_bottom: 0xB28E4E,
            panel: 0x27282E,
            panel_decor: 0xE0E2E4,
            hotkey_top: 0x7C97C0,
            hotkey_bottom: 0x2858A4,
            hotkey_border: 0x142440,
            pink_top: 0xFAB0D6,
            pink_bottom: 0xE87FB4,
            pink_border: 0x8A3A5E,
            pink_text: 0x3A1626,
            fkey_top: 0xF8F6EC,
            fkey_bottom: 0xD8D3C0,
            key_top: 0xF2F0E4,
            key_bottom: 0xCFCBB9,
            key_border: 0x3A3C40,
            key_text: 0x2A2C30,
            blue_top: 0x3369B8,
            blue_bottom: 0x1B4C99,
            sublabel: 0x2E5CA6,
            superscript: 0x24262A,
            arrow: 0xC42A34,
            lcd_background: 0x667361,
        },
        Variant::Tc1000s => Palette {
            rim_top: 0xD8D8DC,
            rim_bottom: 0x8E8E94,
            upper_top: 0x1A1B1D,
            upper_bottom: 0x111214,
            lower_top: 0x27272A,
            lower_bottom: 0x1B1C1F,
            text: 0xECEEF0,
            brand: 0xF2F2F4,
            caption: 0xD8DADC,
            caption_dim: 0xA8ACB0,
            label_on_green: 0x2E3430,
            dot_fill: 0xF2F2F2,
            dot_text: 0x1A1A1C,
            hinge_bar_top: 0x242527,
            hinge_bar_bottom: 0x0C0D0F,
            hinge_barrel_top: 0xE6E6E8,
            hinge_barrel_bottom: 0x96969A,
            hinge_cap_top: 0x232427,
            hinge_cap_bottom: 0x111214,
            panel: 0x232326,
            panel_decor: 0xD8DADC,
            hotkey_top: 0x86B0E6,
            hotkey_bottom: 0x3C72BC,
            hotkey_border: 0x172B4E,
            pink_top: 0xF8A6CE,
            pink_bottom: 0xE278AE,
            pink_border: 0x7A3052,
            pink_text: 0x3A1626,
            fkey_top: 0xF6F7F0,
            fkey_bottom: 0xD8DBD3,
            key_top: 0xF6F7F0,
            key_bottom: 0xD8DBD3,
            key_border: 0x181A1E,
            key_text: 0x222428,
            blue_top: 0x3A78C8,
            blue_bottom: 0x1E54A0,
            sublabel: 0x4A6FB0,
            superscript: 0xE2E4E8,
            arrow: 0xC8303C,
            lcd_background: 0x697563,
        },
    }
}

pub(super) fn key_region(model: MachineModel, def: &KeyDef) -> Option<Rect> {
    let compact = model == MachineModel::Tc1000s;
    let pwr_x = if compact { 118 } else { 134 };
    let (key_width, key_height) = if compact { (76, 68) } else { (78, 74) };
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => Some(Rect::centered(HOTKEY_X[col as usize], 865, 90, 44)),
        (0, 6) => Some(Rect::centered(632, 958, 62, 62)),
        (1, col @ 2..=5) => Some(Rect::centered(FKEY_X[col as usize - 2], 956, 88, 48)),
        (1, 8) => Some(Rect::centered(pwr_x, 931, 56, 56)),
        (1, 9) => Some(Rect::centered(737, 958, 62, 62)),
        (row @ 2..=5, col @ 0..=9) => Some(Rect::centered(
            COLUMNS[col as usize],
            ROWS[(row - 2) as usize],
            key_width,
            key_height,
        )),
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas, _screen: Rect, layout: &[KeyDef], variant: Variant) {
    let p = palette(variant);
    let compact = variant == Variant::Tc1000s;

    // Outer rim and the two cover halves.
    canvas.gradient_rounded_rect(
        Rect {
            x: 38,
            y: 0,
            width: 1010,
            height: 1448,
        },
        36,
        p.rim_top,
        p.rim_bottom,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 52,
            y: 22,
            width: 982,
            height: 640,
        },
        22,
        p.upper_top,
        p.upper_bottom,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 52,
            y: 738,
            width: 982,
            height: 696,
        },
        22,
        p.lower_top,
        p.lower_bottom,
    );

    // Top clasp.
    canvas.rounded_rect(Rect::centered(548, 10, 88, 26), 8, 0xB8B0A2);
    canvas.rounded_rect(Rect::centered(548, 9, 78, 18), 6, 0xD6CFC2);

    // Brushed horizontal lines on the lower part of the top cover.
    let line_color = if compact { 0x2A2A2C } else { 0xD0C9BD };
    for y in [540, 556, 572, 588, 604, 620, 636] {
        canvas.rounded_rect(
            Rect {
                x: 76,
                y,
                width: 934,
                height: 1,
            },
            0,
            line_color,
        );
    }

    // Recessed LCD panel including the printed F-key margin on its right.
    let panel = if compact {
        Rect {
            x: 138,
            y: 92,
            width: 810,
            height: 381,
        }
    } else {
        Rect {
            x: 142,
            y: 96,
            width: 806,
            height: 376,
        }
    };
    let bezel_outer = if compact { 0x0A0A0B } else { 0xB8B2A6 };
    let bezel_inner = if compact { 0x070708 } else { 0x30342F };
    canvas.rounded_rect(
        Rect {
            x: panel.x - 8,
            y: panel.y - 8,
            width: panel.width + 16,
            height: panel.height + 16,
        },
        22,
        bezel_outer,
    );
    canvas.rounded_rect(
        Rect {
            x: panel.x - 3,
            y: panel.y - 3,
            width: panel.width + 6,
            height: panel.height + 6,
        },
        18,
        bezel_inner,
    );
    canvas.rounded_rect(panel, 14, p.lcd_background);
    // A soft top shadow inside the LCD recess.
    canvas.rounded_rect(
        Rect {
            x: panel.x + 6,
            y: panel.y + 3,
            width: panel.width - 12,
            height: 6,
        },
        3,
        super::mix(p.lcd_background, 0x000000, 5, 1),
    );

    // Printed F-key hints on the LCD margin and on the bezel.
    for (index, label) in LCD_LABELS.iter().enumerate() {
        canvas.text_centered(label, 902, LCD_LABEL_Y[index], SZ_TEXT, p.label_on_green);
        canvas.text_centered(
            FKEY_LABELS[index],
            panel.x + panel.width + 40,
            LCD_LABEL_Y[index],
            SZ_KEY,
            if compact { 0xC6C8CA } else { 0x33363A },
        );
    }

    // Large brands and model name on the upper cover.
    canvas.text_centered("文曲星", 188, 47, 34, p.brand);
    canvas.text_centered(
        if compact { "TC1000S" } else { "TC 1000" },
        360,
        50,
        SZ_KEY * 2,
        p.text,
    );
    canvas.text_centered("全真人发音", 868, 47, 28, p.brand);

    // Number dots under the screen.
    for (index, x) in DOT_X.iter().enumerate() {
        canvas.circle(*x, 508, if compact { 13 } else { 12 }, p.dot_fill);
        canvas.text_centered(&(index + 1).to_string(), *x, 508, SZ_TEXT, p.dot_text);
    }

    draw_lower_cover_text(canvas, variant);
    draw_hinge(canvas, &p, compact);

    // Dark control panel carrying the hotkeys.
    canvas.rounded_rect(
        Rect {
            x: 58,
            y: 822,
            width: 964,
            height: 180,
        },
        88,
        p.panel,
    );
    draw_panel_decor(canvas, &p, compact);

    // Category captions above the blue hotkeys.
    for (index, label) in CATEGORY_LABELS.iter().enumerate() {
        canvas.text_centered(label, HOTKEY_X[index], 803, 20, p.caption);
    }
    // F-key captions.
    for (index, label) in FKEY_CAPTIONS.iter().enumerate() {
        canvas.text_centered(label, FKEY_X[index], 908, 20, p.caption);
    }
    canvas.text_centered("视听教材", 790, 906, 14, p.caption_dim);

    // ON/OFF caption above the power button.
    let pwr_x = if compact { 118 } else { 134 };
    canvas.text_centered("ON/OFF", pwr_x, 856, SZ_TEXT, 0xE0E2E4);

    // Captions printed above the bottom key row.
    for (label, x) in [("SHIFT", 206), ("反查", 302), ("CAPS", 398), ("续查", 495)] {
        canvas.text_centered(label, x, 1285, SZ_TEXT, p.superscript);
    }

    // Decorative pronunciation key.
    draw_style(
        canvas,
        &p,
        &HotStyle::Net,
        Rect::centered(842, 958, 62, 62),
        "发音",
        16,
    );

    for def in layout {
        let Some(region) = key_region(
            if compact {
                MachineModel::Tc1000s
            } else {
                MachineModel::Tc1000
            },
            def,
        ) else {
            continue;
        };
        draw_key(canvas, variant, &p, def, region);
    }
}

fn draw_lower_cover_text(canvas: &mut Canvas, variant: Variant) {
    match variant {
        Variant::Tc1000 => {
            canvas.text_centered("完整内置", 148, 590, 16, 0x4E4E4E);
            canvas.text_centered("新华词典", 288, 560, 16, 0x4E4E4E);
            canvas.text_centered("剑桥美国英语词典", 330, 597, 16, 0x4E4E4E);
            for (x, ch) in [(806, "纯"), (858, "音"), (912, "王")] {
                canvas.text_centered(ch, x, 590, 34, 0x2C2C2C);
            }
            canvas.text_centered("www.ggv.com.cn", 540, 642, 24, 0x3A3A3A);
        }
        Variant::Tc1000s => {
            canvas.text_centered("完整内置", 148, 590, 16, 0xB0B4B8);
            // Dictionary promo badge.
            canvas.rounded_rect(Rect::centered(302, 600, 216, 96), 12, 0xE4E4E8);
            canvas.gradient_rounded_rect(Rect::centered(302, 600, 206, 86), 9, 0x4E8AE0, 0xE86AA8);
            canvas.rounded_rect(Rect::centered(258, 598, 64, 50), 4, 0xD42A2A);
            canvas.rounded_rect(Rect::centered(254, 594, 46, 24), 2, 0xF05A50);
            canvas.text_centered("剑桥", 350, 584, 24, 0xFFFFFF);
            canvas.text_centered("国际英语辞典", 356, 618, 14, 0xFFFFFF);
            for (x, ch, color) in [
                (806, "纯", 0xFFFFFF),
                (858, "音", 0xF06AA0),
                (912, "王", 0xFFFFFF),
            ] {
                canvas.text_centered(ch, x, 590, 34, color);
            }
            canvas.text_centered("www.ggv.com.cn", 540, 660, 24, 0xE4E6E8);
        }
    }
}

fn draw_hinge(canvas: &mut Canvas, p: &Palette, compact: bool) {
    if compact {
        // Black body with silver barrels.
        canvas.rounded_rect(Rect::centered(88, 700, 96, 58), 28, 0x18191B);
        canvas.rounded_rect(Rect::centered(998, 700, 96, 58), 28, 0x18191B);
        canvas.rounded_rect(Rect::centered(543, 700, 520, 44), 20, 0x0E0F11);
        canvas.rounded_rect(Rect::centered(543, 692, 480, 8), 4, p.hinge_bar_top);
        for x in [208, 872] {
            canvas.gradient_rounded_rect(
                Rect::centered(x, 700, 152, 58),
                22,
                p.hinge_barrel_top,
                p.hinge_barrel_bottom,
            );
            canvas.rounded_rect(Rect::centered(x, 700, 152, 8), 4, 0xFFFFFF);
        }
        canvas.rounded_rect(Rect::centered(543, 726, 240, 16), 6, 0x0B0C0D);
    } else {
        // Gold bar with silver barrels and gold end caps.
        canvas.gradient_rounded_rect(
            Rect::centered(543, 700, 520, 34),
            16,
            p.hinge_bar_top,
            p.hinge_bar_bottom,
        );
        canvas.rounded_rect(Rect::centered(543, 691, 460, 5), 2, 0xF2DFAF);
        for x in [86, 1004] {
            canvas.gradient_rounded_rect(
                Rect::centered(x, 700, 96, 58),
                28,
                p.hinge_cap_top,
                p.hinge_cap_bottom,
            );
        }
        for x in [210, 880] {
            canvas.gradient_rounded_rect(
                Rect::centered(x, 700, 152, 58),
                22,
                p.hinge_barrel_top,
                p.hinge_barrel_bottom,
            );
            canvas.rounded_rect(Rect::centered(x, 700, 152, 8), 4, 0xFFFFFF);
            canvas.rounded_rect(Rect::centered(x - 70, 700, 6, 54), 2, 0x8E8E92);
            canvas.rounded_rect(Rect::centered(x + 70, 700, 6, 54), 2, 0x8E8E92);
        }
    }
}

fn draw_panel_decor(canvas: &mut Canvas, p: &Palette, compact: bool) {
    if compact {
        // Left lightning mark and two grille clusters.
        lightning(canvas, 74, 862, p.panel_decor);
        for x in [122, 140, 158, 176] {
            for y in [840, 866] {
                grille_capsule(canvas, Rect::centered(x, y, 12, 18), p.panel);
            }
        }
        for x in [916, 934, 952] {
            for y in [840, 866] {
                grille_capsule(canvas, Rect::centered(x, y, 12, 18), p.panel);
            }
        }
        // Right arch mark.
        canvas.ring(1002, 862, 16, 4, p.panel_decor);
        canvas.rounded_rect(
            Rect {
                x: 982,
                y: 862,
                width: 40,
                height: 22,
            },
            0,
            p.panel,
        );
    } else {
        // Right arch and lightning marks on the dark panel.
        canvas.ring(990, 862, 16, 4, p.panel_decor);
        canvas.rounded_rect(
            Rect {
                x: 970,
                y: 862,
                width: 40,
                height: 22,
            },
            0,
            p.panel,
        );
        lightning(canvas, 978, 952, p.panel_decor);
    }
}

fn grille_capsule(canvas: &mut Canvas, rect: Rect, inner: u32) {
    canvas.rounded_rect(rect, rect.height / 2, 0xA6A8AC);
    let inset = Rect {
        x: rect.x + 3,
        y: rect.y + 3,
        width: rect.width - 6,
        height: rect.height - 6,
    };
    canvas.rounded_rect(inset, inset.height / 2, inner);
}

fn lightning(canvas: &mut Canvas, x: usize, y: usize, color: u32) {
    canvas.line(x + 12, y - 26, x - 4, y + 2, 4, color);
    canvas.line(x - 4, y + 2, x + 10, y + 2, 4, color);
    canvas.line(x + 10, y + 2, x - 2, y + 28, 4, color);
}

enum HotStyle {
    Hotkey,
    Net,
}

fn draw_style(
    canvas: &mut Canvas,
    p: &Palette,
    style: &HotStyle,
    region: Rect,
    label: &str,
    size: u8,
) {
    match style {
        HotStyle::Hotkey | HotStyle::Net => {
            draw_gradient_button(
                canvas,
                region,
                region.height / 2,
                p.hotkey_border,
                p.hotkey_top,
                p.hotkey_bottom,
            );
        }
    }
    canvas.text_centered(
        label,
        region.x + region.width / 2,
        region.y + region.height / 2,
        size,
        super::WHITE,
    );
}

fn draw_key(canvas: &mut Canvas, variant: Variant, p: &Palette, def: &KeyDef, region: Rect) {
    let compact = variant == Variant::Tc1000s;
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => {
            draw_style(
                canvas,
                p,
                &HotStyle::Hotkey,
                region,
                HOTKEY_LABELS[col as usize],
                22,
            );
            return;
        }
        (0, 6) => {
            draw_style(canvas, p, &HotStyle::Net, region, "复读", 16);
            return;
        }
        (1, col @ 2..=5) => {
            draw_gradient_button(canvas, region, 12, p.key_border, p.fkey_top, p.fkey_bottom);
            canvas.text_centered(
                FKEY_LABELS[col as usize - 2],
                region.x + region.width / 2,
                region.y + region.height / 2,
                SZ_NUM,
                p.key_text,
            );
            return;
        }
        (1, 8) => {
            draw_gradient_button(
                canvas,
                region,
                region.height / 2,
                p.pink_border,
                p.pink_top,
                p.pink_bottom,
            );
            canvas.text_centered(
                "ON",
                region.x + region.width / 2,
                region.y + 18,
                SZ_SMALL,
                p.pink_text,
            );
            canvas.text_centered(
                "OFF",
                region.x + region.width / 2,
                region.y + 36,
                SZ_SMALL,
                p.pink_text,
            );
            return;
        }
        (1, 9) => {
            draw_style(canvas, p, &HotStyle::Net, region, "网络", 16);
            return;
        }
        _ => {}
    }

    let radius = if compact { 15 } else { region.height / 2 };
    let is_pink = matches!((def.drow, def.dcol), (3, 9));
    if is_pink {
        draw_gradient_button(
            canvas,
            region,
            radius,
            p.pink_border,
            p.pink_top,
            p.pink_bottom,
        );
        canvas.text_centered(
            "输入",
            region.x + region.width / 2,
            region.y + region.height * 42 / 100,
            20,
            p.pink_text,
        );
        canvas.text_centered(
            "MR",
            region.x + region.width * 72 / 100,
            region.y + region.height * 72 / 100,
            SZ_TEXT,
            p.sublabel,
        );
        return;
    }

    draw_gradient_button(
        canvas,
        region,
        radius,
        p.key_border,
        p.key_top,
        p.key_bottom,
    );

    if let Some(number) = numeric_legend(def) {
        draw_numeric(canvas, p, def, region, number);
        return;
    }
    if let Some(direction) = arrow_direction(def.label) {
        draw_arrow(canvas, p, region, def.label, direction);
        return;
    }

    let label = main_label(def);
    let label_color = if matches!((def.drow, def.dcol), (5, 0)) {
        0xD83A48
    } else {
        p.key_text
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
            if red { 0xC8303C } else { p.sublabel },
        );
    }
    if let Some(sup) = superscript(def) {
        canvas.text_centered(
            sup,
            region.x + region.width / 2,
            region.y - 8,
            SZ_KEY,
            p.superscript,
        );
    }
}

fn draw_numeric(
    canvas: &mut Canvas,
    p: &Palette,
    def: &KeyDef,
    region: Rect,
    number: &'static str,
) {
    // Blue pill on the right half of the key.
    let segment = Rect {
        x: region.x + region.width * 44 / 100,
        y: region.y + 8,
        width: region.width * 48 / 100,
        height: region.height - 16,
    };
    canvas.gradient_rounded_rect(segment, segment.height / 2, p.blue_top, p.blue_bottom);
    let left = match (def.drow, def.dcol) {
        (5, 4) => "符号",
        (5, 5) => "·",
        _ => def.label,
    };
    let left_size = if left.chars().any(|ch| ch as u32 > 0x7F) {
        14
    } else {
        SZ_LOGO
    };
    canvas.text_centered(
        left,
        region.x + region.width * 26 / 100,
        region.y + region.height / 2,
        left_size,
        p.key_text,
    );
    canvas.text_centered(
        number,
        segment.x + segment.width / 2,
        region.y + region.height / 2,
        SZ_LOGO,
        super::WHITE,
    );
}

fn draw_arrow(
    canvas: &mut Canvas,
    p: &Palette,
    region: Rect,
    label: &str,
    direction: (isize, isize),
) {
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
    canvas.triangle(arrow_x.max(0) as usize, center_y, 12, direction, p.arrow);
    if !mark.is_empty() {
        let size = if mark.chars().any(|ch| ch as u32 > 0x7F) {
            16
        } else {
            14
        };
        canvas.text_centered(
            mark,
            region.x + region.width / 2 + 18,
            center_y + 2,
            size,
            p.key_text,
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
