//! Printed legends on the four-row PC scientific keypads.
use super::{Canvas, Rect};
use wqxemu_core::MachineModel::{self, *};

pub(super) fn draw(canvas: &mut Canvas, model: MachineModel, region: Rect, row: u8, col: u8) {
    let (x, y) = (region.x + region.width / 2, region.y + region.height / 2);
    let traditional = model == Pc700;
    let media = matches!(model, Pc1010 | Pc1300 | Pc2300);
    let power = matches!(model, Pc200 | Pc220 | Pc260 | Pc270 | Pc506);
    let finance = matches!(model, Pc200 | Pc220 | Pc260 | Pc270 | Pc500 | Pc505);
    let white = 0xFCFCFF;
    let dark = 0x191C31;
    let (ink, sub, accent, bubble, number) = match model {
        Pc700 | Pc1000a => (white, 0x8BE2D1, 0xFFEA72, 0x89E5D3, dark),
        Pc1010 | Pc2300 => (white, 0x12234F, 0xAA1738, 0x36548E, white),
        Pc1300 => (dark, 0x162344, 0xB12731, 0x326DB8, white),
        Pc560 => (dark, 0x171B3E, 0xEC6EAA, 0x272878, white),
        Pc506 => (dark, 0x1B568A, 0xDA2447, 0x1588AD, white),
        Pc530 => (white, 0x111B30, 0x8F2639, 0x263969, white),
        Pc500 | Pc505 => (white, 0xFFF4BF, 0x90E0E1, 0xFFEE83, dark),
        Pc270 => (white, 0xFFF6D1, 0x89DEEB, 0xF5EBBD, dark),
        Pc260 => (white, 0xD0EBF6, 0xEFDB99, 0xC3E2F2, dark),
        Pc200 | Pc220 => (white, 0x75DFD5, 0x9CC6ED, 0x35CCC1, dark),
        _ => return,
    };
    let tax = if traditional { "稅" } else { "税" };
    let key = (row, col);
    let digit = match key {
        (0..=2, 4..=6) => Some(7 - row * 3 + col - 4),
        (3, 4) => Some(0),
        _ => None,
    };
    let tiny = region.height < 50;
    if digit.is_some() || key == (3, 5) {
        let half = region.height / 2 - 8;
        for dy in 0..=half * 2 {
            let bend = dy.abs_diff(half).pow(2) * 4 / half.pow(2);
            canvas.line(
                x + 3 - bend.min(3),
                y + dy - half,
                x + region.width / 2 - 9 - bend,
                y + dy - half,
                1,
                bubble,
            );
        }
        if let Some(d) = digit {
            canvas.text_centered_bold(
                &d.to_string(),
                x + 16,
                y,
                if tiny { 24 } else { 28 },
                number,
            );
            if d == 0 {
                canvas.text_centered("符", x - 16, y - 8, 16, ink);
                canvas.text_centered(
                    if traditional { "號" } else { "号" },
                    x - 16,
                    y + 8,
                    16,
                    ink,
                );
            }
        } else {
            canvas.circle(x - 15, y, 4, ink);
            canvas.circle(x + 16, y, 4, number);
        }
    }
    if matches!(key, (0, _) | (1, 0..=8) | (2, 0..=6)) {
        let ch =
            ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"][row as usize].as_bytes()[col as usize] as char;
        canvas.text_centered_bold(&ch.to_string(), x - 18, y, if tiny { 24 } else { 28 }, ink);
        if digit.is_some() {
            return;
        }
        let text = match row {
            0 => ["sin", "cos", "tan", "1/X", "", "", "", "%", "÷", "MC"][col as usize],
            1 => ["log", "ln", "xʸ", "√", "", "", "", "", "×"][col as usize],
            _ => ["(", "π", "EXP", "C"][col as usize],
        };
        if key == (1, 7) {
            canvas.text_centered("+", x + 6, y - 5, 16, sub);
            canvas.line(x + 6, y + 10, x + 24, y - 9, 1, sub);
            canvas.text_centered("−", x + 25, y + 7, 16, sub);
        } else {
            let color = if key == (2, 3) { accent } else { sub };
            let size = match text.chars().count() {
                1 => 24,
                2 => 16,
                _ => 14,
            };
            canvas.text_centered_bold(text, x + 15, y + 3, size, color);
        }
        return;
    }
    match key {
        (1, 9) => {
            if matches!(model, Pc560 | Pc506 | Pc530) {
                canvas.text_centered("输", x - 17, y - 8, 16, dark);
                canvas.text_centered("入", x - 17, y + 8, 16, dark);
                canvas.text_centered_bold("MR", x + 13, y + 2, 16, sub);
            } else {
                canvas.text_centered_bold("MR", x + 10, y + 5, 16, sub);
            }
        }
        (2, 7) if finance => canvas.text_centered_bold("增值税", x, y, 16, ink),
        (2, 9) if finance => {
            canvas.text_centered("输入", x - 7, y - 7, 16, ink);
            canvas.text_centered("M−", x + 13, y + 9, 14, sub);
        }
        (3, 0..=2) => {
            let text = match col {
                0 => "求助",
                1 if power => "求助",
                1 if traditional => "中英數",
                1 => "中英数",
                2 if power => "中英数",
                _ => "输入法",
            };
            let color = if text == "求助" {
                if model == Pc560 {
                    dark
                } else if matches!(model, Pc530 | Pc506 | Pc1300 | Pc1010 | Pc2300) {
                    0xAC1830
                } else {
                    accent
                }
            } else {
                ink
            };
            canvas.text_centered_bold(text, x, y, if text == "求助" { 20 } else { 16 }, color);
        }
        (3, 3) => {
            canvas.text_centered_bold("跳出", x - 6, y - 8, 16, ink);
            canvas.text_centered_bold("AC", x + 12, y + 9, 16, accent);
        }
        (3, 6) => {
            canvas.text_centered_bold("空格", x - 6, y - 7, 16, ink);
            canvas.text_centered_bold("=", x + 11, y + 8, 16, sub);
        }
        (2..=3, 7..=9) => {
            let dir = match key {
                (2, 9) | (3, 8) => (0, 1),
                (3, 7) => (-1, 0),
                (3, 9) => (1, 0),
                _ => (0, -1),
            };
            let label = match key {
                (2, 7) => tax,
                (2, 8) => "−",
                (2, 9) => "M−",
                (3, 8) => "+",
                (3, 9) => "M+",
                _ => "",
            };
            let ax = if label.is_empty() && !media {
                x
            } else {
                x - 15
            };
            if row == 2 && col != 8 {
                for yy in [y - 6, y + 6] {
                    canvas.triangle(ax, yy, 7, dir, accent);
                }
            } else {
                canvas.triangle(ax, y, 9, dir, accent);
            }
            if media && row == 3 && col != 8 {
                let side = if col == 7 { ax - 12 } else { ax + 12 };
                canvas.line(side, y - 10, side, y + 10, 3, accent);
            }
            canvas.text_centered_bold(
                label,
                x + 15,
                y + 3,
                if label.starts_with('M') { 14 } else { 20 },
                if label == tax { ink } else { sub },
            );
        }
        _ => {}
    }
}

/// Shifted functions sit between the printed rows, independent of cap shape.
pub(super) fn captions(
    canvas: &mut Canvas,
    model: MachineModel,
    columns: [usize; 10],
    rows: [usize; 4],
    color: u32,
) {
    let finance = matches!(model, Pc200 | Pc220 | Pc260 | Pc270 | Pc500 | Pc505);
    let media = matches!(model, Pc1010 | Pc1300 | Pc2300);
    let gap = rows[1] - rows[0];
    let size = if gap < 80 { 14 } else { 16 };
    for (row, labels) in [
        ["sin⁻¹", "cos⁻¹", "tan⁻¹", "hyp", "", "", "", "", "#", ""],
        [
            "10ˣ",
            "eˣ",
            "ʸ√x",
            "x²",
            "",
            "",
            "",
            if finance { "" } else { "?" },
            "*",
            if finance {
                "?"
            } else if matches!(model, Pc506 | Pc560) {
                ""
            } else {
                "输入"
            },
        ],
        [
            ")",
            "X!",
            "°'''",
            "",
            "",
            "",
            "",
            if finance { "继续" } else { "" },
            "",
            "",
        ],
    ]
    .iter()
    .enumerate()
    {
        let y = rows[row] - gap / 2;
        for (i, label) in labels.iter().enumerate() {
            canvas.text_centered_bold(
                label,
                columns[i] + if i == 7 && row == 2 { 0 } else { 14 },
                y,
                size,
                color,
            );
        }
        let x = columns[9];
        if row == 0 {
            canvas.ellipse(x + 14, y + 3, 8, 4, color);
            canvas.circle(x + 14, y + 3, 2, if finance { 0x434348 } else { 0xC2BFC0 });
            canvas.line(x + 4, y - 3, x + 10, y - 6, 3, color);
            canvas.line(x + 10, y - 6, x + 18, y - 6, 3, color);
            canvas.line(x + 18, y - 6, x + 24, y - 3, 3, color);
        } else if finance {
            let ax = x - 17;
            canvas.line(ax, y - 6, ax, y + 6, 3, color);
            canvas.triangle(
                ax,
                if row == 1 { y - 4 } else { y + 4 },
                4,
                if row == 1 { (0, -1) } else { (0, 1) },
                color,
            );
        }
    }
    let y = rows[3] - gap / 2;
    let shift = if matches!(model, Pc200 | Pc220 | Pc260 | Pc270 | Pc506) {
        2
    } else {
        1
    };
    canvas.text_centered_bold("SHIFT", columns[shift], y, size, color);
    if !finance {
        if shift == 1 {
            canvas.text_centered_bold(
                if media { "反查 CAPS" } else { "CAPS" },
                columns[2],
                y,
                size,
                color,
            );
        }
        canvas.text_centered_bold(
            if media { "续查" } else { "继续" },
            columns[4],
            y,
            16,
            color,
        );
    }
    canvas.text_centered_bold("−", columns[5], y, 20, color);
    if media || model == Pc1000a {
        let x = columns[6];
        canvas.line(x - 6, y, x - 2, y + 6, 3, color);
        canvas.line(x - 2, y + 6, x + 7, y - 7, 3, color);
    }
}
