//! NC3000 code-drawn device skin.

use wqxemu_core::{KeyDef, MachineModel};

use super::{
    draw_aux_button, draw_keys, nc_chassis, nc_glass, Canvas, Rect, SZ_TAG, SZ_TEXT, WHITE,
};
pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef], model_label: &str) {
    nc_chassis(canvas, MachineModel::Nc3000);
    canvas.rounded_rect(Rect::centered(537, 294, 802, 348), 7, 0x343C31);
    nc_glass(
        canvas,
        Rect {
            width: 800,
            ..screen
        },
        0x86A772,
        0x77955D,
    );
    for (index, caption) in ["同反义", "根查字", "解析", "例句"].iter().enumerate() {
        let y = 151 + index * 64;
        canvas.text_centered_bold(caption, 899, y, 16, 0x141912);
        canvas.text_centered(&format!("F{}", index + 1), 970, y, 16, 0x151519);
    }
    for i in 0..9 {
        canvas.circle(285 + i * 66, 496, 12, 0x636263);
        canvas.text_centered(&(i + 1).to_string(), 285 + i * 66, 496, 20, 0xFFFFFF);
    }
    for j in 0..3 {
        for i in 0..17 {
            canvas.circle(269 + i * 41, 526 + j * 17, 3, 0x696869);
        }
    }
    canvas.text_centered_bold("文曲星", 218, 88, 40, 0x767476);
    canvas.text_centered_italic(model_label, 375, 94, 32, 0x666466);
    canvas.rounded_rect(Rect::centered(161, 538, 138, 98), 16, 0xD1C8AC);
    canvas.rounded_rect(Rect::centered(113, 519, 39, 36), 6, 0xFBE341);
    canvas.text_centered_bold("剑桥", 117, 504, 20, 0x191726);
    canvas.text_centered("AHD", 118, 522, 16, 0x202024);
    for (x, y, color) in [(155, 528, 0x114F94), (194, 535, 0xA5251D)] {
        canvas.rounded_rect(Rect::centered(x + 3, y - 2, 43, 57), 3, 0x201B1E);
        canvas.rounded_rect(Rect::centered(x, y, 35, 53), 2, color);
        canvas.line(x - 13, y - 25, x + 13, y - 25, 3, WHITE);
        let flag = if x == 155 { y - 11 } else { y + 5 };
        canvas.rounded_rect(Rect::centered(x, flag, 34, 15), 1, 0x153A73);
        for dy in [6, 19] {
            canvas.line(x - 16, flag - 6, x + 16, flag + dy - 13, 3, 0xCE453D);
        }
        canvas.line(x, flag - 7, x, flag + 7, 3, 0xE4423B);
        canvas.line(x - 16, flag, x + 16, flag, 3, 0xE4423B);
    }
    canvas.rounded_rect(Rect::centered(196, 575, 57, 12), 5, 0xE8CB43);
    canvas.text_centered_bold("双授权", 188, 579, 14, 0x1C1717);
    canvas.gradient_rounded_rect(Rect::centered(543, 625, 946, 51), 4, 0xB8B7B7, 0xDBD9D9);
    canvas.text_centered("Electronic dictionary", 543, 623, 36, 0x454444);
    for (y, h, a, b) in [
        (713, 17, 0xA4A2A2, 0xF3F2F3),
        (730, 22, 0xF3F2F3, 0xA2A1A1),
        (752, 18, 0xA2A1A1, 0xD9D9D9),
    ] {
        canvas.gradient_rounded_rect(
            Rect {
                x: 62,
                y,
                width: 960,
                height: h,
            },
            1,
            a,
            b,
        );
    }
    for i in 0..23 {
        for j in 0..10 {
            let (x, y) = (79 + (i * 178 + 3) / 10, 792 + (j * 163 + 5) / 10);
            if (115..173).contains(&x) && !(853..918).contains(&y) {
                continue;
            }
            canvas.circle(x, y + 1, 6, 0xFAF9FA);
            canvas.circle(
                x,
                y,
                if i >= 9 { 6 } else { 5 },
                if (9..23).contains(&i) {
                    0x100F12
                } else {
                    0x858586
                },
            );
            if !(9..23).contains(&i) {
                canvas.circle(x, y, 3, 0xD1D0D1);
            }
        }
    }
    canvas.line(58, 966, 1026, 966, 4, 0xBEBDBE);
    draw_keys(canvas, MachineModel::Nc3000, layout);

    canvas.text_centered("ON/OFF", 140, 780, SZ_TAG, 0x2F55B4);
    canvas.circle(132, 956, 28, 0x4E5256);
    canvas.circle(132, 956, 24, 0xC6C8CA);
    canvas.text_centered("网络", 132, 918, SZ_TAG, 0x2F55B4);
    for (x, label) in [(278, "发音"), (358, "报时"), (438, "网络")] {
        draw_aux_button(
            canvas,
            Rect::centered(x, 968, 64, 42),
            0xF3AB08,
            0xFFFFFF,
            label,
            SZ_TAG,
        );
    }

    // D-pad: beveled metal ring with arrows outside pointing inward, curved
    // silk-screen labels on the ring band, and the round navigator inside.
    // Outer bevel, then the flat silver band that carries the labels.
    canvas.circle(905, 895, 90, 0xE8E8E8);
    canvas.ring(905, 895, 89, 3, 0x8A8A8A);
    canvas.ring(905, 895, 86, 6, 0x5A5E62);
    canvas.ring(905, 895, 80, 6, 0x8E9296);
    canvas.circle(905, 895, 74, 0xC2C5C7);
    // Inner bevel leading into the navigator button.
    canvas.ring(905, 895, 52, 4, 0xB0B3B5);
    canvas.ring(905, 895, 48, 3, 0x8A8E92);
    canvas.circle(905, 895, 45, 0xC8CBCD);
    canvas.circle(905, 895, 41, 0x2A2E32);
    canvas.circle(905, 895, 37, 0x58718A);
    canvas.circle(897, 883, 29, 0x74899E);
    // Arrows outside the ring, pointing inward.
    canvas.triangle(905, 793, 7, (0, 1), 0x4E5256);
    canvas.triangle(905, 997, 7, (0, -1), 0x4E5256);
    canvas.triangle(806, 895, 7, (1, 0), 0x4E5256);
    canvas.triangle(1005, 895, 7, (-1, 0), 0x4E5256);
    // Only reproduce legible portions of the worn ring labels.
    canvas.text_arc("查看/A·P", 905, 895, 61.0, SZ_TEXT, 0x2A2E32, true);
    canvas.text_arc("发音/输", 897, 895, 61.0, SZ_TEXT, 0x2A2E32, false);

    canvas.text_centered("翻", 965, 885, 16, 0x252427);
    canvas.text_centered("页", 965, 906, 16, 0x252427);
}
