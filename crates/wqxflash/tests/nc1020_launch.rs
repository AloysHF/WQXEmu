use std::fs;
use std::path::Path;
use std::process::Command;

use wqxemu_core::{Emulator, MachineModel, RomFiles};

const MARKER_ADDRESS: u16 = 0x1fe0;
const MARKER: u8 = 0x5a;

fn frames(emulator: &mut Emulator, count: usize) {
    for _ in 0..count {
        emulator.run_frame();
    }
}

fn tap(emulator: &mut Emulator, key: u8) {
    emulator.set_key(key, true);
    frames(emulator, 3);
    emulator.set_key(key, false);
    frames(emulator, 27);
}

#[test]
fn imported_program_runs_from_the_nc1020_application_menu() {
    let Ok(system_dir) = std::env::var("WQX_ROM_DIR") else {
        return;
    };
    let source = Path::new(&system_dir);
    let model = MachineModel::Nc1020;
    let files = RomFiles::for_model(source, model).unwrap();
    let original = fs::read(files.nor.unwrap()).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let system = dir.path().join("system");
    let firmware = system.join("wqxemu/nc1020");
    fs::create_dir_all(&firmware).unwrap();
    fs::copy(files.rom.unwrap(), firmware.join("obj_lu.bin")).unwrap();

    // Jump to a short program at $2010, write a RAM marker, then spin.
    let program = [
        0xaa, 0xa5, 0x5a, 24, 0, 0, 0x20, 0x4c, 0x10, 0x20, 0x70, 0x03, 0x10, 0x03, 0xff, 0xff,
        0xa9, MARKER, 0x8d, 0xe0, 0x1f, 0x4c, 0x15, 0x20,
    ];
    let input = dir.path().join("IMPORT.BIN");
    fs::write(&input, program).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_wqxflash"))
        .args(["--model", "nc1020", "--system-dir"])
        .arg(source)
        .arg("inject")
        .arg(input)
        .arg("--out")
        .arg(firmware.join("nc1020.fls"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let source_files = RomFiles::for_model(source, model).unwrap();
    assert_eq!(fs::read(source_files.nor.unwrap()).unwrap(), original);

    for _ in 0..2 {
        let imported = RomFiles::for_model(&system, model).unwrap();
        let mut emulator = Emulator::new(model, &imported).unwrap();
        emulator.reset();
        frames(&mut emulator, 120);
        assert_ne!(emulator.peek(MARKER_ADDRESS), MARKER);
        tap(&mut emulator, 0x0e);
        tap(&mut emulator, 0x1d);
        tap(&mut emulator, 0x1b);
        tap(&mut emulator, 0x1d);
        assert_eq!(emulator.peek(MARKER_ADDRESS), MARKER);
    }
}
