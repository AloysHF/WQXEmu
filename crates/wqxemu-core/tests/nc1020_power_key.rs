//! Regression test for #41: on the NC1020, row-7 navigation keys
//! (Left/Right/Page Up) were mistaken for the power key because the
//! keypad status only checked whether any row-7 bit was set.

use std::path::Path;

use wqxemu_core::{key_ids, Emulator, MachineModel, RomFiles};

fn frames(emulator: &mut Emulator, count: usize) {
    for _ in 0..count {
        emulator.run_frame();
    }
}

fn tap(emulator: &mut Emulator, key: u8) {
    emulator.set_key(key, true);
    frames(emulator, 4);
    emulator.set_key(key, false);
    frames(emulator, 36);
}

#[test]
fn nc1020_row_seven_navigation_keys_do_not_power_off() {
    let Ok(system_dir) = std::env::var("WQX_ROM_DIR") else {
        return;
    };
    let model = MachineModel::Nc1020;
    let files = RomFiles::for_model(Path::new(&system_dir), model).unwrap();
    let mut emulator = Emulator::new(model, &files).unwrap();
    frames(&mut emulator, 200);

    for key in [key_ids::LEFT, key_ids::RIGHT, key_ids::PAGE_UP] {
        tap(&mut emulator, key);
        assert!(
            !emulator.is_sleeping(),
            "key {key:#04X} powered the device off"
        );
        assert!(
            emulator.framebuffer_raw().iter().any(|byte| *byte != 0),
            "key {key:#04X} left the display blank"
        );
    }

    tap(&mut emulator, key_ids::POWER);
    assert!(emulator.is_sleeping(), "the power key must still sleep");

    tap(&mut emulator, key_ids::F5);
    assert!(
        !emulator.is_sleeping(),
        "a hotkey must wake the device from sleep"
    );
}
