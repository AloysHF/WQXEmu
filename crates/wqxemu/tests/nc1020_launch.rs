use std::fs;
use std::path::Path;
use std::process::Command;

use wqxemu_core::save::read_persistent_state_file;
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
    let nor = files.nor.as_ref().unwrap();
    let original = fs::read(nor).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("device.wqxs");

    // Jump to a short program at $2010, write a RAM marker, then spin.
    let program = [
        0xaa, 0xa5, 0x5a, 24, 0, 0, 0x20, 0x4c, 0x10, 0x20, 0x70, 0x03, 0x10, 0x03, 0xff, 0xff,
        0xa9, MARKER, 0x8d, 0xe0, 0x1f, 0x4c, 0x15, 0x20,
    ];
    let input = dir.path().join("IMPORT.BIN");
    fs::write(&input, program).unwrap();
    let desktop = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_wqx-emu"));
        cmd.args(["--model", "nc1020", "--system-dir"])
            .arg(source)
            .arg("--state-file")
            .arg(&state);
        cmd
    };
    let output = desktop()
        .arg(input)
        .args(["--screenshot-frames", "1", "--screenshot"])
        .arg(dir.path().join("boot.png"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(nor).unwrap(), original);
    let installed = desktop().arg("--list-apps").output().unwrap();
    assert!(installed.status.success());
    assert!(String::from_utf8_lossy(&installed.stdout)
        .lines()
        .any(|name| name == "IMPORT.BIN"));

    let state = read_persistent_state_file(&state).unwrap();
    for _ in 0..2 {
        let mut emulator = Emulator::new(model, &files).unwrap();
        emulator.load_persistent_state(&state).unwrap();
        frames(&mut emulator, 120);
        assert_ne!(emulator.peek(MARKER_ADDRESS), MARKER);
        tap(&mut emulator, 0x0e);
        tap(&mut emulator, 0x1d);
        tap(&mut emulator, 0x1b);
        tap(&mut emulator, 0x1d);
        assert_eq!(emulator.peek(MARKER_ADDRESS), MARKER);
    }
}

#[test]
fn imported_gvbasic_program_prints_from_the_nc1020_application_menu() {
    let Ok(system_dir) = std::env::var("WQX_ROM_DIR") else {
        return;
    };
    let model = MachineModel::Nc1020;
    let files = RomFiles::for_model(Path::new(&system_dir), model).unwrap();
    let mut emulator = Emulator::new(model, &files).unwrap();
    // Print a heading, prompt for a name, then print a greeting after Enter.
    let program = b"\0\xd2\x19\x0a\0\x98\"IMPORT OK\"\0\xe1\x19\x14\0\x84\"NAME\";N$\0\xef\x19\x1e\0\x98\"HI \";N$\0\xf5\x19\x28\0\x80\0\0\0";
    emulator
        .install_application("CHECK.BAS", program, None)
        .unwrap();
    frames(&mut emulator, 120);
    for key in [0x0e, 0x1d, 0x1b, 0x1d] {
        tap(&mut emulator, key);
    }
    frames(&mut emulator, 60);
    let row_hash = |emu: &Emulator, y: usize| {
        emu.framebuffer_raw()[y * 20..(y + 12) * 20]
            .iter()
            .fold(2_166_136_261u32, |hash, byte| {
                (hash ^ u32::from(*byte)).wrapping_mul(16_777_619)
            })
    };
    assert_eq!(row_hash(&emulator, 0), 0x2979_4ebd, "Expected IMPORT OK");
    assert_eq!(
        row_hash(&emulator, 32),
        0x60ac_bf85,
        "Still waiting for input"
    );
    tap(&mut emulator, 0x21);
    tap(&mut emulator, 0x1d);
    frames(&mut emulator, 60);
    assert_eq!(
        row_hash(&emulator, 32),
        0xfce4_dc42,
        "Expected greeting after input"
    );
}
