// Placeholder "preview" machine shared by models that only have a
// device-shell preview.
//
// Native emulation for these models is not implemented yet. The machine
// still boots so frontends can present the device shell; the LCD shows a
// notice that the model is not supported yet.

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::cpu::Cpu;
use crate::lcd::{Lcd, LCD_BUFFER_SIZE, LCD_HEIGHT, LCD_WIDTH};
use crate::machine::{Machine, MachineModel, RomFiles};
use crate::save::SaveState;

/// Notice text rendered on the LCD: "该机型尚未支持".
const NOTICE: &str = "该机型尚未支持";

/// 16x16 bitmap glyphs for NOTICE, one row per u16 with the leftmost pixel
/// in bit 15 (matching the LCD's MSB-first bit order).
const NOTICE_GLYPHS: [[u16; 16]; 7] = [
    [
        0x0000, 0x4040, 0x2040, 0x37FE, 0x0180, 0xE310, 0x2630, 0x27EC, 0x20C8, 0x23B0, 0x2670,
        0x20D8, 0x3B8C, 0x3604, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x11F0, 0x1110, 0xFD10, 0x3110, 0x3110, 0x3910, 0x7510, 0x5110, 0xD310, 0x1212,
        0x1212, 0x1616, 0x141C, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x7FA4, 0x1224, 0x1224, 0xFFA4, 0x3224, 0x2204, 0x620C, 0x4238, 0x0100, 0x3FF8,
        0x0100, 0x0100, 0xFFFE, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x0100, 0x2108, 0x3130, 0x0920, 0x7FFC, 0x4004, 0x4004, 0x4FE4, 0x4824, 0x4824,
        0x4FE4, 0x480C, 0x4038, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x0100, 0x0100, 0x0100, 0x7FFC, 0x0100, 0x0100, 0xFFFE, 0x0380, 0x0540, 0x1920,
        0x3118, 0xC106, 0x0100, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x0100, 0x0100, 0xFFFE, 0x0100, 0x0100, 0x3FF0, 0x1810, 0x0830, 0x0460, 0x03C0,
        0x0380, 0x1EF0, 0x601C, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x2060, 0x23FC, 0xF860, 0x3060, 0x27FE, 0x3800, 0x7000, 0xE7FE, 0x2018, 0x2318,
        0x2118, 0x2018, 0xE070, 0x0000, 0x0000,
    ],
];

/// Placeholder machine for a model that only has a device-shell preview.
pub struct PreviewMachine {
    model: MachineModel,
    lcd: Lcd,
    framebuffer: Vec<u8>,
    #[allow(dead_code)]
    keys: [bool; 64],
}

#[derive(Serialize, Deserialize)]
struct PreviewPersistentState {
    version: u8,
}

impl PreviewMachine {
    pub fn new(model: MachineModel) -> Result<Self> {
        debug_assert!(model.is_preview());
        let mut machine = Self {
            model,
            lcd: Lcd::new(),
            framebuffer: vec![0; LCD_BUFFER_SIZE],
            keys: [false; 64],
        };
        machine.paint_notice();
        Ok(machine)
    }

    fn paint_notice(&mut self) {
        debug_assert_eq!(NOTICE.chars().count(), NOTICE_GLYPHS.len());
        self.framebuffer.fill(0);
        let width = NOTICE_GLYPHS.len() * 16;
        let left = (LCD_WIDTH - width) / 2;
        let top = (LCD_HEIGHT - 16) / 2;
        for (index, glyph) in NOTICE_GLYPHS.iter().enumerate() {
            let origin_x = left + index * 16;
            for (row, bits) in glyph.iter().enumerate() {
                let y = top + row;
                for column in 0..16 {
                    if bits & (1 << (15 - column)) == 0 {
                        continue;
                    }
                    let x = origin_x + column;
                    let byte = y * LCD_WIDTH + x;
                    self.framebuffer[byte / 8] |= 1 << (7 - byte % 8);
                }
            }
        }
        self.lcd.copy_from(&self.framebuffer, 0);
    }
}

impl Machine for PreviewMachine {
    fn model(&self) -> MachineModel {
        self.model
    }

    fn reset(&mut self) {
        self.keys.fill(false);
        self.paint_notice();
    }

    fn load_rom(&mut self, _files: &RomFiles) -> Result<()> {
        Ok(())
    }

    fn installed_applications(&self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    fn install_application(
        &mut self,
        _name: &str,
        _payload: &[u8],
        _replace: Option<&str>,
    ) -> Result<()> {
        anyhow::bail!(
            "{} application installation is not supported yet",
            self.model.name().to_uppercase()
        )
    }

    fn set_key(&mut self, key_id: u8, pressed: bool) {
        if let Some(state) = self.keys.get_mut(key_id as usize) {
            *state = pressed;
        }
    }

    fn is_sleeping(&self) -> bool {
        false
    }

    fn step(&mut self, _cpu: &mut Cpu) -> u64 {
        self.cycles_per_frame()
    }

    fn end_of_frame(&mut self, _cpu: &mut Cpu) {
        self.paint_notice();
    }

    fn peek(&self, _addr: u16) -> u8 {
        0
    }

    fn peek_u16(&self, addr: u16) -> u16 {
        u16::from_le_bytes([self.peek(addr), self.peek(addr.wrapping_add(1))])
    }

    fn lcd(&self) -> &Lcd {
        &self.lcd
    }

    fn lcd_mut(&mut self) -> &mut Lcd {
        &mut self.lcd
    }

    fn drain_audio(&mut self, _out: &mut Vec<i16>) {}

    fn save_state(&self, cpu: &Cpu) -> SaveState {
        SaveState::new(
            cpu,
            &[],
            &[],
            &crate::timer::Timer::new(),
            &crate::input::Input::new(),
            &crate::audio::Audio::new(),
            &crate::flash::Flash::new(),
            0,
        )
    }

    fn load_state(&mut self, cpu: &mut Cpu, state: &SaveState) {
        *cpu = state.cpu.clone();
        self.paint_notice();
    }

    fn save_persistent_state(&self) -> Result<Vec<u8>> {
        bincode::serialize(&PreviewPersistentState { version: 1 }).map_err(Into::into)
    }

    fn load_persistent_state(&mut self, data: &[u8]) -> Result<()> {
        let _: PreviewPersistentState = bincode::deserialize(data)?;
        self.paint_notice();
        Ok(())
    }

    fn persistent_state_identity(&self) -> u64 {
        let mut hash = crate::machine::fnv1a(0, self.model.name().as_bytes());
        hash = crate::machine::fnv1a(hash, NOTICE.as_bytes());
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview_models() -> [MachineModel; 17] {
        [
            MachineModel::Tc806,
            MachineModel::Cc100,
            MachineModel::Cc180,
            MachineModel::Cc300,
            MachineModel::Cc360,
            MachineModel::Nc360,
            MachineModel::Pc1000a,
            MachineModel::Pc110,
            MachineModel::Pc120,
            MachineModel::Pc200,
            MachineModel::Pc220,
            MachineModel::Pc260,
            MachineModel::Pc270,
            MachineModel::Pc500,
            MachineModel::Pc560,
            MachineModel::Pc700,
            MachineModel::Pc505,
        ]
    }

    #[test]
    fn boots_as_a_placeholder_and_paints_the_notice() {
        let models = preview_models();
        for model in models {
            assert!(model.is_preview());
            let mut machine = crate::machines::create_machine(model, &RomFiles::default()).unwrap();
            assert_eq!(machine.model(), model);
            let lit = machine
                .lcd()
                .framebuffer_raw()
                .iter()
                .map(|byte| byte.count_ones() as usize)
                .sum::<usize>();
            assert!(lit > 0, "LCD notice should contain lit pixels");
            assert_eq!(machine.lcd().framebuffer_raw().len(), LCD_BUFFER_SIZE);

            let mut cpu = Cpu::new();
            machine.run_frame(&mut cpu);
            assert!(machine.cycles_per_frame() > 0);
            assert_eq!(machine.frame_rate(), 30);
            let after_run = machine.lcd().framebuffer_raw().to_vec();
            assert!(after_run.iter().any(|byte| *byte != 0));

            machine.set_key(0, true);
            machine.set_key(0, false);
            machine.reset();
            assert_eq!(machine.peek(0x8000), 0);
            assert!(machine.installed_applications().unwrap().is_empty());
            assert!(machine.install_application("a.bin", b"x", None).is_err());
            assert!(!machine.is_sleeping());
            let mut audio = Vec::new();
            machine.drain_audio(&mut audio);
            assert!(audio.is_empty());
        }
    }

    #[test]
    fn preview_models_need_no_firmware_and_have_distinct_identities() {
        let models = preview_models();
        let mut identities = std::collections::HashSet::new();
        for model in models {
            let files = RomFiles::for_model(std::path::Path::new("missing"), model).unwrap();
            files.validate_for_model(model).unwrap();
            let machine = PreviewMachine::new(model).unwrap();
            assert!(
                identities.insert(machine.persistent_state_identity()),
                "{} must not share a persistent state identity",
                model.name()
            );
        }
    }
}
