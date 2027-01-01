//! Shared frame, side rails and curved nameplate for the portrait GP series.
use super::{mix, Canvas, Rect};

pub(super) fn span(profile: &[(u16, u16, u16)], y: usize) -> Option<(usize, usize)> {
    if y < profile[0].0 as usize || y > profile[profile.len() - 1].0 as usize {
        return None;
    }
    for pair in profile.windows(2) {
        let (y0, l0, r0) = pair[0];
        let (y1, l1, r1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as i64;
            let t = (y - y0 as usize) as i64;
            let left = l0 as i64 + (l1 as i64 - l0 as i64) * t / d;
            let right = r0 as i64 + (r1 as i64 - r0 as i64) * t / d;
            return Some((left.max(0) as usize, right.max(0) as usize));
        }
    }
    None
}

fn arc_y(curve: &[(u16, u16)], x: usize) -> usize {
    if x <= curve[0].0 as usize {
        return curve[0].1 as usize;
    }
    for pair in curve.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if x >= x0 as usize && x <= x1 as usize {
            let d = (x1 - x0).max(1) as i64;
            let t = (x - x0 as usize) as i64;
            return (y0 as i64 + (y1 as i64 - y0 as i64) * t / d).max(0) as usize;
        }
    }
    curve[curve.len() - 1].1 as usize
}

/// Piecewise-linear colour ramp.
pub(super) fn ramp(stops: &[(u16, u32)], y: usize) -> u32 {
    if y <= stops[0].0 as usize {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (y0, c0) = pair[0];
        let (y1, c1) = pair[1];
        if y >= y0 as usize && y <= y1 as usize {
            let d = (y1 - y0).max(1) as i64;
            let t = (y - y0 as usize) as i64;
            return mix(c0, c1, (d - t) as u32, t as u32);
        }
    }
    stops[stops.len() - 1].1
}

/// A rounded rail is brightest near the middle and dark at both seams.
pub(super) fn side_rails(
    canvas: &mut Canvas,
    right: usize,
    profile: &[(u16, u16, u16)],
    stops: &[(u16, u32)],
    edge: u32,
    seam: u32,
) {
    for y in 4..1400 {
        let Some((left, end)) = span(profile, y) else {
            continue;
        };
        let face = ramp(stops, y);

        let shine = mix(face, 0xFFFFFF, 7, 1);
        for (a, b) in [(left, 135), (right, end)] {
            if b <= a + 1 {
                continue;
            }
            let mid = (a + b) / 2;
            let start = mix(edge, face, 3, 1);
            let finish = mix(edge, face, 1, 2);
            for (x, last, first_color, last_color) in
                [(a, mid, start, shine), (mid, b, shine, finish)]
            {
                canvas.horizontal_gradient_rounded_rect(
                    Rect {
                        x,
                        y,
                        width: last - x + 1,
                        height: 1,
                    },
                    0,
                    first_color,
                    last_color,
                );
            }
        }
    }
    for x in [134, right] {
        canvas.line(x, 24, x, 975, 3, seam);
        canvas.line(x + 3, 31, x + 3, 974, 1, 0xFFE7DC);
    }
}

/// Curved silver plate shared by both portrait models.
pub(super) fn draw_silver_plate(
    canvas: &mut Canvas,
    right: usize,
    profile: &[(u16, u16, u16)],
    curve: &[(u16, u16)],
    stops: &[(u16, u32)],
    silver: u32,
) {
    let top_edge = curve[0].1 as usize;
    let bottom_edge = curve
        .iter()
        .map(|&(_, y)| y as usize)
        .max()
        .unwrap_or(top_edge);
    for y in top_edge..=1446 {
        let Some((l, r)) = span(profile, y) else {
            continue;
        };
        let flare = (y - top_edge) / 27;
        let a = l.max(135 - flare);
        let b = r.min(right + flare);
        if b <= a {
            continue;
        }
        let color = ramp(stops, y);
        if y >= bottom_edge {
            canvas.rounded_rect(
                Rect {
                    x: a,
                    y,
                    width: b - a + 1,
                    height: 1,
                },
                0,
                color,
            );
        } else {
            for x in a..=b {
                if y >= arc_y(curve, x) {
                    canvas.rounded_rect(Rect::centered(x, y, 1, 1), 0, color);
                }
            }
        }
        if y < 1410 {
            for x in [a, b] {
                canvas.line(x, y, x, y, 3, 0x514942);
            }
        }
    }
    for x in 135..=right {
        let top = arc_y(curve, x);
        let height = 4 + (top.saturating_sub(974)) * 4 / 5;
        canvas.gradient_rounded_rect(
            Rect {
                x,
                y: top,
                width: 1,
                height,
            },
            0,
            0xFFFFFF,
            silver,
        );
        canvas.line(x, top, x, top, 3, 0x433B38);
    }
    // Layer the bevel of the stamped nameplate over its cast shadow.
    for (i, ch) in ["文", "曲", "星"].iter().enumerate() {
        let x = 455 + i * 87;
        let y = [1230, 1233, 1227][i];
        for (dx, dy, color) in [
            (6, 8, 0x948F8F),
            (4, 6, 0x4F4A4B),
            (1, 1, 0xFCFBFD),
            (3, 3, 0xDBD8DA),
        ] {
            canvas.text_centered_italic(ch, x + dx, y + dy, 72, color);
        }
    }
}
