// Model-specific keyboard layouts.
//
// Every Wenquxing model exposes an 8x8 keypad matrix, but the physical
// key arrangement (and therefore which PC key maps to which matrix
// position) differs per model. This module is the single source of
// truth for the frontends: it describes the on-screen keys (label, PC
// key hint) for each supported model so the desktop frontend can draw a
// virtual keypad and accept mouse clicks.

use std::collections::HashSet;

use crate::input::KEY_COUNT;
use crate::machine::MachineModel;

/// A frontend-independent physical keyboard key.
///
/// Frontends translate their native key codes into this type so every
/// frontend uses the same Wenquxing keypad mapping.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HostKey {
    Letter(char),
    Digit(u8),
    Function(u8),
    Return,
    Escape,
    Space,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    Period,
    Comma,
    Slash,
    LeftBracket,
    RightBracket,
    Backslash,
    Equals,
}

/// RetroPad buttons used by the frontends, with their libretro button IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum RetroPadButton {
    B = 0,
    Y = 1,
    Select = 2,
    Start = 3,
    Up = 4,
    Down = 5,
    Left = 6,
    Right = 7,
    A = 8,
    X = 9,
    L = 10,
    R = 11,
    L3 = 14,
}

const RETROPAD_KEYS: [(RetroPadButton, HostKey); 12] = [
    (RetroPadButton::B, HostKey::Escape),
    (RetroPadButton::Y, HostKey::Function(4)),
    (RetroPadButton::Select, HostKey::Function(11)),
    (RetroPadButton::Start, HostKey::Function(10)),
    (RetroPadButton::Up, HostKey::Up),
    (RetroPadButton::Down, HostKey::Down),
    (RetroPadButton::Left, HostKey::Left),
    (RetroPadButton::Right, HostKey::Right),
    (RetroPadButton::A, HostKey::Return),
    (RetroPadButton::X, HostKey::Function(1)),
    (RetroPadButton::L, HostKey::PageUp),
    (RetroPadButton::R, HostKey::PageDown),
];

/// Combined frontend input state for keyboard, controller, and pointer input.
#[derive(Clone, Debug)]
pub struct FrontendInputState {
    keyboard: HashSet<HostKey>,
    controller: HashSet<HostKey>,
    pointer: [bool; KEY_COUNT],
    applied: [bool; KEY_COUNT],
}

impl Default for FrontendInputState {
    fn default() -> Self {
        Self {
            keyboard: HashSet::new(),
            controller: HashSet::new(),
            pointer: [false; KEY_COUNT],
            applied: [false; KEY_COUNT],
        }
    }
}

impl FrontendInputState {
    pub fn set_keyboard_key(&mut self, key: HostKey, pressed: bool) {
        if pressed {
            self.keyboard.insert(key);
        } else {
            self.keyboard.remove(&key);
        }
    }

    /// Replace the keyboard snapshot without affecting pointer or controller input.
    pub fn set_keyboard_keys(&mut self, keys: impl IntoIterator<Item = HostKey>) {
        self.keyboard.clear();
        self.keyboard.extend(keys);
    }

    pub fn set_controller_key(&mut self, key: HostKey, pressed: bool) {
        if pressed {
            self.controller.insert(key);
        } else {
            self.controller.remove(&key);
        }
    }

    /// Sample the RetroPad bindings for this frame, releasing buttons that are up.
    pub fn set_retropad(&mut self, mut pressed: impl FnMut(RetroPadButton) -> bool) {
        for (button, key) in RETROPAD_KEYS {
            self.set_controller_key(key, pressed(button));
        }
    }

    pub fn set_pointer_key(&mut self, key_id: Option<u8>) {
        self.set_pointer_keys(key_id);
    }

    pub fn set_pointer_keys(&mut self, keys: impl IntoIterator<Item = u8>) {
        self.pointer.fill(false);
        for key in keys {
            if let Some(pressed) = self.pointer.get_mut(key as usize) {
                *pressed = true;
            }
        }
    }

    /// Forget the previously applied matrix after the emulated machine resets.
    pub fn reset_applied(&mut self) {
        self.applied.fill(false);
    }

    /// Release every emulated key after loading state that may contain input.
    pub fn release_all(&mut self, mut set_key: impl FnMut(u8, bool)) {
        for key_id in 0..KEY_COUNT {
            set_key(key_id as u8, false);
        }
        self.reset_applied();
    }

    /// Release all frontend inputs and forget the applied matrix.
    pub fn clear(&mut self) {
        self.keyboard.clear();
        self.controller.clear();
        self.pointer.fill(false);
        self.reset_applied();
    }

    pub fn pressed(&self) -> &[bool; KEY_COUNT] {
        &self.applied
    }

    /// Merge every input source and emit only keypad matrix changes.
    pub fn sync(&mut self, model: MachineModel, mut set_key: impl FnMut(u8, bool)) {
        let mut desired = self.pointer;
        for host_key in self.keyboard.iter().chain(&self.controller) {
            if let Some(key_id) = key_id_for_host_key(model, *host_key) {
                desired[key_id as usize] = true;
            }
        }

        for (key_id, (&next, &current)) in desired.iter().zip(&self.applied).enumerate() {
            if next != current {
                set_key(key_id as u8, next);
            }
        }
        self.applied = desired;
    }
}

/// A single on-screen key.
///
/// `drow`/`dcol` are the physical display position (6 rows x 10 cols,
/// matching the real Wenquxing keypad), while `row`/`col` are the keypad
/// matrix coordinates used for input.
#[derive(Clone, Copy, Debug)]
pub struct KeyDef {
    /// Physical display row (0-5).
    pub drow: u8,
    /// Physical display column (0-9).
    pub dcol: u8,
    /// Keypad matrix row (0-7).
    pub row: u8,
    /// Keypad matrix column (0-7).
    pub col: u8,
    /// Key-face label shown on the virtual keypad (ASCII).
    pub label: &'static str,
    /// PC key hint (e.g. "F5", "A", "UP"); empty when unmapped.
    pub hint: &'static str,
}

/// Key ID for a matrix position in the machine encoding.
///
/// Most models encode `key_id = row << 3 | col`, but the NC1020 family
/// (following the NC1020 reference implementation) encodes the opposite
/// way: `row = key_id % 8`, `col = key_id / 8`.
pub fn key_id_for(model: MachineModel, row: u8, col: u8) -> u8 {
    match model {
        MachineModel::Nc1020 => (col << 3) | row,
        _ => (row << 3) | col,
    }
}

fn key_has_alias(key: &KeyDef, expected: &str) -> bool {
    key.label
        .split('/')
        .chain(key.hint.split('/'))
        .any(|alias| alias == expected)
}

/// Resolve a physical keyboard key to the active model's keypad matrix.
pub fn key_id_for_host_key(model: MachineModel, host_key: HostKey) -> Option<u8> {
    if matches!(model, MachineModel::Gp150 | MachineModel::Gp160)
        && matches!(host_key, HostKey::Function(12) | HostKey::Delete)
    {
        return Some(0);
    }
    let fixed_alias = match host_key {
        HostKey::Return => Some("ENT"),
        HostKey::Escape => Some("ESC"),
        HostKey::Space => Some("SPC"),
        HostKey::Equals => Some("SPC"),
        HostKey::Backspace => Some("F2"),
        HostKey::Delete | HostKey::Function(12) if model == MachineModel::Nc1020 => Some("DEL"),
        HostKey::Delete if model == MachineModel::Cc880 => Some("DEL"),
        HostKey::Delete => Some("F12"),
        HostKey::Up => Some("UP"),
        HostKey::Down => Some("DN"),
        HostKey::Left => Some("LT"),
        HostKey::Right => Some("RT"),
        HostKey::PageUp | HostKey::Comma => Some("PGUP"),
        HostKey::PageDown | HostKey::Slash => Some("PGDN"),
        HostKey::Home => Some("HOME"),
        HostKey::Period => Some("."),
        HostKey::LeftBracket => Some("HELP"),
        HostKey::RightBracket => Some("SHIFT"),
        HostKey::Backslash => Some("IME"),
        HostKey::Letter(_) | HostKey::Digit(_) | HostKey::Function(_) => None,
    };

    layout_for(model)
        .iter()
        .find(|key| match host_key {
            HostKey::Function(12) if model == MachineModel::Nc1020 => key_has_alias(key, "DEL"),
            HostKey::Letter(letter) if letter.is_ascii_alphabetic() => {
                let expected = letter.to_ascii_uppercase();
                key.label
                    .split('/')
                    .chain(key.hint.split('/'))
                    .any(|alias| alias.len() == 1 && alias.starts_with(expected))
            }
            HostKey::Digit(digit) if digit <= 9 => {
                let expected = char::from(b'0' + digit);
                key.label
                    .split('/')
                    .chain(key.hint.split('/'))
                    .any(|alias| alias.len() == 1 && alias.starts_with(expected))
            }
            HostKey::Function(number) if (1..=12).contains(&number) => key
                .label
                .split('/')
                .chain(key.hint.split('/'))
                .any(|alias| {
                    alias
                        .strip_prefix('F')
                        .and_then(|value| value.parse::<u8>().ok())
                        == Some(number)
                }),
            _ => fixed_alias.is_some_and(|alias| key_has_alias(key, alias)),
        })
        .map(|key| key_id_for(model, key.row, key.col))
}

/// NC2000 keypad: standard 6x10 keypad with hotkeys in matrix column 1.
const LAYOUT_NC2000: &[KeyDef] = &[
    // Top row: hotkeys (英汉 名片 计算 行程 资料 时间 网络).
    KeyDef {
        drow: 0,
        dcol: 0,
        row: 3,
        col: 1,
        label: "DICT",
        hint: "F5",
    },
    KeyDef {
        drow: 0,
        dcol: 1,
        row: 4,
        col: 1,
        label: "CARD",
        hint: "F6",
    },
    KeyDef {
        drow: 0,
        dcol: 2,
        row: 5,
        col: 1,
        label: "CALC",
        hint: "F7",
    },
    KeyDef {
        drow: 0,
        dcol: 3,
        row: 2,
        col: 1,
        label: "MEMO",
        hint: "F8",
    },
    KeyDef {
        drow: 0,
        dcol: 4,
        row: 1,
        col: 1,
        label: "DATA",
        hint: "F9",
    },
    KeyDef {
        drow: 0,
        dcol: 5,
        row: 0,
        col: 1,
        label: "TIME",
        hint: "F10",
    },
    KeyDef {
        drow: 0,
        dcol: 6,
        row: 6,
        col: 1,
        label: "NET",
        hint: "F11",
    },
    // Function keys + power.
    KeyDef {
        drow: 1,
        dcol: 2,
        row: 0,
        col: 2,
        label: "F1",
        hint: "F1",
    },
    KeyDef {
        drow: 1,
        dcol: 3,
        row: 1,
        col: 2,
        label: "F2",
        hint: "F2",
    },
    KeyDef {
        drow: 1,
        dcol: 4,
        row: 2,
        col: 2,
        label: "F3",
        hint: "F3",
    },
    KeyDef {
        drow: 1,
        dcol: 5,
        row: 3,
        col: 2,
        label: "F4",
        hint: "F4",
    },
    KeyDef {
        drow: 1,
        dcol: 8,
        row: 0,
        col: 0,
        label: "ON",
        hint: "F12",
    },
    // QWERTY rows (matrix columns 4,5,6 and 3).
    KeyDef {
        drow: 2,
        dcol: 0,
        row: 0,
        col: 4,
        label: "Q",
        hint: "Q",
    },
    KeyDef {
        drow: 2,
        dcol: 1,
        row: 1,
        col: 4,
        label: "W",
        hint: "W",
    },
    KeyDef {
        drow: 2,
        dcol: 2,
        row: 2,
        col: 4,
        label: "E",
        hint: "E",
    },
    KeyDef {
        drow: 2,
        dcol: 3,
        row: 3,
        col: 4,
        label: "R",
        hint: "R",
    },
    KeyDef {
        drow: 2,
        dcol: 4,
        row: 4,
        col: 4,
        label: "T",
        hint: "T/7",
    },
    KeyDef {
        drow: 2,
        dcol: 5,
        row: 5,
        col: 4,
        label: "Y",
        hint: "Y/8",
    },
    KeyDef {
        drow: 2,
        dcol: 6,
        row: 6,
        col: 4,
        label: "U",
        hint: "U/9",
    },
    KeyDef {
        drow: 2,
        dcol: 7,
        row: 7,
        col: 4,
        label: "I",
        hint: "I",
    },
    KeyDef {
        drow: 2,
        dcol: 8,
        row: 0,
        col: 3,
        label: "O",
        hint: "O",
    },
    KeyDef {
        drow: 2,
        dcol: 9,
        row: 4,
        col: 3,
        label: "P",
        hint: "P",
    },
    KeyDef {
        drow: 3,
        dcol: 0,
        row: 0,
        col: 5,
        label: "A",
        hint: "A",
    },
    KeyDef {
        drow: 3,
        dcol: 1,
        row: 1,
        col: 5,
        label: "S",
        hint: "S",
    },
    KeyDef {
        drow: 3,
        dcol: 2,
        row: 2,
        col: 5,
        label: "D",
        hint: "D",
    },
    KeyDef {
        drow: 3,
        dcol: 3,
        row: 3,
        col: 5,
        label: "F",
        hint: "F",
    },
    KeyDef {
        drow: 3,
        dcol: 4,
        row: 4,
        col: 5,
        label: "G",
        hint: "G/4",
    },
    KeyDef {
        drow: 3,
        dcol: 5,
        row: 5,
        col: 5,
        label: "H",
        hint: "H/5",
    },
    KeyDef {
        drow: 3,
        dcol: 6,
        row: 6,
        col: 5,
        label: "J",
        hint: "J/6",
    },
    KeyDef {
        drow: 3,
        dcol: 7,
        row: 7,
        col: 5,
        label: "K",
        hint: "K",
    },
    KeyDef {
        drow: 3,
        dcol: 8,
        row: 1,
        col: 3,
        label: "L",
        hint: "L",
    },
    KeyDef {
        drow: 3,
        dcol: 9,
        row: 5,
        col: 3,
        label: "ENT",
        hint: "ENT",
    },
    KeyDef {
        drow: 4,
        dcol: 0,
        row: 0,
        col: 6,
        label: "Z",
        hint: "Z",
    },
    KeyDef {
        drow: 4,
        dcol: 1,
        row: 1,
        col: 6,
        label: "X",
        hint: "X",
    },
    KeyDef {
        drow: 4,
        dcol: 2,
        row: 2,
        col: 6,
        label: "C",
        hint: "C",
    },
    KeyDef {
        drow: 4,
        dcol: 3,
        row: 3,
        col: 6,
        label: "V",
        hint: "V",
    },
    KeyDef {
        drow: 4,
        dcol: 4,
        row: 4,
        col: 6,
        label: "B",
        hint: "B/1",
    },
    KeyDef {
        drow: 4,
        dcol: 5,
        row: 5,
        col: 6,
        label: "N",
        hint: "N/2",
    },
    KeyDef {
        drow: 4,
        dcol: 6,
        row: 6,
        col: 6,
        label: "M",
        hint: "M/3",
    },
    KeyDef {
        drow: 4,
        dcol: 7,
        row: 7,
        col: 6,
        label: "PGUP",
        hint: "PGUP",
    },
    KeyDef {
        drow: 4,
        dcol: 8,
        row: 2,
        col: 3,
        label: "UP",
        hint: "UP",
    },
    KeyDef {
        drow: 4,
        dcol: 9,
        row: 6,
        col: 3,
        label: "PGDN",
        hint: "PGDN",
    },
    // Bottom row.
    KeyDef {
        drow: 5,
        dcol: 0,
        row: 0,
        col: 7,
        label: "HELP",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 1,
        row: 1,
        col: 7,
        label: "SHIFT",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 2,
        row: 2,
        col: 7,
        label: "IME",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 3,
        row: 3,
        col: 7,
        label: "ESC",
        hint: "ESC",
    },
    KeyDef {
        drow: 5,
        dcol: 4,
        row: 4,
        col: 7,
        label: "0",
        hint: "0",
    },
    KeyDef {
        drow: 5,
        dcol: 5,
        row: 5,
        col: 7,
        label: ".",
        hint: ".",
    },
    KeyDef {
        drow: 5,
        dcol: 6,
        row: 6,
        col: 7,
        label: "SPC",
        hint: "SPC",
    },
    KeyDef {
        drow: 5,
        dcol: 7,
        row: 7,
        col: 7,
        label: "LT",
        hint: "LT",
    },
    KeyDef {
        drow: 5,
        dcol: 8,
        row: 3,
        col: 3,
        label: "DN",
        hint: "DN",
    },
    KeyDef {
        drow: 5,
        dcol: 9,
        row: 7,
        col: 3,
        label: "RT",
        hint: "RT",
    },
];

/// Shared NC3000-family key definitions, reused by the TC1000 series which
/// adds one extra "复读" (repeat) key on top of the same physical layout.
macro_rules! nc3000_layout {
    ($($extra:expr),* $(,)?) => {
        &[
    // Top row: 游戏 计算 时间 英汉 词库 学习.
    KeyDef {
        drow: 0,
        dcol: 0,
        row: 1,
        col: 0,
        label: "GAME",
        hint: "F5",
    },
    KeyDef {
        drow: 0,
        dcol: 1,
        row: 2,
        col: 0,
        label: "CALC",
        hint: "F6",
    },
    KeyDef {
        drow: 0,
        dcol: 2,
        row: 3,
        col: 0,
        label: "TIME",
        hint: "F7",
    },
    KeyDef {
        drow: 0,
        dcol: 3,
        row: 5,
        col: 0,
        label: "DICT",
        hint: "F9",
    },
    KeyDef {
        drow: 0,
        dcol: 4,
        row: 6,
        col: 0,
        label: "LEX",
        hint: "F10",
    },
    KeyDef {
        drow: 0,
        dcol: 5,
        row: 7,
        col: 0,
        label: "STUDY",
        hint: "F11",
    },
    // Function keys, power, and network.
    KeyDef {
        drow: 1,
        dcol: 2,
        row: 0,
        col: 2,
        label: "F1",
        hint: "F1",
    },
    KeyDef {
        drow: 1,
        dcol: 3,
        row: 1,
        col: 2,
        label: "F2",
        hint: "F2",
    },
    KeyDef {
        drow: 1,
        dcol: 4,
        row: 2,
        col: 2,
        label: "F3",
        hint: "F3",
    },
    KeyDef {
        drow: 1,
        dcol: 5,
        row: 3,
        col: 2,
        label: "F4",
        hint: "F4",
    },
    KeyDef {
        drow: 1,
        dcol: 8,
        row: 0,
        col: 0,
        label: "PWR",
        hint: "F12",
    },
    KeyDef {
        drow: 1,
        dcol: 9,
        row: 4,
        col: 0,
        label: "NET",
        hint: "F8",
    },
    // QWERTY rows (matrix columns 4,5,6 and 3).
    KeyDef {
        drow: 2,
        dcol: 0,
        row: 0,
        col: 4,
        label: "Q",
        hint: "Q",
    },
    KeyDef {
        drow: 2,
        dcol: 1,
        row: 1,
        col: 4,
        label: "W",
        hint: "W",
    },
    KeyDef {
        drow: 2,
        dcol: 2,
        row: 2,
        col: 4,
        label: "E",
        hint: "E",
    },
    KeyDef {
        drow: 2,
        dcol: 3,
        row: 3,
        col: 4,
        label: "R",
        hint: "R",
    },
    KeyDef {
        drow: 2,
        dcol: 4,
        row: 4,
        col: 4,
        label: "T",
        hint: "T/7",
    },
    KeyDef {
        drow: 2,
        dcol: 5,
        row: 5,
        col: 4,
        label: "Y",
        hint: "Y/8",
    },
    KeyDef {
        drow: 2,
        dcol: 6,
        row: 6,
        col: 4,
        label: "U",
        hint: "U/9",
    },
    KeyDef {
        drow: 2,
        dcol: 7,
        row: 7,
        col: 4,
        label: "I",
        hint: "I",
    },
    KeyDef {
        drow: 2,
        dcol: 8,
        row: 0,
        col: 3,
        label: "O",
        hint: "O",
    },
    KeyDef {
        drow: 2,
        dcol: 9,
        row: 4,
        col: 3,
        label: "P",
        hint: "P",
    },
    KeyDef {
        drow: 3,
        dcol: 0,
        row: 0,
        col: 5,
        label: "A",
        hint: "A",
    },
    KeyDef {
        drow: 3,
        dcol: 1,
        row: 1,
        col: 5,
        label: "S",
        hint: "S",
    },
    KeyDef {
        drow: 3,
        dcol: 2,
        row: 2,
        col: 5,
        label: "D",
        hint: "D",
    },
    KeyDef {
        drow: 3,
        dcol: 3,
        row: 3,
        col: 5,
        label: "F",
        hint: "F",
    },
    KeyDef {
        drow: 3,
        dcol: 4,
        row: 4,
        col: 5,
        label: "G",
        hint: "G/4",
    },
    KeyDef {
        drow: 3,
        dcol: 5,
        row: 5,
        col: 5,
        label: "H",
        hint: "H/5",
    },
    KeyDef {
        drow: 3,
        dcol: 6,
        row: 6,
        col: 5,
        label: "J",
        hint: "J/6",
    },
    KeyDef {
        drow: 3,
        dcol: 7,
        row: 7,
        col: 5,
        label: "K",
        hint: "K",
    },
    KeyDef {
        drow: 3,
        dcol: 8,
        row: 1,
        col: 3,
        label: "L",
        hint: "L",
    },
    KeyDef {
        drow: 3,
        dcol: 9,
        row: 5,
        col: 3,
        label: "ENT",
        hint: "ENT",
    },
    KeyDef {
        drow: 4,
        dcol: 0,
        row: 0,
        col: 6,
        label: "Z",
        hint: "Z",
    },
    KeyDef {
        drow: 4,
        dcol: 1,
        row: 1,
        col: 6,
        label: "X",
        hint: "X",
    },
    KeyDef {
        drow: 4,
        dcol: 2,
        row: 2,
        col: 6,
        label: "C",
        hint: "C",
    },
    KeyDef {
        drow: 4,
        dcol: 3,
        row: 3,
        col: 6,
        label: "V",
        hint: "V",
    },
    KeyDef {
        drow: 4,
        dcol: 4,
        row: 4,
        col: 6,
        label: "B",
        hint: "B/1",
    },
    KeyDef {
        drow: 4,
        dcol: 5,
        row: 5,
        col: 6,
        label: "N",
        hint: "N/2",
    },
    KeyDef {
        drow: 4,
        dcol: 6,
        row: 6,
        col: 6,
        label: "M",
        hint: "M/3",
    },
    KeyDef {
        drow: 4,
        dcol: 7,
        row: 7,
        col: 6,
        label: "PGUP",
        hint: "PGUP",
    },
    KeyDef {
        drow: 4,
        dcol: 8,
        row: 2,
        col: 3,
        label: "UP",
        hint: "UP",
    },
    KeyDef {
        drow: 4,
        dcol: 9,
        row: 6,
        col: 3,
        label: "PGDN",
        hint: "PGDN",
    },
    // Bottom row.
    KeyDef {
        drow: 5,
        dcol: 0,
        row: 0,
        col: 7,
        label: "HELP",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 1,
        row: 1,
        col: 7,
        label: "SHIFT",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 2,
        row: 2,
        col: 7,
        label: "IME",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 3,
        row: 3,
        col: 7,
        label: "ESC",
        hint: "ESC",
    },
    KeyDef {
        drow: 5,
        dcol: 4,
        row: 4,
        col: 7,
        label: "0",
        hint: "0",
    },
    KeyDef {
        drow: 5,
        dcol: 5,
        row: 5,
        col: 7,
        label: ".",
        hint: ".",
    },
    KeyDef {
        drow: 5,
        dcol: 6,
        row: 6,
        col: 7,
        label: "SPC",
        hint: "SPC",
    },
    KeyDef {
        drow: 5,
        dcol: 7,
        row: 7,
        col: 7,
        label: "LT",
        hint: "LT",
    },
    KeyDef {
        drow: 5,
        dcol: 8,
        row: 3,
        col: 3,
        label: "DN",
        hint: "DN",
    },
    KeyDef {
        drow: 5,
        dcol: 9,
        row: 7,
        col: 3,
        label: "RT",
        hint: "RT",
    },
        $($extra,)*
        ]
    };
}

/// NC3000 keypad: standard 6x10 keypad with hotkeys in matrix column 0.
const LAYOUT_NC3000: &[KeyDef] = nc3000_layout!();

/// TC1000 / TC1000S / TC808 share the NC3000 matrix and add a dedicated
/// "复读" (repeat) key at row 7, column 2.
const LAYOUT_TC1000: &[KeyDef] = nc3000_layout!(KeyDef {
    drow: 0,
    dcol: 6,
    row: 7,
    col: 2,
    label: "REPT",
    hint: "HOME",
});

/// Build a TC800 key definition from its 8x8 matrix position. The TC800 has a
/// full 8x8 QWERTY matrix rather than the 6x10 keypad of the earlier models.
const fn tc800_key(row: u8, col: u8, label: &'static str, hint: &'static str) -> KeyDef {
    KeyDef {
        drow: row,
        dcol: col,
        row,
        col,
        label,
        hint,
    }
}

/// TC800 keypad: 8x8 matrix (`drow`/`dcol` map directly to matrix row/col).
const LAYOUT_TC800: &[KeyDef] = &[
    // Column 0: shortcuts and power.
    tc800_key(0, 0, "词库", "F8"),
    tc800_key(1, 0, "网络", "F11"),
    tc800_key(2, 0, "英汉", "F5"),
    tc800_key(3, 0, "剑桥", "F6"),
    tc800_key(4, 0, "新华", "F7"),
    tc800_key(5, 0, "时间", "F10"),
    tc800_key(6, 0, "报时", ""),
    tc800_key(7, 0, "PWR", "F12"),
    // Column 1: F1..F4 and 1..4.
    tc800_key(0, 1, "F1", "F1"),
    tc800_key(1, 1, "F2", "F2"),
    tc800_key(2, 1, "F3", "F3"),
    tc800_key(3, 1, "F4", "F4"),
    tc800_key(4, 1, "1", "1"),
    tc800_key(5, 1, "2", "2"),
    tc800_key(6, 1, "3", "3"),
    tc800_key(7, 1, "4", "4"),
    // Column 2: 5..0, Q, W.
    tc800_key(0, 2, "5", "5"),
    tc800_key(1, 2, "6", "6"),
    tc800_key(2, 2, "7", "7"),
    tc800_key(3, 2, "8", "8"),
    tc800_key(4, 2, "9", "9"),
    tc800_key(5, 2, "0", "0"),
    tc800_key(6, 2, "Q", "Q"),
    tc800_key(7, 2, "W", "W"),
    // Column 3: E..P.
    tc800_key(0, 3, "E", "E"),
    tc800_key(1, 3, "R", "R"),
    tc800_key(2, 3, "T", "T"),
    tc800_key(3, 3, "Y", "Y"),
    tc800_key(4, 3, "U", "U"),
    tc800_key(5, 3, "I", "I"),
    tc800_key(6, 3, "O", "O"),
    tc800_key(7, 3, "P", "P"),
    // Column 4: A..K.
    tc800_key(0, 4, "A", "A"),
    tc800_key(1, 4, "S", "S"),
    tc800_key(2, 4, "D", "D"),
    tc800_key(3, 4, "F", "F"),
    tc800_key(4, 4, "G", "G"),
    tc800_key(5, 4, "H", "H"),
    tc800_key(6, 4, "J", "J"),
    tc800_key(7, 4, "K", "K"),
    // Column 5: L, ., Z..N.
    tc800_key(0, 5, "L", "L"),
    tc800_key(1, 5, ".", "."),
    tc800_key(2, 5, "Z", "Z"),
    tc800_key(3, 5, "X", "X"),
    tc800_key(4, 5, "C", "C"),
    tc800_key(5, 5, "V", "V"),
    tc800_key(6, 5, "B", "B"),
    tc800_key(7, 5, "N", "N"),
    // Column 6: M, -, modifiers, ESC and SPACE.
    tc800_key(0, 6, "M", "M"),
    tc800_key(1, 6, "-", "-"),
    tc800_key(2, 6, "中英数", "SHIFT"),
    tc800_key(3, 6, "输入法", "IME"),
    tc800_key(4, 6, "发音", ""),
    tc800_key(5, 6, "符号", ""),
    tc800_key(6, 6, "跳出", "ESC"),
    tc800_key(7, 6, "空格", "SPC"),
    // Column 7: ENTER, arrows, page keys and HELP.
    tc800_key(0, 7, "输入", "ENT"),
    tc800_key(1, 7, "上", "UP"),
    tc800_key(2, 7, "下", "DN"),
    tc800_key(3, 7, "左", "LT"),
    tc800_key(4, 7, "右", "RT"),
    tc800_key(5, 7, "上翻页", "PGUP"),
    tc800_key(6, 7, "下翻页", "PGDN"),
    tc800_key(7, 7, "求助", "HELP"),
];

/// Build a TC806 key definition. `drow`/`dcol` give the physical position on
/// the device drawing, while `row`/`col` fill an 8x8 matrix sequentially.
const fn tc806_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// TC806 keypad: physical rows of the TC806 shell (placeholder model).
const LAYOUT_TC806: &[KeyDef] = &[
    // Row 0: top control row.
    tc806_key(0, 0, 0, "PWR", "F12"),
    tc806_key(0, 1, 1, "目录", "F5"),
    tc806_key(0, 2, 2, "HELP", "HELP"),
    tc806_key(0, 3, 3, "U盘", "F6"),
    tc806_key(0, 4, 4, "录音笔", "F7"),
    tc806_key(0, 5, 5, "发音", "F8"),
    // Row 1: function shortcuts and two page keys.
    tc806_key(1, 0, 6, "英汉", "F9"),
    tc806_key(1, 1, 7, "名片", "F10"),
    tc806_key(1, 2, 8, "计算", "F11"),
    tc806_key(1, 3, 9, "测验", "F1"),
    tc806_key(1, 4, 10, "时间", "F2"),
    tc806_key(1, 5, 11, "报时", "F3"),
    tc806_key(1, 6, 12, "PGUP", "PGUP"),
    tc806_key(1, 7, 13, "PGDN", "PGDN"),
    // Row 2: number keys.
    tc806_key(2, 0, 14, "1", "1"),
    tc806_key(2, 1, 15, "2", "2"),
    tc806_key(2, 2, 16, "3", "3"),
    tc806_key(2, 3, 17, "4", "4"),
    tc806_key(2, 4, 18, "5", "5"),
    tc806_key(2, 5, 19, "6", "6"),
    tc806_key(2, 6, 20, "7", "7"),
    tc806_key(2, 7, 21, "8", "8"),
    tc806_key(2, 8, 22, "9", "9"),
    tc806_key(2, 9, 23, "0", "0"),
    // Row 3: QWERTY row with backspace.
    tc806_key(3, 0, 24, "Q", "Q"),
    tc806_key(3, 1, 25, "W", "W"),
    tc806_key(3, 2, 26, "E", "E"),
    tc806_key(3, 3, 27, "R", "R"),
    tc806_key(3, 4, 28, "T", "T"),
    tc806_key(3, 5, 29, "Y", "Y"),
    tc806_key(3, 6, 30, "U", "U"),
    tc806_key(3, 7, 31, "I", "I"),
    tc806_key(3, 8, 32, "O", "O"),
    tc806_key(3, 9, 33, "P", "P"),
    tc806_key(3, 10, 34, "BKSP", ""),
    // Row 4: home row.
    tc806_key(4, 0, 35, "A", "A"),
    tc806_key(4, 1, 36, "S", "S"),
    tc806_key(4, 2, 37, "D", "D"),
    tc806_key(4, 3, 38, "F", "F"),
    tc806_key(4, 4, 39, "G", "G"),
    tc806_key(4, 5, 40, "H", "H"),
    tc806_key(4, 6, 41, "J", "J"),
    tc806_key(4, 7, 42, "K", "K"),
    tc806_key(4, 8, 43, "L", "L"),
    tc806_key(4, 9, 44, ".", "."),
    // Row 5: shift row.
    tc806_key(5, 0, 45, "SHIFT", ""),
    tc806_key(5, 1, 46, "Z", "Z"),
    tc806_key(5, 2, 47, "X", "X"),
    tc806_key(5, 3, 48, "C", "C"),
    tc806_key(5, 4, 49, "V", "V"),
    tc806_key(5, 5, 50, "B", "B"),
    tc806_key(5, 6, 51, "N", "N"),
    tc806_key(5, 7, 52, "M", "M"),
    // Row 6: bottom row.
    tc806_key(6, 0, 53, "符号", ""),
    tc806_key(6, 1, 54, "输入法", "IME"),
    tc806_key(6, 2, 55, "中/英", ""),
    tc806_key(6, 3, 56, "ESC", "ESC"),
    tc806_key(6, 4, 57, "SPC", "SPC"),
    tc806_key(6, 5, 58, "输入", "ENT"),
    // Row 7: navigation cluster.
    tc806_key(7, 0, 59, "UP", "UP"),
    tc806_key(7, 1, 60, "LT", "LT"),
    tc806_key(7, 2, 61, "RT", "RT"),
    tc806_key(7, 3, 62, "DN", "DN"),
];

/// PC1000 / CC800 keypad (same matrix, from the PC1000 reference keymap).
const LAYOUT_PC1000: &[KeyDef] = &[
    // Top row: hotkeys.
    KeyDef {
        drow: 0,
        dcol: 0,
        row: 1,
        col: 0,
        label: "DICT",
        hint: "F5",
    },
    KeyDef {
        drow: 0,
        dcol: 1,
        row: 1,
        col: 1,
        label: "CARD",
        hint: "F6",
    },
    KeyDef {
        drow: 0,
        dcol: 2,
        row: 1,
        col: 2,
        label: "CALC",
        hint: "F7",
    },
    KeyDef {
        drow: 0,
        dcol: 3,
        row: 1,
        col: 3,
        label: "MEMO",
        hint: "F8",
    },
    KeyDef {
        drow: 0,
        dcol: 4,
        row: 1,
        col: 4,
        label: "DATA",
        hint: "F9",
    },
    KeyDef {
        drow: 0,
        dcol: 5,
        row: 1,
        col: 5,
        label: "TIME",
        hint: "F10",
    },
    KeyDef {
        drow: 0,
        dcol: 6,
        row: 1,
        col: 6,
        label: "NET",
        hint: "F11",
    },
    // Function keys + power.
    KeyDef {
        drow: 1,
        dcol: 2,
        row: 7,
        col: 2,
        label: "F1",
        hint: "F1",
    },
    KeyDef {
        drow: 1,
        dcol: 3,
        row: 7,
        col: 3,
        label: "F2",
        hint: "F2",
    },
    KeyDef {
        drow: 1,
        dcol: 4,
        row: 7,
        col: 4,
        label: "F3",
        hint: "F3",
    },
    KeyDef {
        drow: 1,
        dcol: 5,
        row: 7,
        col: 5,
        label: "F4",
        hint: "F4",
    },
    KeyDef {
        drow: 1,
        dcol: 8,
        row: 0,
        col: 0,
        label: "ON",
        hint: "F12",
    },
    // QWERTY rows.
    KeyDef {
        drow: 2,
        dcol: 0,
        row: 5,
        col: 0,
        label: "Q",
        hint: "Q",
    },
    KeyDef {
        drow: 2,
        dcol: 1,
        row: 5,
        col: 1,
        label: "W",
        hint: "W",
    },
    KeyDef {
        drow: 2,
        dcol: 2,
        row: 5,
        col: 2,
        label: "E",
        hint: "E",
    },
    KeyDef {
        drow: 2,
        dcol: 3,
        row: 5,
        col: 3,
        label: "R",
        hint: "R",
    },
    KeyDef {
        drow: 2,
        dcol: 4,
        row: 5,
        col: 4,
        label: "T",
        hint: "T/7",
    },
    KeyDef {
        drow: 2,
        dcol: 5,
        row: 5,
        col: 5,
        label: "Y",
        hint: "Y/8",
    },
    KeyDef {
        drow: 2,
        dcol: 6,
        row: 5,
        col: 6,
        label: "U",
        hint: "U/9",
    },
    KeyDef {
        drow: 2,
        dcol: 7,
        row: 5,
        col: 7,
        label: "I",
        hint: "I",
    },
    KeyDef {
        drow: 2,
        dcol: 8,
        row: 6,
        col: 0,
        label: "O",
        hint: "O",
    },
    KeyDef {
        drow: 2,
        dcol: 9,
        row: 6,
        col: 4,
        label: "P",
        hint: "P",
    },
    KeyDef {
        drow: 3,
        dcol: 0,
        row: 4,
        col: 0,
        label: "A",
        hint: "A",
    },
    KeyDef {
        drow: 3,
        dcol: 1,
        row: 4,
        col: 1,
        label: "S",
        hint: "S",
    },
    KeyDef {
        drow: 3,
        dcol: 2,
        row: 4,
        col: 2,
        label: "D",
        hint: "D",
    },
    KeyDef {
        drow: 3,
        dcol: 3,
        row: 4,
        col: 3,
        label: "F",
        hint: "F",
    },
    KeyDef {
        drow: 3,
        dcol: 4,
        row: 4,
        col: 4,
        label: "G",
        hint: "G/4",
    },
    KeyDef {
        drow: 3,
        dcol: 5,
        row: 4,
        col: 5,
        label: "H",
        hint: "H/5",
    },
    KeyDef {
        drow: 3,
        dcol: 6,
        row: 4,
        col: 6,
        label: "J",
        hint: "J/6",
    },
    KeyDef {
        drow: 3,
        dcol: 7,
        row: 4,
        col: 7,
        label: "K",
        hint: "K",
    },
    KeyDef {
        drow: 3,
        dcol: 8,
        row: 6,
        col: 1,
        label: "L",
        hint: "L",
    },
    KeyDef {
        drow: 3,
        dcol: 9,
        row: 6,
        col: 5,
        label: "ENT",
        hint: "ENT",
    },
    KeyDef {
        drow: 4,
        dcol: 0,
        row: 3,
        col: 0,
        label: "Z",
        hint: "Z",
    },
    KeyDef {
        drow: 4,
        dcol: 1,
        row: 3,
        col: 1,
        label: "X",
        hint: "X",
    },
    KeyDef {
        drow: 4,
        dcol: 2,
        row: 3,
        col: 2,
        label: "C",
        hint: "C",
    },
    KeyDef {
        drow: 4,
        dcol: 3,
        row: 3,
        col: 3,
        label: "V",
        hint: "V",
    },
    KeyDef {
        drow: 4,
        dcol: 4,
        row: 3,
        col: 4,
        label: "B",
        hint: "B/1",
    },
    KeyDef {
        drow: 4,
        dcol: 5,
        row: 3,
        col: 5,
        label: "N",
        hint: "N/2",
    },
    KeyDef {
        drow: 4,
        dcol: 6,
        row: 3,
        col: 6,
        label: "M",
        hint: "M/3",
    },
    KeyDef {
        drow: 4,
        dcol: 7,
        row: 3,
        col: 7,
        label: "PGUP",
        hint: "PGUP",
    },
    KeyDef {
        drow: 4,
        dcol: 8,
        row: 6,
        col: 2,
        label: "UP",
        hint: "UP",
    },
    KeyDef {
        drow: 4,
        dcol: 9,
        row: 6,
        col: 6,
        label: "PGDN",
        hint: "PGDN",
    },
    // Bottom row.
    KeyDef {
        drow: 5,
        dcol: 0,
        row: 2,
        col: 0,
        label: "HELP",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 1,
        row: 2,
        col: 1,
        label: "SHIFT",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 2,
        row: 2,
        col: 2,
        label: "IME",
        hint: "",
    },
    KeyDef {
        drow: 5,
        dcol: 3,
        row: 2,
        col: 3,
        label: "ESC",
        hint: "ESC",
    },
    KeyDef {
        drow: 5,
        dcol: 4,
        row: 2,
        col: 4,
        label: "0",
        hint: "0",
    },
    KeyDef {
        drow: 5,
        dcol: 5,
        row: 2,
        col: 5,
        label: ".",
        hint: ".",
    },
    KeyDef {
        drow: 5,
        dcol: 6,
        row: 2,
        col: 6,
        label: "SPC",
        hint: "SPC",
    },
    KeyDef {
        drow: 5,
        dcol: 7,
        row: 2,
        col: 7,
        label: "LT",
        hint: "LT",
    },
    KeyDef {
        drow: 5,
        dcol: 8,
        row: 6,
        col: 3,
        label: "DN",
        hint: "DN",
    },
    KeyDef {
        drow: 5,
        dcol: 9,
        row: 6,
        col: 7,
        label: "RT",
        hint: "RT",
    },
];

/// Build an NC1020 key definition from its reference matrix ID.
const fn nc1020_key(
    drow: u8,
    dcol: u8,
    key_id: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: key_id & 7,
        col: key_id >> 3,
        label,
        hint,
    }
}

/// NC1020 keypad using the matrix IDs from the reference implementation.
const LAYOUT_NC1020: &[KeyDef] = &[
    // Hotkeys: 英汉 名片 计算 行程 资料 时间 网络.
    nc1020_key(0, 0, 0x0B, "DICT", "F5"),
    nc1020_key(0, 1, 0x0C, "CARD", "F6"),
    nc1020_key(0, 2, 0x0D, "CALC", "F7"),
    nc1020_key(0, 3, 0x0A, "MEMO", "F8"),
    nc1020_key(0, 4, 0x09, "DATA", "F9"),
    nc1020_key(0, 5, 0x08, "TIME", "F10"),
    nc1020_key(0, 6, 0x0E, "NET", "F11"),
    // Side function keys and power.
    nc1020_key(1, 2, 0x10, "F1", "F1"),
    nc1020_key(1, 3, 0x11, "F2", "F2"),
    nc1020_key(1, 4, 0x12, "F3", "F3"),
    nc1020_key(1, 5, 0x13, "F4", "F4"),
    nc1020_key(1, 8, 0x0F, "ON", "DEL"),
    // QWERTY row.
    nc1020_key(2, 0, 0x20, "Q", "Q"),
    nc1020_key(2, 1, 0x21, "W", "W"),
    nc1020_key(2, 2, 0x22, "E", "E"),
    nc1020_key(2, 3, 0x23, "R", "R"),
    nc1020_key(2, 4, 0x24, "T/7", "T"),
    nc1020_key(2, 5, 0x25, "Y/8", "Y"),
    nc1020_key(2, 6, 0x26, "U/9", "U"),
    nc1020_key(2, 7, 0x27, "I", "I"),
    nc1020_key(2, 8, 0x18, "O", "O"),
    nc1020_key(2, 9, 0x1C, "P", "P"),
    nc1020_key(3, 0, 0x28, "A", "A"),
    nc1020_key(3, 1, 0x29, "S", "S"),
    nc1020_key(3, 2, 0x2A, "D", "D"),
    nc1020_key(3, 3, 0x2B, "F", "F"),
    nc1020_key(3, 4, 0x2C, "G/4", "G"),
    nc1020_key(3, 5, 0x2D, "H/5", "H"),
    nc1020_key(3, 6, 0x2E, "J/6", "J"),
    nc1020_key(3, 7, 0x2F, "K", "K"),
    nc1020_key(3, 8, 0x19, "L", "L"),
    nc1020_key(3, 9, 0x1D, "ENT", "ENT"),
    nc1020_key(4, 0, 0x30, "Z", "Z"),
    nc1020_key(4, 1, 0x31, "X", "X"),
    nc1020_key(4, 2, 0x32, "C", "C"),
    nc1020_key(4, 3, 0x33, "V", "V"),
    nc1020_key(4, 4, 0x34, "B/1", "B"),
    nc1020_key(4, 5, 0x35, "N/2", "N"),
    nc1020_key(4, 6, 0x36, "M/3", "M"),
    nc1020_key(4, 7, 0x37, "PGUP", "PGUP"),
    nc1020_key(4, 8, 0x1A, "UP", "UP"),
    nc1020_key(4, 9, 0x1E, "PGDN", "PGDN"),
    // Bottom row.
    nc1020_key(5, 0, 0x38, "HELP", ""),
    nc1020_key(5, 1, 0x39, "SHIFT", ""),
    nc1020_key(5, 2, 0x3A, "IME", ""),
    nc1020_key(5, 3, 0x3B, "ESC", "ESC"),
    nc1020_key(5, 4, 0x3C, "0", "0"),
    nc1020_key(5, 5, 0x3D, "DOT", "."),
    nc1020_key(5, 6, 0x3E, "SPC", "SPC"),
    nc1020_key(5, 7, 0x3F, "LT", "LT"),
    nc1020_key(5, 8, 0x1B, "DN", "DN"),
    nc1020_key(5, 9, 0x1F, "RT", "RT"),
];

/// Build a CC880 key definition: `drow`/`dcol` address the physical keys of
/// the clamshell (bezel F-keys, function rows and the 10-column keypad),
/// `index` is the firmware matrix key ID.
const fn cc880_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// CC880 keypad: four shell rows above the 10-column keypad.
const LAYOUT_CC880: &[KeyDef] = &[
    // Bezel keys beside the LCD.
    cc880_key(0, 0, 0x02, "F1", "F1"),
    cc880_key(0, 1, 0x0A, "F2", "F2"),
    cc880_key(0, 2, 0x12, "F3", "F3"),
    cc880_key(0, 3, 0x1A, "F4", "F4"),
    // Yellow function rows.
    cc880_key(1, 0, 0x19, "英汉", "F5"),
    cc880_key(1, 1, 0x09, "测验", "F6"),
    cc880_key(1, 2, 0x01, "时间", "F7"),
    cc880_key(1, 3, 0x00, "ON/OFF", "F12"),
    cc880_key(2, 0, 0x21, "名片", "F8"),
    cc880_key(2, 1, 0x11, "行程", "F9"),
    cc880_key(2, 2, 0x29, "计算", "F10"),
    cc880_key(2, 3, 0x31, "网络", "F11"),
    // Grey editing row.
    // The deck repeats the bezel F1-F4 shortcuts on its editing keys.
    cc880_key(3, 0, 0x02, "插入", "INS"),
    cc880_key(3, 1, 0x0A, "删除", "DEL"),
    cc880_key(3, 2, 0x12, "查找", ""),
    cc880_key(3, 3, 0x1A, "修改", ""),
    // Keypad row 1.
    cc880_key(4, 0, 0x04, "Q", "Q"),
    cc880_key(4, 1, 0x0C, "W", "W"),
    cc880_key(4, 2, 0x14, "E", "E"),
    cc880_key(4, 3, 0x1C, "R", "R"),
    cc880_key(4, 4, 0x24, "T/7", "T"),
    cc880_key(4, 5, 0x2C, "Y/8", "Y"),
    cc880_key(4, 6, 0x34, "U/9", "U"),
    cc880_key(4, 7, 0x3C, "I", "I"),
    cc880_key(4, 8, 0x03, "O", "O"),
    cc880_key(4, 9, 0x23, "P", "P"),
    // Keypad row 2.
    cc880_key(5, 0, 0x05, "A", "A"),
    cc880_key(5, 1, 0x0D, "S", "S"),
    cc880_key(5, 2, 0x15, "D", "D"),
    cc880_key(5, 3, 0x1D, "F", "F"),
    cc880_key(5, 4, 0x25, "G/4", "G"),
    cc880_key(5, 5, 0x2D, "H/5", "H"),
    cc880_key(5, 6, 0x35, "J/6", "J"),
    cc880_key(5, 7, 0x3D, "K", "K"),
    cc880_key(5, 8, 0x0B, "L", "L"),
    cc880_key(5, 9, 0x2B, "输入", "ENT"),
    // Keypad row 3.
    cc880_key(6, 0, 0x06, "Z", "Z"),
    cc880_key(6, 1, 0x0E, "X", "X"),
    cc880_key(6, 2, 0x16, "C", "C"),
    cc880_key(6, 3, 0x1E, "V", "V"),
    cc880_key(6, 4, 0x26, "B/1", "B"),
    cc880_key(6, 5, 0x2E, "N/2", "N"),
    cc880_key(6, 6, 0x36, "M/3", "M"),
    cc880_key(6, 7, 0x3E, "税", "PGUP"),
    cc880_key(6, 8, 0x13, "-", "UP"),
    cc880_key(6, 9, 0x33, "M-", "PGDN"),
    // Keypad row 4.
    cc880_key(7, 0, 0x07, "求助", "HELP"),
    cc880_key(7, 1, 0x0F, "中英数", "SHIFT"),
    cc880_key(7, 2, 0x17, "输入法", "CAPS"),
    cc880_key(7, 3, 0x1F, "跳出", "ESC"),
    cc880_key(7, 4, 0x27, "符号", "0"),
    cc880_key(7, 5, 0x2F, ".", "."),
    cc880_key(7, 6, 0x37, "空格", "SPC"),
    cc880_key(7, 7, 0x3F, "LT", "LT"),
    cc880_key(7, 8, 0x1B, "DN", "DN"),
    cc880_key(7, 9, 0x3B, "RT", "RT"),
];

/// Build a CC100 key definition: `drow`/`dcol` are the physical 9x4 key
/// grid of the shell, `index` fills the 8x8 matrix sequentially.
const fn cc100_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// CC100 keypad: nine columns by four rows of the landscape body.
const LAYOUT_CC100: &[KeyDef] = &[
    cc100_key(0, 0, 0, "Q", "Q"),
    cc100_key(0, 1, 1, "W", "W"),
    cc100_key(0, 2, 2, "E", "E"),
    cc100_key(0, 3, 3, "R", "R"),
    cc100_key(0, 4, 4, "T/7", "T"),
    cc100_key(0, 5, 5, "Y/8", "Y"),
    cc100_key(0, 6, 6, "U/9", "U"),
    cc100_key(0, 7, 7, "I", "I"),
    cc100_key(0, 8, 8, "O", "O"),
    cc100_key(1, 0, 9, "A", "A"),
    cc100_key(1, 1, 10, "S", "S"),
    cc100_key(1, 2, 11, "D", "D"),
    cc100_key(1, 3, 12, "F", "F"),
    cc100_key(1, 4, 13, "G/4", "G"),
    cc100_key(1, 5, 14, "H/5", "H"),
    cc100_key(1, 6, 15, "J/6", "J"),
    cc100_key(1, 7, 16, "K", "K"),
    cc100_key(1, 8, 17, "L", "L"),
    cc100_key(2, 0, 18, "Z", "Z"),
    cc100_key(2, 1, 19, "X", "X"),
    cc100_key(2, 2, 20, "C", "C"),
    cc100_key(2, 3, 21, "V", "V"),
    cc100_key(2, 4, 22, "B/1", "B"),
    cc100_key(2, 5, 23, "N/2", "N"),
    cc100_key(2, 6, 24, "M/3", "M"),
    cc100_key(2, 7, 25, "UP", "UP"),
    cc100_key(2, 8, 26, "输入", "ENT"),
    cc100_key(3, 0, 27, "ON/OFF", "F12"),
    cc100_key(3, 1, 28, "求助", "HELP"),
    cc100_key(3, 2, 29, "中英数", "SHIFT"),
    cc100_key(3, 3, 30, "跳出", "ESC"),
    cc100_key(3, 4, 31, "P/0", "P"),
    cc100_key(3, 5, 32, ".", "."),
    cc100_key(3, 6, 33, "LT", "LT"),
    cc100_key(3, 7, 34, "DN", "DN"),
    cc100_key(3, 8, 35, "RT", "RT"),
];

/// Build a CC180 key definition: `drow`/`dcol` are the physical rows of the
/// clamshell keypad, `index` fills the 8x8 matrix sequentially.
const fn cc180_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// CC180 keypad: ten-column letter rows, a control row and the memory cluster.
const LAYOUT_CC180: &[KeyDef] = &[
    cc180_key(0, 0, 0, "Q", "Q"),
    cc180_key(0, 1, 1, "W", "W"),
    cc180_key(0, 2, 2, "E", "E"),
    cc180_key(0, 3, 3, "R", "R"),
    cc180_key(0, 4, 4, "T/7", "T"),
    cc180_key(0, 5, 5, "Y/8", "Y"),
    cc180_key(0, 6, 6, "U/9", "U"),
    cc180_key(0, 7, 7, "I", "I"),
    cc180_key(0, 8, 8, "O", "O"),
    cc180_key(0, 9, 9, "P", "P"),
    cc180_key(1, 0, 10, "A", "A"),
    cc180_key(1, 1, 11, "S", "S"),
    cc180_key(1, 2, 12, "D", "D"),
    cc180_key(1, 3, 13, "F", "F"),
    cc180_key(1, 4, 14, "G/4", "G"),
    cc180_key(1, 5, 15, "H/5", "H"),
    cc180_key(1, 6, 16, "J/6", "J"),
    cc180_key(1, 7, 17, "K", "K"),
    cc180_key(1, 8, 18, "L", "L"),
    cc180_key(1, 9, 19, "求助", "HELP"),
    cc180_key(2, 0, 20, "Z", "Z"),
    cc180_key(2, 1, 21, "X", "X"),
    cc180_key(2, 2, 22, "C", "C"),
    cc180_key(2, 3, 23, "V", "V"),
    cc180_key(2, 4, 24, "B/1", "B"),
    cc180_key(2, 5, 25, "N/2", "N"),
    cc180_key(2, 6, 26, "M/3", "M"),
    cc180_key(2, 7, 27, "M-", ""),
    cc180_key(2, 8, 28, "输入", "ENT"),
    cc180_key(3, 0, 29, "ON/OFF", "F12"),
    cc180_key(3, 1, 30, "中英数", "SHIFT"),
    cc180_key(3, 2, 31, "跳出", "ESC"),
    cc180_key(3, 3, 32, "符号", ""),
    cc180_key(3, 4, 33, "扩展", ""),
    cc180_key(3, 5, 34, "空格", "SPC"),
    cc180_key(4, 0, 35, "MR", ""),
    cc180_key(4, 1, 36, "MC", ""),
    cc180_key(4, 2, 37, "M+", ""),
];

/// Build a CC300 key definition: `drow`/`dcol` are the physical rows of the
/// clamshell keypad, `index` fills the 8x8 matrix sequentially.
const fn cc300_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// CC300 keypad: ten-column letter rows, a control row, the six hotkeys and
/// the F-key strip.
const LAYOUT_CC300: &[KeyDef] = &[
    cc300_key(0, 0, 0, "Q", "Q"),
    cc300_key(0, 1, 1, "W", "W"),
    cc300_key(0, 2, 2, "E", "E"),
    cc300_key(0, 3, 3, "R", "R"),
    cc300_key(0, 4, 4, "T/7", "T"),
    cc300_key(0, 5, 5, "Y/8", "Y"),
    cc300_key(0, 6, 6, "U/9", "U"),
    cc300_key(0, 7, 7, "I", "I"),
    cc300_key(0, 8, 8, "O", "O"),
    cc300_key(0, 9, 9, "P", "P"),
    cc300_key(1, 0, 10, "A", "A"),
    cc300_key(1, 1, 11, "S", "S"),
    cc300_key(1, 2, 12, "D", "D"),
    cc300_key(1, 3, 13, "F", "F"),
    cc300_key(1, 4, 14, "G/4", "G"),
    cc300_key(1, 5, 15, "H/5", "H"),
    cc300_key(1, 6, 16, "J/6", "J"),
    cc300_key(1, 7, 17, "K", "K"),
    cc300_key(1, 8, 18, "L", "L"),
    cc300_key(1, 9, 19, "MR", ""),
    cc300_key(2, 0, 20, "Z", "Z"),
    cc300_key(2, 1, 21, "X", "X"),
    cc300_key(2, 2, 22, "C", "C"),
    cc300_key(2, 3, 23, "V", "V"),
    cc300_key(2, 4, 24, "B/1", "B"),
    cc300_key(2, 5, 25, "N/2", "N"),
    cc300_key(2, 6, 26, "M/3", "M"),
    cc300_key(2, 7, 27, "搜索", ""),
    cc300_key(2, 8, 28, "输入", "ENT"),
    cc300_key(2, 9, 29, "M+", ""),
    cc300_key(3, 0, 30, "求助", "HELP"),
    cc300_key(3, 1, 31, "中英数", "SHIFT"),
    cc300_key(3, 2, 32, "输入法", "IME"),
    cc300_key(3, 3, 33, "跳出", "ESC"),
    cc300_key(3, 4, 34, "符号", ""),
    cc300_key(3, 5, 35, "0", "0"),
    cc300_key(3, 6, 36, "=", "="),
    cc300_key(3, 7, 37, "空格", "SPC"),
    cc300_key(3, 8, 38, "RT", "RT"),
    cc300_key(3, 9, 39, "M+", ""),
    cc300_key(4, 0, 40, "英汉", "F5"),
    cc300_key(4, 1, 41, "名片", "F6"),
    cc300_key(4, 2, 42, "计算", "F7"),
    cc300_key(4, 3, 43, "提醒", "F8"),
    cc300_key(4, 4, 44, "资料", "F9"),
    cc300_key(4, 5, 45, "时间", "F10"),
    cc300_key(5, 0, 46, "F1", "F1"),
    cc300_key(5, 1, 47, "F2", "F2"),
    cc300_key(5, 2, 48, "F3", "F3"),
    cc300_key(5, 3, 49, "F4", "F4"),
    cc300_key(5, 4, 50, "ON/OFF", "F12"),
];

/// Build a CC360 key definition (see `cc300_key` for the field meaning).
const fn cc360_key(
    drow: u8,
    dcol: u8,
    index: u8,
    label: &'static str,
    hint: &'static str,
) -> KeyDef {
    KeyDef {
        drow,
        dcol,
        row: index / 8,
        col: index % 8,
        label,
        hint,
    }
}

/// CC360 keypad: ten-column letter rows, a control row, the six yellow
/// hotkeys, the F-key strip with the network key and the power key.
const LAYOUT_CC360: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T"),
    cc360_key(0, 5, 5, "Y/8", "Y"),
    cc360_key(0, 6, 6, "U/9", "U"),
    cc360_key(0, 7, 7, "I/%", "I"),
    cc360_key(0, 8, 8, "O/÷", "O"),
    cc360_key(0, 9, 9, "P/MC", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G"),
    cc360_key(1, 5, 15, "H/5", "H"),
    cc360_key(1, 6, 16, "J/6", "J"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "ENT"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B"),
    cc360_key(2, 5, 25, "N/2", "N"),
    cc360_key(2, 6, 26, "M/3", "M"),
    cc360_key(2, 7, 27, "税率", "税"),
    cc360_key(2, 8, 28, "上档", "-"),
    cc360_key(2, 9, 29, "M-", "M-"),
    cc360_key(3, 0, 30, "求助", "HELP"),
    cc360_key(3, 1, 31, "中英数", "SHIFT"),
    cc360_key(3, 2, 32, "输入法", "IME"),
    cc360_key(3, 3, 33, "跳出", "ESC"),
    cc360_key(3, 4, 34, "符号/0", "0"),
    cc360_key(3, 5, 35, "点", "."),
    cc360_key(3, 6, 36, "空格/=", "="),
    cc360_key(3, 7, 37, "左", "LEFT"),
    cc360_key(3, 8, 38, "下", "DOWN"),
    cc360_key(3, 9, 39, "右/M+", "RIGHT"),
    cc360_key(4, 0, 40, "英汉", "应试"),
    cc360_key(4, 1, 41, "汉语", "学习"),
    cc360_key(4, 2, 42, "成语", "百科"),
    cc360_key(4, 3, 43, "名片", "秘书"),
    cc360_key(4, 4, 44, "计算", "换算"),
    cc360_key(4, 5, 45, "时间", "其他"),
    cc360_key(5, 0, 46, "F1", "插入"),
    cc360_key(5, 1, 47, "F2", "删除"),
    cc360_key(5, 2, 48, "F3", "查找"),
    cc360_key(5, 3, 49, "F4", "修改"),
    cc360_key(5, 4, 50, "网络", "NET"),
    cc360_key(6, 0, 51, "ON/OFF", "PWR"),
];

/// NC360 keypad: same 10x4 matrix as the CC360 with the NC360 legends.
const LAYOUT_NC360: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T"),
    cc360_key(0, 5, 5, "Y/8", "Y"),
    cc360_key(0, 6, 6, "U/9", "U"),
    cc360_key(0, 7, 7, "I/%", "I"),
    cc360_key(0, 8, 8, "O/÷", "O"),
    cc360_key(0, 9, 9, "P/MC", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G"),
    cc360_key(1, 5, 15, "H/5", "H"),
    cc360_key(1, 6, 16, "J/6", "J"),
    cc360_key(1, 7, 17, "K/±", "K"),
    cc360_key(1, 8, 18, "L/×", "L"),
    cc360_key(1, 9, 19, "输入", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B"),
    cc360_key(2, 5, 25, "N/2", "N"),
    cc360_key(2, 6, 26, "M/3", "M"),
    cc360_key(2, 7, 27, "税率", "税"),
    cc360_key(2, 8, 28, "上档", "-"),
    cc360_key(2, 9, 29, "M-", "M-"),
    cc360_key(3, 0, 30, "求助", "HELP"),
    cc360_key(3, 1, 31, "中英数", "SHIFT"),
    cc360_key(3, 2, 32, "输入法", "IME"),
    cc360_key(3, 3, 33, "跳出", "ESC"),
    cc360_key(3, 4, 34, "符号/0", "0"),
    cc360_key(3, 5, 35, "·", "."),
    cc360_key(3, 6, 36, "空格/=", "="),
    cc360_key(3, 7, 37, "左", "LEFT"),
    cc360_key(3, 8, 38, "下", "DOWN"),
    cc360_key(3, 9, 39, "右/M+", "RIGHT"),
    cc360_key(4, 0, 40, "名片", "通讯"),
    cc360_key(4, 1, 41, "英汉", "汉英"),
    cc360_key(4, 2, 42, "计算", "换算"),
    cc360_key(4, 3, 43, "提醒", "游戏"),
    cc360_key(4, 4, 44, "记事", "资料"),
    cc360_key(4, 5, 45, "时间", "其他"),
    cc360_key(5, 0, 46, "F1", "插入"),
    cc360_key(5, 1, 47, "F2", "删除"),
    cc360_key(5, 2, 48, "F3", "查找"),
    cc360_key(5, 3, 49, "F4", "修改"),
    cc360_key(5, 4, 50, "网络", "NET"),
    cc360_key(6, 0, 51, "ON/OFF", "PWR"),
];

/// PC1000A keypad: the same 10x4 matrix with three pink pills, the four
/// round function keys and the yellow power key.
const LAYOUT_PC1000A: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I/%", "I/%"),
    cc360_key(0, 8, 8, "O/÷", "O/÷"),
    cc360_key(0, 9, 9, "P/MC", "P/MC"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K/±", "K/±"),
    cc360_key(1, 8, 18, "L/×", "L/×"),
    cc360_key(1, 9, 53, "输入/MR", "MR"),
    cc360_key(2, 0, 19, "Z", "Z"),
    cc360_key(2, 1, 20, "X", "X"),
    cc360_key(2, 2, 21, "C", "C"),
    cc360_key(2, 3, 22, "V", "V"),
    cc360_key(2, 4, 23, "B/1", "B/1"),
    cc360_key(2, 5, 24, "N/2", "N/2"),
    cc360_key(2, 6, 25, "M/3", "M/3"),
    cc360_key(2, 7, 26, "税", "税"),
    cc360_key(2, 8, 27, "−", "−"),
    cc360_key(2, 9, 28, "M-", "M-"),
    cc360_key(3, 0, 29, "求助", "求助"),
    cc360_key(3, 1, 30, "中英数", "中英数"),
    cc360_key(3, 2, 31, "输入法", "输入法"),
    cc360_key(3, 3, 32, "跳出", "跳出"),
    cc360_key(3, 4, 33, "符号", "符号"),
    cc360_key(3, 5, 34, "·", "·"),
    cc360_key(3, 6, 35, "空格", "空格"),
    cc360_key(3, 7, 36, "◀", "◀"),
    cc360_key(3, 8, 37, "▼", "▼"),
    cc360_key(3, 9, 38, "▶M+", "▶M+"),
    cc360_key(4, 0, 39, "英汉", "英汉"),
    cc360_key(4, 1, 40, "名片", "名片"),
    cc360_key(4, 2, 41, "计算", "计算"),
    cc360_key(4, 3, 42, "提醒", "提醒"),
    cc360_key(4, 4, 43, "资料", "资料"),
    cc360_key(4, 5, 44, "时间", "时间"),
    cc360_key(5, 0, 45, "发音", "发音"),
    cc360_key(5, 1, 46, "报时", "报时"),
    cc360_key(5, 2, 47, "网络", "网络"),
    cc360_key(5, 3, 48, "F1", "F1"),
    cc360_key(5, 4, 49, "F2", "F2"),
    cc360_key(5, 5, 50, "F3", "F3"),
    cc360_key(5, 6, 51, "F4", "F4"),
    cc360_key(6, 0, 52, "ON/OFF", "PWR"),
];

/// PC110 keypad: a nine-column, four-row grid.
const LAYOUT_PC110: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(1, 0, 9, "A", "A"),
    cc360_key(1, 1, 10, "S", "S"),
    cc360_key(1, 2, 11, "D", "D"),
    cc360_key(1, 3, 12, "F", "F"),
    cc360_key(1, 4, 13, "G/4", "G/4"),
    cc360_key(1, 5, 14, "H/5", "H/5"),
    cc360_key(1, 6, 15, "J/6", "J/6"),
    cc360_key(1, 7, 16, "K", "K"),
    cc360_key(1, 8, 17, "L", "L"),
    cc360_key(2, 0, 18, "Z", "Z"),
    cc360_key(2, 1, 19, "X", "X"),
    cc360_key(2, 2, 20, "C", "C"),
    cc360_key(2, 3, 21, "V", "V"),
    cc360_key(2, 4, 22, "B/1", "B/1"),
    cc360_key(2, 5, 23, "N/2", "N/2"),
    cc360_key(2, 6, 24, "M/3", "M/3"),
    cc360_key(2, 7, 25, "上", "上"),
    cc360_key(2, 8, 26, "输入", "输入"),
    cc360_key(3, 0, 27, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 28, "求助", "求助"),
    cc360_key(3, 2, 29, "中英數", "中英數"),
    cc360_key(3, 3, 30, "跳出", "跳出"),
    cc360_key(3, 4, 31, "P/0", "P/0"),
    cc360_key(3, 5, 32, "·", "·"),
    cc360_key(3, 6, 33, "左", "左"),
    cc360_key(3, 7, 34, "下", "下"),
    cc360_key(3, 8, 35, "右", "右"),
];

/// PC120 keypad: a nine-column, four-row grid.
const LAYOUT_PC120: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(1, 0, 9, "A", "A"),
    cc360_key(1, 1, 10, "S", "S"),
    cc360_key(1, 2, 11, "D", "D"),
    cc360_key(1, 3, 12, "F", "F"),
    cc360_key(1, 4, 13, "G/4", "G/4"),
    cc360_key(1, 5, 14, "H/5", "H/5"),
    cc360_key(1, 6, 15, "J/6", "J/6"),
    cc360_key(1, 7, 16, "K", "K"),
    cc360_key(1, 8, 17, "L", "L"),
    cc360_key(2, 0, 18, "Z", "Z"),
    cc360_key(2, 1, 19, "X", "X"),
    cc360_key(2, 2, 20, "C", "C"),
    cc360_key(2, 3, 21, "V", "V"),
    cc360_key(2, 4, 22, "B/1", "B/1"),
    cc360_key(2, 5, 23, "N/2", "N/2"),
    cc360_key(2, 6, 24, "M/3", "M/3"),
    cc360_key(2, 7, 25, "上", "上"),
    cc360_key(2, 8, 26, "输入", "输入"),
    cc360_key(3, 0, 27, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 28, "求助", "求助"),
    cc360_key(3, 2, 29, "中英數", "中英數"),
    cc360_key(3, 3, 30, "跳出", "跳出"),
    cc360_key(3, 4, 31, "P/0", "P/0"),
    cc360_key(3, 5, 32, "·", "·"),
    cc360_key(3, 6, 33, "左", "左"),
    cc360_key(3, 7, 34, "下", "下"),
    cc360_key(3, 8, 35, "右", "右"),
];

/// PC200 keypad: a ten-column, four-row grid.
const LAYOUT_PC200: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "跳出", "跳出"),
    cc360_key(3, 4, 34, "P/0", "P/0"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC220 keypad: a ten-column, four-row grid.
const LAYOUT_PC220: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "跳出", "跳出"),
    cc360_key(3, 4, 34, "P/0", "P/0"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC260 keypad: a ten-column, four-row grid.
const LAYOUT_PC260: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "跳出", "跳出"),
    cc360_key(3, 4, 34, "P/0", "P/0"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC270 keypad: a ten-column, four-row grid.
const LAYOUT_PC270: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "跳出", "跳出"),
    cc360_key(3, 4, 34, "P/0", "P/0"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC500 keypad: a ten-column, four-row grid.
const LAYOUT_PC500: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "求助", "求助"),
    cc360_key(3, 1, 31, "中英数", "中英数"),
    cc360_key(3, 2, 32, "输入法", "输入法"),
    cc360_key(3, 3, 33, "跳出", "跳出"),
    cc360_key(3, 4, 34, "符号", "符号"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC530 Port 4 row and Port 0 column for each physical key.
const LAYOUT_PC530: &[KeyDef] = &[
    cc360_key(0, 0, 0x0F, "Q", "Q"),
    cc360_key(0, 1, 0x0E, "W", "W"),
    cc360_key(0, 2, 0x0D, "E", "E"),
    cc360_key(0, 3, 0x0C, "R", "R"),
    cc360_key(0, 4, 0x0B, "T/7", "T/7"),
    cc360_key(0, 5, 0x0A, "Y/8", "Y/8"),
    cc360_key(0, 6, 0x09, "U/9", "U/9"),
    cc360_key(0, 7, 0x2F, "I", "I"),
    cc360_key(0, 8, 0x2E, "O", "O"),
    cc360_key(0, 9, 0x2D, "P", "P"),
    cc360_key(1, 0, 0x17, "A", "A"),
    cc360_key(1, 1, 0x16, "S", "S"),
    cc360_key(1, 2, 0x15, "D", "D"),
    cc360_key(1, 3, 0x14, "F", "F"),
    cc360_key(1, 4, 0x13, "G/4", "G/4"),
    cc360_key(1, 5, 0x12, "H/5", "H/5"),
    cc360_key(1, 6, 0x11, "J/6", "J/6"),
    cc360_key(1, 7, 0x2C, "K", "K"),
    cc360_key(1, 8, 0x2B, "L", "L"),
    cc360_key(1, 9, 0x29, "ENT", "ENT"),
    cc360_key(2, 0, 0x1F, "Z", "Z"),
    cc360_key(2, 1, 0x1E, "X", "X"),
    cc360_key(2, 2, 0x1D, "C", "C"),
    cc360_key(2, 3, 0x1C, "V", "V"),
    cc360_key(2, 4, 0x1B, "B/1", "B/1"),
    cc360_key(2, 5, 0x1A, "N/2", "N/2"),
    cc360_key(2, 6, 0x19, "M/3", "M/3"),
    cc360_key(2, 7, 0x36, "PGUP", "PGUP"),
    cc360_key(2, 8, 0x31, "UP", "UP"),
    cc360_key(2, 9, 0x35, "PGDN", "PGDN"),
    cc360_key(3, 0, 0x27, "HELP", "HELP"),
    cc360_key(3, 1, 0x26, "SHIFT", "SHIFT"),
    cc360_key(3, 2, 0x25, "IME", "IME"),
    cc360_key(3, 3, 0x24, "ESC", "ESC"),
    cc360_key(3, 4, 0x23, "0", "0"),
    cc360_key(3, 5, 0x22, ".", "."),
    cc360_key(3, 6, 0x21, "SPC", "SPC"),
    cc360_key(3, 7, 0x33, "LT", "LT"),
    cc360_key(3, 8, 0x32, "DN", "DN"),
    cc360_key(3, 9, 0x34, "RT", "RT"),
    cc360_key(4, 0, 0x00, "DICT", "F5"),
    cc360_key(4, 1, 0x08, "CARD", "F6"),
    cc360_key(4, 2, 0x10, "CALC", "F7"),
    cc360_key(4, 3, 0x18, "MEMO", "F8"),
    cc360_key(4, 4, 0x20, "DATA", "F9"),
    cc360_key(4, 5, 0x28, "TIME", "F10"),
    cc360_key(5, 0, 0x30, "POWER", "F12"),
    cc360_key(5, 1, 0x07, "VOICE", "发音"),
    cc360_key(5, 2, 0x06, "REPORT", "报时"),
    cc360_key(5, 3, 0x05, "NET", "F11"),
    cc360_key(5, 4, 0x04, "F1", "F1"),
    cc360_key(5, 5, 0x03, "F2", "F2"),
    cc360_key(5, 6, 0x02, "F3", "F3"),
    cc360_key(5, 7, 0x01, "F4", "F4"),
];

/// PC560 keypad: a ten-column, four-row grid.
const LAYOUT_PC560: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "输入法", "输入法"),
    cc360_key(3, 4, 34, "符号", "符号"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// PC700 keypad: a ten-column, four-row grid.
const LAYOUT_PC700: &[KeyDef] = &[
    cc360_key(0, 0, 0, "Q", "Q"),
    cc360_key(0, 1, 1, "W", "W"),
    cc360_key(0, 2, 2, "E", "E"),
    cc360_key(0, 3, 3, "R", "R"),
    cc360_key(0, 4, 4, "T/7", "T/7"),
    cc360_key(0, 5, 5, "Y/8", "Y/8"),
    cc360_key(0, 6, 6, "U/9", "U/9"),
    cc360_key(0, 7, 7, "I", "I"),
    cc360_key(0, 8, 8, "O", "O"),
    cc360_key(0, 9, 9, "P", "P"),
    cc360_key(1, 0, 10, "A", "A"),
    cc360_key(1, 1, 11, "S", "S"),
    cc360_key(1, 2, 12, "D", "D"),
    cc360_key(1, 3, 13, "F", "F"),
    cc360_key(1, 4, 14, "G/4", "G/4"),
    cc360_key(1, 5, 15, "H/5", "H/5"),
    cc360_key(1, 6, 16, "J/6", "J/6"),
    cc360_key(1, 7, 17, "K", "K"),
    cc360_key(1, 8, 18, "L", "L"),
    cc360_key(1, 9, 19, "MR", "MR"),
    cc360_key(2, 0, 20, "Z", "Z"),
    cc360_key(2, 1, 21, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 23, "V", "V"),
    cc360_key(2, 4, 24, "B/1", "B/1"),
    cc360_key(2, 5, 25, "N/2", "N/2"),
    cc360_key(2, 6, 26, "M/3", "M/3"),
    cc360_key(2, 7, 27, "增值税", "增值税"),
    cc360_key(2, 8, 28, "上", "上"),
    cc360_key(2, 9, 29, "输入", "输入"),
    cc360_key(3, 0, 30, "ON/OFF", "ON/OFF"),
    cc360_key(3, 1, 31, "求助", "求助"),
    cc360_key(3, 2, 32, "中英数", "中英数"),
    cc360_key(3, 3, 33, "输入法", "输入法"),
    cc360_key(3, 4, 34, "符号", "符号"),
    cc360_key(3, 5, 35, "·", "·"),
    cc360_key(3, 6, 36, "空格", "空格"),
    cc360_key(3, 7, 37, "左", "左"),
    cc360_key(3, 8, 38, "下", "下"),
    cc360_key(3, 9, 39, "右", "右"),
];

/// GP150 keypad: two rows of function keys, the scroll arrow pair, the
/// wide enter key and the four quadrants of the directional pad.
const LAYOUT_GP150: &[KeyDef] = &[
    cc360_key(0, 0, 32, "网络", "网络"),
    cc360_key(0, 1, 33, "插入", "插入"),
    cc360_key(0, 2, 34, "删除", "删除"),
    cc360_key(0, 3, 35, "查找", "查找"),
    cc360_key(0, 4, 36, "修改", "修改"),
    cc360_key(0, 5, 37, "切换", "切换"),
    cc360_key(0, 6, 38, "热键1", "热键1"),
    cc360_key(0, 7, 39, "求助", "求助"),
    cc360_key(0, 8, 3, "PGUP", "PGUP"),
    cc360_key(0, 9, 4, "PGDN", "PGDN"),
    cc360_key(1, 0, 42, "目录", "目录"),
    cc360_key(1, 1, 43, "名片", "名片"),
    cc360_key(1, 2, 44, "行程", "行程"),
    cc360_key(1, 3, 45, "计算", "计算"),
    cc360_key(1, 4, 46, "时间", "时间"),
    cc360_key(1, 5, 47, "英汉", "英汉"),
    cc360_key(1, 6, 48, "热键2", "热键2"),
    cc360_key(1, 7, 10, "跳出", "ESC"),
    cc360_key(1, 8, 9, "输入", "ENT"),
    cc360_key(2, 0, 1, "上", "UP"),
    cc360_key(2, 1, 17, "下", "DN"),
    cc360_key(2, 2, 5, "左", "LT"),
    cc360_key(2, 3, 6, "右", "RT"),
];

/// GP160 keypad: a single row of function keys, the scroll keys and the
/// four arrow keys.
const LAYOUT_GP160: &[KeyDef] = &[
    cc360_key(0, 0, 32, "目录", "目录"),
    cc360_key(0, 1, 33, "名片", "名片"),
    cc360_key(0, 2, 34, "英汉", "英汉"),
    cc360_key(0, 3, 35, "热键", "热键"),
    cc360_key(0, 4, 16, "跳出", "ESC"),
    cc360_key(0, 5, 17, "输入", "ENT"),
    cc360_key(0, 6, 3, "PGUP", "PGUP"),
    cc360_key(0, 7, 4, "PGDN", "PGDN"),
    cc360_key(0, 8, 9, "UP", "UP"),
    cc360_key(0, 9, 1, "DN", "DN"),
];

/// PC505 scans eight columns on seven rows and a separate power input.
const LAYOUT_PC505: &[KeyDef] = &[
    cc360_key(0, 0, 0x31, "Q", "Q"),
    cc360_key(0, 1, 0x29, "W", "W"),
    cc360_key(0, 2, 0x21, "E", "E"),
    cc360_key(0, 3, 0x19, "R", "R"),
    cc360_key(0, 4, 0x11, "T/7", "T/7"),
    cc360_key(0, 5, 0x09, "Y/8", "Y/8"),
    cc360_key(0, 6, 0x01, "U/9", "U/9"),
    cc360_key(0, 7, 0x00, "I", "I"),
    cc360_key(0, 8, 0x1E, "O", "O"),
    cc360_key(0, 9, 0x1F, "P", "P"),
    cc360_key(1, 0, 0x32, "A", "A"),
    cc360_key(1, 1, 0x2A, "S", "S"),
    cc360_key(1, 2, 0x22, "D", "D"),
    cc360_key(1, 3, 0x1A, "F", "F"),
    cc360_key(1, 4, 0x12, "G/4", "G/4"),
    cc360_key(1, 5, 0x0A, "H/5", "H/5"),
    cc360_key(1, 6, 0x02, "J/6", "J/6"),
    cc360_key(1, 7, 0x15, "K", "K"),
    cc360_key(1, 8, 0x16, "L", "L"),
    cc360_key(1, 9, 0x17, "MR", "MR"),
    cc360_key(2, 0, 0x33, "Z", "Z"),
    cc360_key(2, 1, 0x2B, "X", "X"),
    cc360_key(2, 2, 0x23, "C", "C"),
    cc360_key(2, 3, 0x1B, "V", "V"),
    cc360_key(2, 4, 0x13, "B/1", "B/1"),
    cc360_key(2, 5, 0x0B, "N/2", "N/2"),
    cc360_key(2, 6, 0x03, "M/3", "M/3"),
    cc360_key(2, 7, 0x0D, "VAT", "VAT"),
    cc360_key(2, 8, 0x0E, "UP", "UP"),
    cc360_key(2, 9, 0x0F, "ENT", "ENT"),
    cc360_key(3, 0, 0x2C, "HELP", "HELP"),
    cc360_key(3, 1, 0x20, "SHIFT", "SHIFT"),
    cc360_key(3, 2, 0x24, "IME", "IME"),
    cc360_key(3, 3, 0x1C, "ESC", "ESC"),
    cc360_key(3, 4, 0x14, "0", "0"),
    cc360_key(3, 5, 0x0C, ".", "."),
    cc360_key(3, 6, 0x04, "SPC", "SPC"),
    cc360_key(3, 7, 0x05, "LT", "LT"),
    cc360_key(3, 8, 0x06, "DN", "DN"),
    cc360_key(3, 9, 0x07, "RT", "RT"),
    cc360_key(4, 0, 0x37, "DICT", "F5"),
    cc360_key(4, 1, 0x2F, "CARD", "F6"),
    cc360_key(4, 2, 0x27, "CALC", "F7"),
    cc360_key(4, 3, 0x36, "MEMO", "F8"),
    cc360_key(4, 4, 0x26, "DATA", "F9"),
    cc360_key(4, 5, 0x2E, "TIME", "F10"),
    cc360_key(4, 6, 0x35, "F1", "F1"),
    cc360_key(4, 7, 0x2D, "F2", "F2"),
    cc360_key(4, 8, 0x25, "F3", "F3"),
    cc360_key(4, 9, 0x1D, "F4", "F4"),
    cc360_key(4, 10, 0x38, "ON", "F12"),
];

/// PC506 Port 1 rows and input columns.
const LAYOUT_PC506: &[KeyDef] = &[
    cc360_key(0, 0, 0x0F, "Q", "Q"),
    cc360_key(0, 1, 0x0E, "W", "W"),
    cc360_key(0, 2, 0x0D, "E", "E"),
    cc360_key(0, 3, 0x0C, "R", "R"),
    cc360_key(0, 4, 0x0B, "T/7", "T/7"),
    cc360_key(0, 5, 0x0A, "Y/8", "Y/8"),
    cc360_key(0, 6, 0x09, "U/9", "U/9"),
    cc360_key(0, 7, 0x2F, "I", "I"),
    cc360_key(0, 8, 0x2E, "O", "O"),
    cc360_key(0, 9, 0x2D, "P", "P"),
    cc360_key(1, 0, 0x17, "A", "A"),
    cc360_key(1, 1, 0x16, "S", "S"),
    cc360_key(1, 2, 0x15, "D", "D"),
    cc360_key(1, 3, 0x14, "F", "F"),
    cc360_key(1, 4, 0x13, "G/4", "G/4"),
    cc360_key(1, 5, 0x12, "H/5", "H/5"),
    cc360_key(1, 6, 0x11, "J/6", "J/6"),
    cc360_key(1, 7, 0x2C, "K", "K"),
    cc360_key(1, 8, 0x2B, "L", "L"),
    cc360_key(1, 9, 0x29, "ENT", "ENT"),
    cc360_key(2, 0, 0x1F, "Z", "Z"),
    cc360_key(2, 1, 0x1E, "X", "X"),
    cc360_key(2, 2, 0x1D, "C", "C"),
    cc360_key(2, 3, 0x1C, "V", "V"),
    cc360_key(2, 4, 0x1B, "B/1", "B/1"),
    cc360_key(2, 5, 0x1A, "N/2", "N/2"),
    cc360_key(2, 6, 0x19, "M/3", "M/3"),
    cc360_key(2, 7, 0x2A, "PGUP", "PGUP"),
    cc360_key(2, 8, 0x31, "UP", "UP"),
    cc360_key(2, 9, 0x35, "PGDN", "PGDN"),
    cc360_key(3, 0, 0x27, "HELP", "HELP"),
    cc360_key(3, 1, 0x26, "SHIFT", "SHIFT"),
    cc360_key(3, 2, 0x25, "IME", "IME"),
    cc360_key(3, 3, 0x24, "ESC", "ESC"),
    cc360_key(3, 4, 0x23, "0", "0"),
    cc360_key(3, 5, 0x22, ".", "."),
    cc360_key(3, 6, 0x21, "SPC", "SPC"),
    cc360_key(3, 7, 0x33, "LT", "LT"),
    cc360_key(3, 8, 0x32, "DN", "DN"),
    cc360_key(3, 9, 0x34, "RT", "RT"),
    cc360_key(4, 0, 0x00, "DICT", "F5"),
    cc360_key(4, 1, 0x08, "CARD", "F6"),
    cc360_key(4, 2, 0x10, "CALC", "F7"),
    cc360_key(4, 3, 0x18, "MEMO", "F8"),
    cc360_key(4, 4, 0x28, "TIME", "F9"),
    cc360_key(4, 5, 0x04, "F1", "F1"),
    cc360_key(4, 6, 0x03, "F2", "F2"),
    cc360_key(4, 7, 0x02, "F3", "F3"),
    cc360_key(4, 8, 0x01, "F4", "F4"),
    cc360_key(4, 9, 0x30, "POWER", "F12"),
    cc360_key(4, 10, 0x07, "VOICE", "发音"),
];

/// PC1010 keypad: six physical rows, from the green hotkey strip
/// down to the control row. Matrix IDs come from the firmware scan
/// table (row-major IDs 0..63 on the keypad matrix).
const LAYOUT_PC1010: &[KeyDef] = &[
    cc360_key(0, 0, 8, "英汉", "F5"),
    cc360_key(0, 1, 16, "名片", "F6"),
    cc360_key(0, 2, 24, "计算", "F7"),
    cc360_key(0, 3, 40, "提醒", "F8"),
    cc360_key(0, 4, 48, "资料", "F9"),
    cc360_key(0, 5, 56, "时间", "F10"),
    cc360_key(1, 0, 0, "ON/OFF", "F12"),
    cc360_key(1, 1, 2, "发音", ""),
    cc360_key(1, 2, 10, "报时", ""),
    cc360_key(1, 3, 32, "网络", "F11"),
    cc360_key(1, 4, 18, "F1", "F1"),
    cc360_key(1, 5, 26, "F2", "F2"),
    cc360_key(1, 6, 34, "F3", "F3"),
    cc360_key(1, 7, 42, "F4", "F4"),
    cc360_key(2, 0, 4, "Q", "Q"),
    cc360_key(2, 1, 12, "W", "W"),
    cc360_key(2, 2, 20, "E", "E"),
    cc360_key(2, 3, 28, "R", "R"),
    cc360_key(2, 4, 36, "T/7", "T/7"),
    cc360_key(2, 5, 44, "Y/8", "Y/8"),
    cc360_key(2, 6, 52, "U/9", "U/9"),
    cc360_key(2, 7, 60, "I/%", "I/%"),
    cc360_key(2, 8, 3, "O/÷", "O/÷"),
    cc360_key(2, 9, 35, "P/MC", "P/MC"),
    cc360_key(3, 0, 5, "A", "A"),
    cc360_key(3, 1, 13, "S", "S"),
    cc360_key(3, 2, 21, "D", "D"),
    cc360_key(3, 3, 29, "F", "F"),
    cc360_key(3, 4, 37, "G/4", "G/4"),
    cc360_key(3, 5, 45, "H/5", "H/5"),
    cc360_key(3, 6, 53, "J/6", "J/6"),
    cc360_key(3, 7, 61, "K", "K"),
    cc360_key(3, 8, 11, "L", "L"),
    cc360_key(3, 9, 43, "MR/输入", "ENT"),
    cc360_key(4, 0, 6, "Z", "Z"),
    cc360_key(4, 1, 14, "X", "X"),
    cc360_key(4, 2, 22, "C", "C"),
    cc360_key(4, 3, 30, "V", "V"),
    cc360_key(4, 4, 38, "B/1", "B/1"),
    cc360_key(4, 5, 46, "N/2", "N/2"),
    cc360_key(4, 6, 54, "M/3", "M/3"),
    cc360_key(4, 7, 62, "▲税", "PGUP"),
    cc360_key(4, 8, 19, "▲", "UP"),
    cc360_key(4, 9, 51, "▼M-", "PGDN"),
    cc360_key(5, 0, 7, "求助", "HELP"),
    cc360_key(5, 1, 15, "中英数", "SHIFT"),
    cc360_key(5, 2, 23, "输入法", "IME"),
    cc360_key(5, 3, 31, "跳出", "ESC"),
    cc360_key(5, 4, 39, "符号/0", "0"),
    cc360_key(5, 5, 47, "·", "."),
    cc360_key(5, 6, 55, "空格", "SPC"),
    cc360_key(5, 7, 63, "◀", "LT"),
    cc360_key(5, 8, 27, "▼", "DN"),
    cc360_key(5, 9, 59, "▶", "RT"),
];

/// PC1300 keypad and deck buttons.
const LAYOUT_PC1300: &[KeyDef] = &[
    cc360_key(0, 0, 4, "Q", "Q"),
    cc360_key(0, 1, 12, "W", "W"),
    cc360_key(0, 2, 20, "E", "E"),
    cc360_key(0, 3, 28, "R", "R"),
    cc360_key(0, 4, 36, "T/7", "T/7"),
    cc360_key(0, 5, 44, "Y/8", "Y/8"),
    cc360_key(0, 6, 52, "U/9", "U/9"),
    cc360_key(0, 7, 60, "I/%", "I/%"),
    cc360_key(0, 8, 3, "O/÷", "O/÷"),
    cc360_key(0, 9, 35, "P/MC", "P/MC"),
    cc360_key(1, 0, 5, "A", "A"),
    cc360_key(1, 1, 13, "S", "S"),
    cc360_key(1, 2, 21, "D", "D"),
    cc360_key(1, 3, 29, "F", "F"),
    cc360_key(1, 4, 37, "G/4", "G/4"),
    cc360_key(1, 5, 45, "H/5", "H/5"),
    cc360_key(1, 6, 53, "J/6", "J/6"),
    cc360_key(1, 7, 61, "K", "K"),
    cc360_key(1, 8, 11, "L", "L"),
    cc360_key(1, 9, 43, "MR/输入", "ENT"),
    cc360_key(2, 0, 6, "Z", "Z"),
    cc360_key(2, 1, 14, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 30, "V", "V"),
    cc360_key(2, 4, 38, "B/1", "B/1"),
    cc360_key(2, 5, 46, "N/2", "N/2"),
    cc360_key(2, 6, 54, "M/3", "M/3"),
    cc360_key(2, 7, 62, "▲税", "PGUP"),
    cc360_key(2, 8, 19, "▲", "UP"),
    cc360_key(2, 9, 51, "▼M-", "PGDN"),
    cc360_key(3, 0, 7, "求助", "HELP"),
    cc360_key(3, 1, 15, "中英数", "SHIFT"),
    cc360_key(3, 2, 23, "输入法", "IME"),
    cc360_key(3, 3, 31, "跳出", "ESC"),
    cc360_key(3, 4, 39, "符号/0", "0"),
    cc360_key(3, 5, 47, "·", "."),
    cc360_key(3, 6, 55, "空格", "SPC"),
    cc360_key(3, 7, 63, "◀", "LT"),
    cc360_key(3, 8, 27, "▼", "DN"),
    cc360_key(3, 9, 59, "▶", "RT"),
    cc360_key(4, 0, 18, "F1", "F1"),
    cc360_key(4, 1, 26, "F2", "F2"),
    cc360_key(4, 2, 34, "F3", "F3"),
    cc360_key(4, 3, 42, "F4", "F4"),
    cc360_key(4, 4, 0, "ON/OFF", "F12"),
    cc360_key(4, 5, 32, "网络", "F11"),
    cc360_key(4, 6, 10, "房间", ""),
    cc360_key(4, 7, 2, "发音", ""),
    cc360_key(4, 8, 8, "英汉", "F5"),
    cc360_key(4, 9, 48, "剑桥", "F6"),
    cc360_key(4, 10, 56, "新华", "F7"),
    cc360_key(4, 11, 16, "名片", "F8"),
    cc360_key(4, 12, 40, "计算", "F9"),
    cc360_key(4, 13, 24, "时间", "F10"),
];

/// PC2300 keypad and deck buttons.
const LAYOUT_PC2300: &[KeyDef] = &[
    cc360_key(0, 0, 4, "Q", "Q"),
    cc360_key(0, 1, 12, "W", "W"),
    cc360_key(0, 2, 20, "E", "E"),
    cc360_key(0, 3, 28, "R", "R"),
    cc360_key(0, 4, 36, "T/7", "T/7"),
    cc360_key(0, 5, 44, "Y/8", "Y/8"),
    cc360_key(0, 6, 52, "U/9", "U/9"),
    cc360_key(0, 7, 60, "I/%", "I/%"),
    cc360_key(0, 8, 3, "O/÷", "O/÷"),
    cc360_key(0, 9, 35, "P/MC", "P/MC"),
    cc360_key(1, 0, 5, "A", "A"),
    cc360_key(1, 1, 13, "S", "S"),
    cc360_key(1, 2, 21, "D", "D"),
    cc360_key(1, 3, 29, "F", "F"),
    cc360_key(1, 4, 37, "G/4", "G/4"),
    cc360_key(1, 5, 45, "H/5", "H/5"),
    cc360_key(1, 6, 53, "J/6", "J/6"),
    cc360_key(1, 7, 61, "K", "K"),
    cc360_key(1, 8, 11, "L", "L"),
    cc360_key(1, 9, 43, "MR/输入", "ENT"),
    cc360_key(2, 0, 6, "Z", "Z"),
    cc360_key(2, 1, 14, "X", "X"),
    cc360_key(2, 2, 22, "C", "C"),
    cc360_key(2, 3, 30, "V", "V"),
    cc360_key(2, 4, 38, "B/1", "B/1"),
    cc360_key(2, 5, 46, "N/2", "N/2"),
    cc360_key(2, 6, 54, "M/3", "M/3"),
    cc360_key(2, 7, 62, "▲税", "PGUP"),
    cc360_key(2, 8, 19, "▲", "UP"),
    cc360_key(2, 9, 51, "▼M-", "PGDN"),
    cc360_key(3, 0, 7, "求助", "HELP"),
    cc360_key(3, 1, 15, "中英数", "SHIFT"),
    cc360_key(3, 2, 23, "输入法", "IME"),
    cc360_key(3, 3, 31, "跳出", "ESC"),
    cc360_key(3, 4, 39, "符号/0", "0"),
    cc360_key(3, 5, 47, "·", "."),
    cc360_key(3, 6, 55, "空格", "SPC"),
    cc360_key(3, 7, 63, "◀", "LT"),
    cc360_key(3, 8, 27, "▼", "DN"),
    cc360_key(3, 9, 59, "▶", "RT"),
    cc360_key(4, 0, 18, "F1", "F1"),
    cc360_key(4, 1, 26, "F2", "F2"),
    cc360_key(4, 2, 34, "F3", "F3"),
    cc360_key(4, 3, 42, "F4", "F4"),
    cc360_key(4, 4, 0, "ON/OFF", "F12"),
    cc360_key(4, 5, 32, "网络", "F11"),
    cc360_key(4, 6, 10, "复读", ""),
    cc360_key(4, 7, 2, "发音", ""),
    cc360_key(4, 8, 8, "英汉", "F5"),
    cc360_key(4, 9, 48, "行程", "F6"),
    cc360_key(4, 10, 56, "时间", "F7"),
    cc360_key(4, 11, 16, "剑桥", "F8"),
    cc360_key(4, 12, 40, "名片", "F9"),
    cc360_key(4, 13, 24, "计算", "F10"),
];

/// Keypad layout for a model, used by frontends to draw the virtual
/// keypad and translate mouse clicks.
pub fn layout_for(model: MachineModel) -> &'static [KeyDef] {
    match model {
        MachineModel::Nc1020 => LAYOUT_NC1020,
        MachineModel::Nc2000 | MachineModel::Nc2600c => LAYOUT_NC2000,
        MachineModel::Nc3000 => LAYOUT_NC3000,
        MachineModel::Tc1000 | MachineModel::Tc1000s | MachineModel::Tc808 => LAYOUT_TC1000,
        MachineModel::Tc800 => LAYOUT_TC800,
        MachineModel::Tc806 => LAYOUT_TC806,
        MachineModel::Cc100 => LAYOUT_CC100,
        MachineModel::Cc880 => LAYOUT_CC880,
        MachineModel::Cc180 => LAYOUT_CC180,
        MachineModel::Cc300 => LAYOUT_CC300,
        MachineModel::Cc360 => LAYOUT_CC360,
        MachineModel::Nc360 => LAYOUT_NC360,
        MachineModel::Pc1000a => LAYOUT_PC1000A,
        MachineModel::Pc110 => LAYOUT_PC110,
        MachineModel::Pc120 => LAYOUT_PC120,
        MachineModel::Pc200 => LAYOUT_PC200,
        MachineModel::Pc220 => LAYOUT_PC220,
        MachineModel::Pc260 => LAYOUT_PC260,
        MachineModel::Pc270 => LAYOUT_PC270,
        MachineModel::Pc500 => LAYOUT_PC500,
        MachineModel::Pc530 => LAYOUT_PC530,
        MachineModel::Pc560 => LAYOUT_PC560,
        MachineModel::Pc700 => LAYOUT_PC700,
        MachineModel::Gp150 => LAYOUT_GP150,
        MachineModel::Gp160 => LAYOUT_GP160,
        MachineModel::Pc505 => LAYOUT_PC505,
        MachineModel::Pc506 => LAYOUT_PC506,
        MachineModel::Pc1010 => LAYOUT_PC1010,
        MachineModel::Pc1300 => LAYOUT_PC1300,
        MachineModel::Pc2300 => LAYOUT_PC2300,
        MachineModel::Pc1000 | MachineModel::Cc800 => LAYOUT_PC1000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nc1020_layout_uses_reference_matrix_ids() {
        let layout = layout_for(MachineModel::Nc1020);
        let expected = [
            ("DICT", 0x0B),
            ("CARD", 0x0C),
            ("CALC", 0x0D),
            ("MEMO", 0x0A),
            ("DATA", 0x09),
            ("TIME", 0x08),
            ("NET", 0x0E),
            ("Q", 0x20),
            ("A", 0x28),
            ("Z", 0x30),
            ("SPC", 0x3E),
        ];

        for (label, key_id) in expected {
            let key = layout.iter().find(|key| key.label == label).unwrap();
            assert_eq!(key_id_for(MachineModel::Nc1020, key.row, key.col), key_id);
        }
        assert_eq!(layout.len(), 52);
    }

    #[test]
    fn shared_host_keys_follow_each_models_layout() {
        let expectations = [
            (MachineModel::Nc1020, 0x1a),
            (MachineModel::Pc1000, 0x32),
            (MachineModel::Cc800, 0x32),
            (MachineModel::Nc2000, 0x13),
            (MachineModel::Nc2600c, 0x13),
            (MachineModel::Nc3000, 0x13),
            (MachineModel::Tc1000, 0x13),
            (MachineModel::Tc1000s, 0x13),
            (MachineModel::Tc808, 0x13),
            (MachineModel::Tc800, 0x0f),
            (MachineModel::Tc806, 0x3b),
            (MachineModel::Pc1010, 19),
        ];

        for (model, expected) in expectations {
            assert_eq!(key_id_for_host_key(model, HostKey::Up), Some(expected));
        }
    }

    #[test]
    fn shared_host_keys_support_aliases_and_power_keys() {
        assert_eq!(
            key_id_for_host_key(MachineModel::Nc2000, HostKey::Letter('b')),
            key_id_for_host_key(MachineModel::Nc2000, HostKey::Digit(1))
        );
        for model in [
            MachineModel::Nc1020,
            MachineModel::Pc1000,
            MachineModel::Cc800,
            MachineModel::Nc2000,
            MachineModel::Nc2600c,
            MachineModel::Nc3000,
            MachineModel::Tc1000,
            MachineModel::Tc1000s,
            MachineModel::Tc808,
            MachineModel::Tc800,
            MachineModel::Tc806,
        ] {
            assert_eq!(
                key_id_for_host_key(model, HostKey::Function(12)),
                key_id_for_host_key(model, HostKey::Delete)
            );
        }
    }

    #[test]
    fn shared_host_keys_cover_visible_special_keys() {
        for model in [
            MachineModel::Nc1020,
            MachineModel::Pc1000,
            MachineModel::Cc800,
            MachineModel::Nc2000,
            MachineModel::Nc2600c,
            MachineModel::Nc3000,
            MachineModel::Tc1000,
            MachineModel::Tc1000s,
            MachineModel::Tc808,
            MachineModel::Tc800,
            MachineModel::Tc806,
        ] {
            for host_key in [
                HostKey::LeftBracket,
                HostKey::RightBracket,
                HostKey::Backslash,
                HostKey::Period,
                HostKey::Comma,
                HostKey::Slash,
                HostKey::Equals,
            ] {
                assert!(
                    key_id_for_host_key(model, host_key).is_some(),
                    "{host_key:?} is missing for {model:?}"
                );
            }
            assert_eq!(
                key_id_for_host_key(model, HostKey::Comma),
                key_id_for_host_key(model, HostKey::PageUp)
            );
            assert_eq!(
                key_id_for_host_key(model, HostKey::Slash),
                key_id_for_host_key(model, HostKey::PageDown)
            );
            assert_eq!(
                key_id_for_host_key(model, HostKey::Equals),
                key_id_for_host_key(model, HostKey::Space)
            );
        }
    }

    #[test]
    fn retropad_snapshots_preserve_other_input_sources() {
        let model = MachineModel::Pc1000;
        let mut input = FrontendInputState::default();
        let enter = key_id_for_host_key(model, HostKey::Return).unwrap() as usize;
        let back = key_id_for_host_key(model, HostKey::Escape).unwrap() as usize;

        input.set_keyboard_key(HostKey::Return, true);
        input.set_retropad(|button| matches!(button, RetroPadButton::A | RetroPadButton::B));
        input.sync(model, |_, _| {});
        assert!(input.pressed()[enter]);
        assert!(input.pressed()[back]);

        input.set_retropad(|_| false);
        input.sync(model, |key, down| {
            assert_eq!((key as usize, down), (back, false))
        });
        assert!(input.pressed()[enter]);
        assert!(!input.pressed()[back]);
    }

    #[test]
    fn frontend_input_keeps_same_source_aliases_pressed() {
        let mut input = FrontendInputState::default();
        let mut events = Vec::new();

        input.set_keyboard_key(HostKey::Letter('B'), true);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        input.set_keyboard_key(HostKey::Digit(1), true);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        input.set_keyboard_key(HostKey::Letter('B'), false);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));

        assert_eq!(events, vec![(0x26, true)]);

        input.set_keyboard_key(HostKey::Digit(1), false);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        assert_eq!(events, vec![(0x26, true), (0x26, false)]);
    }

    #[test]
    fn set_keyboard_keys_replaces_the_whole_level_snapshot() {
        let mut input = FrontendInputState::default();
        let mut events = Vec::new();
        let model = MachineModel::Nc2000;

        input.set_keyboard_keys([HostKey::Up, HostKey::Return]);
        input.sync(model, |key, down| events.push((key, down)));
        let up = key_id_for_host_key(model, HostKey::Up).unwrap();
        let enter = key_id_for_host_key(model, HostKey::Return).unwrap();
        assert!(input.pressed()[up as usize]);
        assert!(input.pressed()[enter as usize]);

        // A new frame with only Return held must release Up even though no
        // explicit release edge was delivered.
        input.set_keyboard_keys([HostKey::Return]);
        input.sync(model, |key, down| events.push((key, down)));
        assert!(!input.pressed()[up as usize]);
        assert!(input.pressed()[enter as usize]);
        assert_eq!(events, vec![(up, true), (enter, true), (up, false)]);

        // An empty frame releases everything.
        input.set_keyboard_keys([]);
        input.sync(model, |key, down| events.push((key, down)));
        assert!(input.pressed().iter().all(|&pressed| !pressed));
    }

    #[test]
    fn frontend_input_merges_keyboard_controller_and_pointer() {
        let mut input = FrontendInputState::default();
        let mut events = Vec::new();

        input.set_keyboard_key(HostKey::Up, true);
        input.set_controller_key(HostKey::Up, true);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        input.set_keyboard_key(HostKey::Up, false);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        input.set_pointer_key(Some(0x13));
        input.set_controller_key(HostKey::Up, false);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));

        assert_eq!(events, vec![(0x13, true)]);

        input.set_pointer_key(None);
        input.sync(MachineModel::Nc2000, |key, down| events.push((key, down)));
        assert_eq!(events, vec![(0x13, true), (0x13, false)]);
    }

    #[test]
    fn tc1000_series_adds_repeat_key() {
        for model in [
            MachineModel::Tc1000,
            MachineModel::Tc1000s,
            MachineModel::Tc808,
        ] {
            assert_eq!(
                layout_for(model).len(),
                layout_for(MachineModel::Nc3000).len() + 1
            );
            assert_eq!(key_id_for_host_key(model, HostKey::Home), Some(0x3a));
        }
        assert_eq!(
            key_id_for_host_key(MachineModel::Nc3000, HostKey::Home),
            None
        );
    }

    #[test]
    fn pc1010_layout_follows_the_firmware_keypad_matrix() {
        let layout = layout_for(MachineModel::Pc1010);
        assert_eq!(layout.len(), 54);
        let expected = [
            ("英汉", 8),
            ("名片", 16),
            ("计算", 24),
            ("提醒", 40),
            ("资料", 48),
            ("时间", 56),
            ("ON/OFF", 0),
            ("发音", 2),
            ("报时", 10),
            ("网络", 32),
            ("F1", 18),
            ("F2", 26),
            ("F3", 34),
            ("F4", 42),
            ("Q", 4),
            ("A", 5),
            ("Z", 6),
            ("MR/输入", 43),
            ("求助", 7),
            ("空格", 55),
            ("◀", 63),
            ("▼", 27),
            ("▶", 59),
        ];
        for (label, key_id) in expected {
            let key = layout.iter().find(|key| key.label == label).unwrap();
            assert_eq!(
                key_id_for(MachineModel::Pc1010, key.row, key.col),
                key_id,
                "{label}"
            );
        }

        for (host_key, key_id) in [
            (HostKey::Up, 19),
            (HostKey::Down, 27),
            (HostKey::Left, 63),
            (HostKey::Right, 59),
            (HostKey::Return, 43),
            (HostKey::Escape, 31),
            (HostKey::Space, 55),
            (HostKey::Period, 47),
            (HostKey::Backspace, 26),
            (HostKey::Delete, 0),
        ] {
            assert_eq!(
                key_id_for_host_key(MachineModel::Pc1010, host_key),
                Some(key_id),
                "{host_key:?}"
            );
        }
        for (letter, key_id) in [('a', 5), ('q', 4), ('z', 6), ('p', 35), ('n', 46)] {
            assert_eq!(
                key_id_for_host_key(MachineModel::Pc1010, HostKey::Letter(letter)),
                Some(key_id)
            );
        }
        assert_eq!(
            key_id_for_host_key(MachineModel::Pc1010, HostKey::Function(5)),
            Some(8)
        );
        assert_eq!(
            key_id_for_host_key(MachineModel::Pc1010, HostKey::Function(11)),
            Some(32)
        );
    }

    #[test]
    fn tc800_uses_full_8x8_matrix() {
        let layout = layout_for(MachineModel::Tc800);
        assert_eq!(layout.len(), 64);
        for def in layout {
            assert_eq!(
                key_id_for(MachineModel::Tc800, def.row, def.col),
                def.drow * 8 + def.dcol
            );
        }
        assert_eq!(
            key_id_for_host_key(MachineModel::Tc800, HostKey::Letter('a')),
            Some(0x04)
        );
        assert_eq!(
            key_id_for_host_key(MachineModel::Tc800, HostKey::Return),
            Some(0x07)
        );
        assert_eq!(
            key_id_for_host_key(MachineModel::Tc800, HostKey::Escape),
            Some(0x36)
        );
    }
}
