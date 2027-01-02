//! TC1000 / TC1000S code-drawn device skins.
//!
//! Both models share the same 6x10 + hotkey geometry and only differ in
//! shell colors, keycap shape (round vs rounded square) and trim details.

use wqxemu_core::{KeyDef, MachineModel};

use super::{draw_gradient_button, Canvas, Rect, SZ_KEY, SZ_NUM, SZ_SMALL, SZ_TEXT};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Variant {
    Tc1000,
    Tc1000s,
}

const COLUMNS: [usize; 10] = [111, 207, 303, 399, 495, 591, 687, 783, 879, 975];
const ROWS: [usize; 4] = [1060, 1154, 1249, 1345];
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
            lower_top: 0xD7CFC6,
            lower_bottom: 0xD8CDC1,
            text: 0x2A2C30,
            brand: 0x544E46,
            caption: 0x2F3236,
            label_on_green: 0x33383A,
            dot_fill: 0x2E2E30,
            dot_text: 0xFFFFFF,
            hinge_bar_top: 0xE6CC90,
            hinge_bar_bottom: 0xBD9A5C,
            hinge_barrel_top: 0xE8E8EA,
            hinge_barrel_bottom: 0x5D5D60,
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
            key_border: 0x1D1D27,
            key_text: 0x2A2C30,
            blue_top: 0x3369B8,
            blue_bottom: 0x1B4C99,
            sublabel: 0x2E5CA6,
            superscript: 0x24262A,
            arrow: 0xC42A34,
            lcd_background: 0x697463,
        },
        Variant::Tc1000s => Palette {
            rim_top: 0x222226,
            rim_bottom: 0x131314,
            upper_top: 0x1A1B1D,
            upper_bottom: 0x111214,
            lower_top: 0x27272A,
            lower_bottom: 0x202024,
            text: 0xECEEF0,
            brand: 0xF2F2F4,
            caption: 0xD8DADC,
            label_on_green: 0x2E3430,
            dot_fill: 0xF2F2F2,
            dot_text: 0x1A1A1C,
            hinge_bar_top: 0x242527,
            hinge_bar_bottom: 0x0C0D0F,
            hinge_barrel_top: 0xE6E6E8,
            hinge_barrel_bottom: 0x515155,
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
    let (key_width, key_height) = if compact { (76, 68) } else { (74, 68) };
    match (def.drow, def.dcol) {
        (0, col @ 0..=5) => Some(Rect::centered(HOTKEY_X[col as usize], 867, 96, 50)),
        (0, 6) => Some(Rect::centered(
            632,
            958,
            if compact { 78 } else { 62 },
            if compact { 48 } else { 62 },
        )),
        (1, col @ 2..=5) => Some(Rect::centered(
            FKEY_X[col as usize - 2],
            958,
            if compact { 78 } else { 88 },
            48,
        )),
        (1, 8) => Some(Rect::centered(pwr_x, 932, 56, 56)),
        (1, 9) => Some(Rect::centered(
            737,
            958,
            if compact { 78 } else { 62 },
            if compact { 48 } else { 62 },
        )),
        (row @ 2..=5, col @ 0..=9) => Some(Rect::centered(
            COLUMNS[col as usize] - usize::from(compact),
            (if compact {
                [1060, 1155, 1250, 1345]
            } else {
                ROWS
            })[(row - 2) as usize],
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
            x: 41,
            y: 0,
            width: 1004,
            height: 679,
        },
        36,
        p.rim_top,
        p.rim_bottom,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 63,
            y: 20,
            width: 958,
            height: 618,
        },
        22,
        p.upper_top,
        p.upper_bottom,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 44,
            y: 744,
            width: 998,
            height: 690,
        },
        22,
        p.lower_top,
        p.lower_bottom,
    );

    if compact {
        for x in [49, 1036] {
            canvas.gradient_rounded_rect(Rect::centered(x, 338, 15, 655), 7, 0xEBE3D8, 0xA39380);
        }
    }
    // Top clasp.
    canvas.rounded_rect(Rect::centered(548, 10, 88, 26), 8, 0xB8B0A2);
    canvas.rounded_rect(Rect::centered(548, 9, 78, 18), 6, 0xD6CFC2);

    // Brushed horizontal lines on the lower part of the top cover.
    for (x, w) in [(136, 177), (543, 633), (947, 181)] {
        super::barrel(
            canvas,
            Rect::centered(x, 15, w, 30),
            6,
            p.hinge_cap_bottom,
            if compact { 0x3F3F42 } else { 0xFFE4B3 },
        );
    }
    super::barrel(
        canvas,
        Rect::centered(546, 16, 82, 32),
        6,
        p.hinge_cap_bottom,
        0xFFF5E1,
    );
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
            x: 139,
            y: 88,
            width: 810,
            height: 386,
        }
    } else {
        Rect {
            x: 141,
            y: 91,
            width: 809,
            height: 384,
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
    canvas.text_centered_bold("文曲星", 181, 48, 40, p.brand);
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
        canvas.text_centered(label, HOTKEY_X[index], 807, 20, p.caption);
    }
    // F-key captions.
    for (index, label) in FKEY_CAPTIONS.iter().enumerate() {
        canvas.text_centered(label, FKEY_X[index] + 10, 912, 20, 0xEFEFF1);
    }
    for (ch, x, y) in [
        ("视", 695, 920),
        ("听", 726, 904),
        ("教", 749, 904),
        ("材", 779, 920),
    ] {
        canvas.text_centered(ch, x, y, 16, 0xEEEEEE);
    }
    if !compact {
        canvas.ring(842, 957, 41, 3, p.panel_decor);
    }
    canvas.rounded_rect(Rect::centered(540, 1409, 102, 36), 2, 0x58504B);
    super::barrel(
        canvas,
        Rect::centered(540, 1413, 88, 29),
        4,
        0x655E58,
        if compact { 0xFFFFFF } else { 0xADA49C },
    );
    super::barrel(
        canvas,
        Rect::centered(543, 1438, 132, 17),
        6,
        0x766F68,
        0xF1F1F1,
    );
    draw_style(
        canvas,
        &p,
        &HotStyle::Net,
        Rect::centered(
            842,
            958,
            if compact { 78 } else { 62 },
            if compact { 48 } else { 62 },
        ),
        "发音",
        20,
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
            canvas.text_centered("完整内置", 148, 573, 20, 0x4E4E4E);
            for (right, y) in [(308, 558), (388, 586)] {
                for d in [0, 3] {
                    canvas.line(210 + d, y - 9 + d, 216, y - 9 + d, 1, 0x484441);
                    canvas.line(210 + d, y - 9 + d, 210 + d, y + 3, 1, 0x484441);
                    canvas.line(right - 6, y + 9 - d, right - d, y + 9 - d, 1, 0x484441);
                    canvas.line(right - d, y - 3, right - d, y + 9 - d, 1, 0x484441);
                }
            }
            canvas.text_centered("新华词典", 260, 558, 20, 0x4E4E4E);
            canvas.text_centered("剑桥美国英语词典", 300, 586, 20, 0x4E4E4E);
            for (x, ch) in [(806, "纯"), (858, "音"), (912, "王")] {
                canvas.text_centered(ch, x, 572, if ch == "音" { 48 } else { 34 }, 0x2C2C2C);
            }
            canvas.text_centered_bold("www.ggv.com.cn", 543, 647, 28, 0x3A3A3A);
        }
        Variant::Tc1000s => {
            canvas.text_centered("完整内置", 148, 573, 20, 0xB0B4B8);
            // Dictionary promo badge.
            canvas.rounded_rect(Rect::centered(304, 570, 208, 78), 12, 0xE4E4E8);
            canvas.gradient_rounded_rect(Rect::centered(304, 570, 198, 68), 9, 0x4E8AE0, 0xE86AA8);
            // Angled book and white page block.
            for i in 0..49 {
                canvas.line(247 + i, 575 - i / 6, 247 + i, 588 - i / 6, 1, 0xFFFFFF);
                canvas.line(215 + i, 552 - i / 6, 247 + i, 575 - i / 6, 1, 0xDF142A);
            }
            canvas.text_centered("剑桥", 350, 557, 24, 0xFFFFFF);
            canvas.text_centered("国际英语辞典", 348, 584, 16, 0xFFFFFF);
            for (x, ch, color) in [
                (806, "纯", 0xFFFFFF),
                (858, "音", 0xF06AA0),
                (912, "王", 0xFFFFFF),
            ] {
                canvas.text_centered(ch, x, 572, if ch == "音" { 48 } else { 34 }, color);
            }
            canvas.text_centered_bold("www.ggv.com.cn", 543, 647, 28, 0xE4E6E8);
        }
    }
}

fn draw_hinge(canvas: &mut Canvas, p: &Palette, compact: bool) {
    let y = 707;
    super::barrel(
        canvas,
        Rect::centered(543, y, 994, 62),
        15,
        p.hinge_bar_bottom,
        p.hinge_bar_top,
    );
    for x in [87, 999] {
        super::barrel(
            canvas,
            Rect::centered(x, y, 89, 59),
            14,
            p.hinge_cap_bottom,
            if compact { p.hinge_cap_top } else { 0xF3EADB },
        );
    }
    for x in if compact { [188, 895] } else { [211, 869] } {
        super::barrel(
            canvas,
            Rect::centered(x, y, if compact { 124 } else { 148 }, 66),
            4,
            p.hinge_barrel_bottom,
            p.hinge_barrel_top,
        );
    }
}

fn draw_panel_decor(canvas: &mut Canvas, p: &Palette, compact: bool) {
    if compact {
        // Left lightning mark and two grille clusters.
        lightning(canvas, 74, 862, p.panel_decor);
        for cx in [158, 947] {
            for row in 0..4 {
                for col in 0..4 - row {
                    grille_capsule(
                        canvas,
                        Rect::centered(cx + 17 * col + row * 8 - 25, 840 + row * 16, 16, 9),
                        p.panel,
                    );
                }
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
                if matches!(style, HotStyle::Net) {
                    region.height / 2
                } else {
                    12
                },
                p.hotkey_border,
                p.hotkey_top,
                p.hotkey_bottom,
            );
        }
    }
    canvas.text_centered_bold(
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
            draw_gradient_button(
                canvas,
                region,
                if compact { 24 } else { 12 },
                p.key_border,
                p.fkey_top,
                p.fkey_bottom,
            );
            canvas.text_centered_bold(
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
                "ON/",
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

    let radius = if compact { 13 } else { region.height / 2 };
    if (def.drow, def.dcol) == (3, 9) {
        draw_gradient_button(
            canvas,
            region,
            radius,
            p.pink_border,
            p.pink_top,
            p.pink_bottom,
        );
        let x = region.x + region.width / 2;
        canvas.text_centered("输入", x, region.y + region.height / 2, 22, p.pink_text);
        canvas.text_centered_bold("MR", x + 17, region.y - 12, 16, p.superscript);
        return;
    }
    if compact {
        canvas.rounded_rect(region, 14, 0xAEACAF);
        let inset = |n| Rect {
            x: region.x + n,
            y: region.y + n,
            width: region.width - 2 * n,
            height: region.height - 2 * n,
        };
        canvas.rounded_rect(inset(1), 13, p.key_border);
        canvas.gradient_rounded_rect(inset(5), 9, p.key_top, p.key_bottom);
    } else {
        draw_gradient_button(
            canvas,
            region,
            radius,
            p.key_border,
            p.key_top,
            p.key_bottom,
        );
    }
    keypad_legend(canvas, def, region, p, if compact { 1 } else { 0 });
}

/// The TC1000 pair and TC808 share a scientific keypad and shifted functions.
pub(super) fn tc808_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect) {
    keypad_legend(canvas, def, region, &palette(Variant::Tc1000), 2);
}
fn keypad_legend(canvas: &mut Canvas, def: &KeyDef, region: Rect, p: &Palette, style: u8) {
    let (x, y) = (region.x + region.width / 2, region.y + region.height / 2);
    let (r, k) = (def.drow, def.dcol);
    let body = p.key_text;
    let shifted = p.superscript;
    let sub = p.sublabel;
    let sy = region.y - if style == 2 { 11 } else { 12 };
    if let Some(sup) = superscript(def) {
        canvas.text_centered_bold(sup, x + 15, sy, if style == 1 { 20 } else { 16 }, shifted);
    }
    if (r, k) == (4, 2) {
        canvas.ring(x + 6, sy - 3, 3, 1, shifted);
        for dx in [13, 21, 25] {
            canvas.line(x + dx, sy, x + dx + 2, sy - 6, 1, shifted);
        }
    }
    if (r, k) == (2, 9) {
        let cx = x + 14;
        canvas.ellipse(cx, sy + 3, 8, 5, shifted);
        canvas.circle(cx, sy + 3, 2, p.lower_top);
        canvas.line(cx - 10, sy - 3, cx - 4, sy - 7, 3, shifted);
        canvas.line(cx - 4, sy - 7, cx + 4, sy - 7, 3, shifted);
        canvas.line(cx + 4, sy - 7, cx + 10, sy - 3, 3, shifted);
    }
    if r == 5 {
        let (label, pos) = match k {
            1 => ("SHIFT", x + 6),
            2 => ("反查", x - 34),
            4 => ("续查", x),
            5 => ("−", x),
            _ => ("", x),
        };
        canvas.text_centered_bold(label, pos, sy, 16, shifted);
        if k == 2 {
            canvas.text_centered_bold("CAPS", x + 25, sy, 16, shifted);
        }
        if k == 6 {
            canvas.line(x - 49, sy, x - 45, sy + 6, 3, shifted);
            canvas.line(x - 45, sy + 6, x - 38, sy - 6, 3, shifted);
        }
    }
    if let Some(number) = numeric_legend(def) {
        let bx = x + 15;
        canvas.gradient_rounded_rect(
            Rect::centered(bx, y, 29, region.height - 16),
            if style == 0 { 14 } else { 5 },
            p.blue_top,
            p.blue_bottom,
        );
        if r == 5 && k == 5 {
            canvas.circle(x - 15, y, 3, body);
            canvas.circle(bx, y, 3, super::WHITE);
        } else {
            canvas.text_centered(number, bx, y, 24, super::WHITE);
            if r == 5 {
                canvas.text_centered("符", x - 15, y - 10, 16, body);
                canvas.text_centered("号", x - 15, y + 9, 16, body);
            } else {
                canvas.text_centered(
                    main_label(def).split('/').next().unwrap_or_default(),
                    x - 16,
                    y,
                    28,
                    body,
                );
            }
        }
    } else if let Some(dir) = arrow_direction(def.label) {
        let label = match (r, k) {
            (4, 7) => "税",
            (4, 8) => "−",
            (4, 9) => "M−",
            (5, 8) => "+",
            (5, 9) => "M+",
            _ => "",
        };
        let ax = x - if label.is_empty() { 0 } else { 13 };
        if r == 4 && k != 8 {
            for dy in [0, 13] {
                canvas.triangle(ax, y + 6 - dy, 7, dir, p.arrow);
            }
        } else {
            canvas.triangle(ax, y, 9, dir, p.arrow);
        }
        canvas.text_centered(
            label,
            x + 14,
            y + 3,
            if label == "税" { 20 } else { 16 },
            if label == "税" { body } else { sub },
        );
    } else if r == 5 {
        let name = main_label(def);
        if k == 3 || k == 6 {
            canvas.text_centered_bold(name, x - 4, y - 9, 20, body);
            canvas.text_centered_bold(
                if k == 3 { "AC" } else { "=" },
                x + 8,
                y + 11,
                16,
                if k == 3 { p.arrow } else { sub },
            );
        } else {
            canvas.text_centered_bold(name, x, y, 20, if k == 0 { p.arrow } else { body });
        }
    } else {
        canvas.text_centered(main_label(def), x - 15, y, 28, body);
        if let Some((text, red)) = sublabel(def) {
            canvas.text_centered_bold(
                text,
                x + 14,
                y + 5,
                match text.chars().count() {
                    1 => 20,
                    2 => 16,
                    _ => 14,
                },
                if red { p.arrow } else { sub },
            );
        }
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
        (4, 3) => Some(("C", true)),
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

        _ => None,
    }
}
