//! TC800 code-drawn device skin: straight bar with a 16-gray LCD and an
//! 8x8 QWERTY keypad (distinct from the 6x10 keypads of the earlier models).

use wqxemu_core::KeyDef;

use super::{Canvas, Rect, SZ_INFO, SZ_KEY, SZ_TAG};

const KEY_COLUMNS: [usize; 8] = [141, 256, 371, 486, 601, 716, 831, 946];
const KEY_ROWS: [usize; 8] = [762, 848, 934, 1020, 1106, 1192, 1278, 1364];

/// Clickable region of a TC800 key. `drow`/`dcol` map directly to the 8x8
/// matrix coordinates so painting, pressed feedback and hit-testing agree.
pub(super) fn key_region(def: &KeyDef) -> Option<Rect> {
    if def.drow >= 8 || def.dcol >= 8 {
        return None;
    }
    Some(Rect::centered(
        KEY_COLUMNS[def.dcol as usize],
        KEY_ROWS[def.drow as usize],
        104,
        74,
    ))
}

pub(super) fn draw(canvas: &mut Canvas, screen: Rect, layout: &[KeyDef]) {
    canvas.gradient_rounded_rect(
        Rect {
            x: 38,
            y: 28,
            width: 1010,
            height: 1394,
        },
        34,
        0xB8BCC0,
        0xA4A8AC,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 54,
            y: 44,
            width: 978,
            height: 646,
        },
        26,
        0xE4E5E6,
        0xD6D7D9,
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 54,
            y: 716,
            width: 978,
            height: 690,
        },
        28,
        0xCFD1D2,
        0xC2C4C5,
    );

    let bezel = Rect {
        x: screen.x - 14,
        y: screen.y - 14,
        width: screen.width + 28,
        height: screen.height + 32,
    };
    canvas.rounded_rect(bezel, 8, 0x3E4246);
    canvas.rounded_rect(screen, 4, 0x8D9E78);

    canvas.text_centered("文曲星", 245, 84, 22, 0x6A6E72);
    canvas.text_centered("TC800", 385, 84, SZ_INFO, 0x6A6E72);
    canvas.text_centered("Electronic dictionary", 543, 664, SZ_TAG, 0x8E9296);

    for def in layout {
        if let Some(region) = key_region(def) {
            canvas.gradient_rounded_rect(region, 10, 0xF2F3F4, 0xD8DADC);
            canvas.text_centered(
                def.label,
                region.x + region.width / 2,
                region.y + region.height / 2,
                SZ_KEY,
                0x2A2E32,
            );
        }
    }
}
