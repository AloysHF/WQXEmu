# WQXEmu — Wenquxing Emulator

<p align="center">
  <img src="res/logo-banner.png" alt="WQXEmu" width="600">
</p>

<p align="center">
  <a href="https://AloysHF.github.io/WQXEmu/"><img src="https://img.shields.io/badge/Website-WQXEmu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/WQXEmu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/WQXEmu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/wqxemu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fwqxemu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/WQXEmu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/WQXEmu" alt="Release"></a>
  <a href="https://github.com/AloysHF/WQXEmu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/WQXEmu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_WQXEmu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_WQXEmu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3%2B-blue.svg" alt="License: GPLv3 or later"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

A Wenquxing (文曲星) electronic dictionary emulator written in Rust, using Low-Level Emulation (LLE) to run real firmware. Supports NC1020, PC1000, CC800, CC880, NC2000, NC2600C, NC3000, TC1000, TC1000S, TC808, TC800, PC530, GP150, GP160, PC505, PC506, PC1010, PC1300 and PC2300 models, plus device-shell previews for TC806, CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700.

## Features

- **6502/W65C02 CPU emulation** — cycle-accurate instruction execution with BCD support, plus a dedicated 16-bit CPU core for TC800
- **Bank-switched memory** — full memory map with NOR/NAND flash, RAM, and IO registers
- **Multi-model architecture** — shared `Machine` trait with NC1020 / PC1000 / CC800 / CC880 / GP150 / GP160 / PC505 / PC506 / NC2000 / NC2600C / PC1010 / PC1300 / PC2300 / NC3000 / TC1000 / TC1000S / TC808 / TC800 / PC530 backends (PC1000 and CC800 boot to the main menu; NC1020/PC1000/CC800/NC2000/NC2600C/NC3000/TC1000/TC1000S/TC808/PC530/PC1010/PC1300/PC2300/PC505/PC506/GP150/GP160 support standby/wake; PC1010 uses the NC2000 backend and boots to the main menu with its keypad and built-in hotkeys). Sixteen further models (TC806, CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700) only boot a placeholder device shell whose LCD reports that the model is not supported yet
- **LCD display** — 160×80 pixel display with model-correct framebuffer placement, 4 grayscale levels and ghosting on the classic models, and 16 grayscale levels on TC800
- **Keyboard and controller input** — complete QWERTY keyboard matrix emulation and shared RetroPad bindings in the standalone app and RetroArch
- **Device skins and virtual keypad** — the standalone app and RetroArch share the code-drawn device with a live LCD, interactive keys, and pressed-key highlights. See [virtual keypad controls](docs/Standalone-Emulator.md#keyboard-controls) for PC506 click targets.
- **Audio system** — SPDS104A DSP emulation with tone generation
- **Timer system** — multiple timer sources with interrupt generation
- **Persistent sessions** — optional compressed state files resume any supported model without modifying source dumps
- **RetroArch integration** — libretro core for use with RetroArch frontend
- **Browser play** — EmulatorJS/WebAssembly core that runs from a firmware ZIP without installing anything
- **Cross-platform** — Windows, macOS, Linux, Android, iOS, webOS, and the browser

## Usage

### Standalone Mode

Download the latest binary from the [Releases](https://github.com/AloysHF/WQXEmu/releases) page and run:

```bash
wqx-emu --model nc1020 --system-dir tmp/system
```

The standalone app and RetroArch both draw the device with the shared code
skin. `--lcd-only` shows only the screen at `--scale`; `--shell-only` shows a
blank-glass shell without firmware or emulation for any model (add
`--screenshot out.png` to export that shell to a PNG file). A connected
gamepad uses the same default RetroPad controls as RetroArch, including **L3**
to switch between the whole device and the screen alone.

Firmware lives below the system directory in a fixed, case-sensitive layout.
`--model` selects the folder read by the emulator:

```
tmp/system/
└── wqxemu/
    └── nc1020/
        ├── obj_lu.bin    # system ROM
        └── nc1020.fls    # NOR Flash
```

| Model | Files below `wqxemu/<model>/` |
|-------|-------------------------------|
| NC1020 | `obj_lu.bin` + `nc1020.fls` |
| PC1000 | `pc1000.rom` + `pc1000.nor` |
| CC800 | `obj.bin` + `cc800.fls` |
| CC880 | `obj_lu.bin` + `cc880.fls` |
| NC2000 | `nc2000.nor` + `nc2000.nand` + `nc2000.nand0` |
| NC2600C | `nc2600c.nor` + `nc2600c.nand` (+ optional `nc2600c.nand0`) |
| NC3000 | `nc3000.nor` + `nc3000.nand` (+ optional `nc3000.nand0`) |
| TC1000 | `tc1000.nor` + `tc1000.nand` (+ optional `tc1000.nand0`) |
| TC1000S | `obj.bin` + `nd.bin` or `tc1000s.nor` + `tc1000s.nand` (+ optional `tc1000s.nand0`) |
| TC808 | `tc808.nor` + `tc808.nand` (+ optional `tc808.nand0`) or desktop `obj.bin` + `nd.bin` |
| PC530 | `obj` or `sys_obj.dat` (5 MiB) |
| TC800 | `tc800.nor` + `tc800.nand` (+ optional `tc800.page12`) |
| GP150 | `obj` |
| GP160 | `obj` |
| PC505, PC506 | `obj` |
| PC1010 | `obj.bin` + `nd.bin` + `nd.fls` |
| PC1300 | `obj.bin` + `nd.bin` |
| PC2300 | `obj.bin` + `nd.bin` |
| TC806 | No firmware required; boots the device-shell preview and shows a not-supported notice on the LCD |
| CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700 | No firmware required; same device-shell preview as TC806 |

The folder name must match `--model` exactly, and the file names are matched
byte-for-byte. Existing dumps keep their original names; only the folder
layout has to be reorganized.

If your NC1020 firmware includes 黄金英雄坛说, press the Network hotkey
(`F11` on a host keyboard), then confirm 应用程序 and select 黄金英雄坛说.

If your NC2000 firmware lists `mario` under Network (`F11`), select it with
`Enter`. Press `F4` on the title screen to start and `Q` to quit. See the
[NC2000 game controls](docs/Keyboard-Controls.md#nc2000-game-controls) for
movement and jumping.

Pass a compatible application to `wqx-emu` to install it in the emulated
device's flash. The importer accepts native BIN, tokenized GVBASIC BAS on
NC1020, and single-file LAV replacements on NC3000. Use `--state-file` to
keep installed applications between runs. Open them through the device menu.
See the [Application Import](docs/Flash-Import.md) guide.

See the [Standalone Emulator](docs/Standalone-Emulator.md) guide for installation, keyboard controls, headless mode, screenshots, and all command-line options.

### RetroArch Mode

Install the core, place each model's firmware under RetroArch's
`system/wqxemu/<model>/` directory using the same file names, select the
machine in **Core Options**, and use **Start Core** to open the device.
Use **Load Content** with a compatible native BIN or NC1020 BAS to install
it in a separate device session. Place the required firmware in the system
directory.

Click or tap the device keys in the default full device shell. Use **Quick
Menu → Core Options → Device Shell (Full Keyboard)** (set it to `disabled`) or
press **L3** to switch to the LCD-only view.

See the [RetroArch Core](docs/RetroArch-Core.md) guide for installation, supported platforms, RetroPad mapping, and features.

### Browser Mode (EmulatorJS)

Open <https://AloysHF.github.io/WQXEmu/play.html> and select a firmware ZIP.
The page runs the WebAssembly core locally; nothing is uploaded and no firmware
is hosted on the site.

The ZIP carries the dumps of exactly one model inside its model folder:

```
nc1020.zip
  wqxemu/
    nc1020/
      obj_lu.bin
      nc1020.fls
```

EmulatorJS extracts the archive at the root of the wasm filesystem, so the
`wqxemu/<model>/` path in the ZIP becomes the system directory layout. An
archive with zero or several model folders is rejected instead of guessed.
Self-hosting instructions and the full archive rules are in the
[EmulatorJS Core](docs/EmulatorJS-Core.md) guide.

## Building

Requires [Rust](https://www.rust-lang.org/tools/install) (stable).

### Standalone Mode

Linux builds of the standalone app require `pkg-config` and the libudev
development package (`libudev-dev` on Debian and Ubuntu).

```bash
cargo build -p wqxemu --release
cargo run -p wqxemu --release -- --model nc1020 --system-dir system
```

The binary is produced at `target/release/wqx-emu` (or `wqx-emu.exe` on Windows).

### Libretro Core (for RetroArch)

```bash
cargo build -p wqxemu-libretro --release
```

The compiled core (`wqxemu.dll` / `libwqxemu.so` / `libwqxemu.dylib`) can be loaded in RetroArch. Rename to `wqxemu_libretro.<ext>` if your RetroArch setup expects that name.

For Android cross-compilation, see [Android Libretro Core](docs/Android-Libretro-Core.md).
For iOS, see [iOS Libretro Core](docs/iOS-Libretro-Core.md).

### EmulatorJS Core (for the browser)

```bash
cargo +nightly build -p wqxemu-libretro \
  --target wasm32-unknown-emscripten --profile wasm-release \
  -Zbuild-std=std,panic_abort
scripts/build-emulatorjs-core.sh
```

The script needs an activated emsdk (`emmake`), `p7zip`, and `zip`; it writes
`out/wqxemu-emulatorjs.zip`, which contains the `wqxemu-wasm.data` and
`wqxemu-legacy-wasm.data` bundles. See the
[EmulatorJS Core](docs/EmulatorJS-Core.md) guide for the runtime layout and
site setup.

## Testing

Run the unit tests:

```bash
cargo test --workspace
```

There is also a smoke test that loads every available game, runs it for a number of frames, and checks that the emulator neither panics nor produces a blank frame. It needs the (non-distributed) game assets, so it is `#[ignore]`d by default and only runs on demand:

```bash
# Uses <repo>/tmp/games by default, or set WQX_GAME_DIR
cargo test -p wqxemu-core --test smoke -- --ignored --nocapture
```

## Architecture

```
crates/
├── wqxemu-core/               # Platform-independent emulator engine (library)
│   └── src/
│       ├── lib.rs             # Crate root
│       ├── emulator.rs        # Main emulator orchestrator
│       ├── cpu.rs             # 6502/W65C02 CPU emulation
│       ├── memory.rs          # Memory bus with bank switching
│       ├── lcd.rs             # LCD framebuffer (160×80, 4 grayscale)
│       ├── input.rs           # Keyboard input handling
│       ├── audio.rs           # Audio tone generation
│       ├── timer.rs           # Timer system with interrupts
│       ├── flash.rs           # NOR/NAND flash controller
│       ├── io.rs              # IO register handling
│       ├── save.rs            # Save state serialization
│       └── machines/          # Per-model implementations
│           ├── nc1020.rs      # NC1020 model
│           ├── pc1000.rs      # PC1000 model
│           ├── cc800.rs       # CC800 / CC880 / PC530 / PC505 / PC506 / GP150 / GP160
│           ├── nc2000.rs      # NC2000 / NC2600C / PC1010 / PC1300 / PC2300 models
│           ├── nc3000.rs      # NC3000 / TC1000 / TC1000S / TC808 models
│           ├── tc800.rs       # TC800 model (16-bit CPU)
│           └── preview.rs     # Shared placeholder for the 16 device-shell preview models (TC806, CC100 … PC700)
├── wqxemu/                    # Standalone binary (→ wqx-emu)
│   └── src/
│       └── main.rs            # Window loop and CLI frontend
├── wqxemu-ui/                 # Shared device skin, LCD composition, and keypad
└── wqxemu-libretro/           # libretro cdylib/staticlib (→ wqxemu.{dll,so,dylib},
                               #   or the EmulatorJS wasm staticlib)
    └── src/
        └── lib.rs             # libretro API implementation
```

For detailed architecture information, see [ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Compatibility

| Model | Status | Screenshot | Notes |
|-------|--------|------------|-------|
| NC1020 | ✅ Working | <img src="res/NC1020.png" width="120"> | Boots to menu, keyboard/NOR and standby/wake work |
| PC1000 | ✅ Working | <img src="res/PC1000.png" width="120"> | Boots to menu, keyboard/NOR and standby/wake work |
| CC880 | ⚠️ Partial | <img src="res/CC880.png" width="120"> | Desktop ROM and 1 MiB flash tested through calendar, English dictionary lookup and standby/wake. Application import unavailable. |
| CC800 | ✅ Working | <img src="res/CC800.png" width="120"> | Boots to menu, keyboard/NOR and standby/wake work |
| NC2000 | ✅ Working | <img src="res/NC2000.png" width="120"> | Boots to the clock, navigates the application list and supports standby/wake |
| NC2600C | ✅ Working | <img src="res/NC2600C.png" width="120"> | Boots to menu, application list navigation and standby/wake work |
| NC3000 | ✅ Working | <img src="res/NC3000.png" width="120"> | Boots to clock screen, standby/wake works |
| TC1000 | ✅ Working | <img src="res/TC1000.png" width="120"> | Boots to menu after first-boot storage preparation and standby/wake |
| TC1000S | ✅ Working | <img src="res/TC1000S.png" width="120"> | Desktop firmware boots to the menu after N and power wake. Right selects the next dictionary. Hardware dump unverified. |
| TC808 | ⚠️ Partial | <img src="res/TC808.png" width="120"> | Desktop images tested through first boot, menu navigation, English–Chinese dictionary lookup and standby/wake. The original desktop pair also supports read-only factory app listing. Hardware dumps unverified. |
| TC800 | ✅ Working | <img src="res/TC800.png" width="120"> | Boots to menu, 16-level grayscale LCD and keyboard work |
| TC806 | 🚧 Preview | <img src="res/TC806.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| CC100 | 🚧 Preview | <img src="res/CC100.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| CC180 | 🚧 Preview | <img src="res/CC180.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| CC300 | 🚧 Preview | <img src="res/CC300.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| CC360 | 🚧 Preview | <img src="res/CC360.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| NC360 | 🚧 Preview | <img src="res/NC360.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC1000A | 🚧 Preview | <img src="res/PC1000A.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC110 | 🚧 Preview | <img src="res/PC110.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC120 | 🚧 Preview | <img src="res/PC120.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC200 | 🚧 Preview | <img src="res/PC200.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC220 | 🚧 Preview | <img src="res/PC220.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC260 | 🚧 Preview | <img src="res/PC260.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC270 | 🚧 Preview | <img src="res/PC270.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC500 | 🚧 Preview | <img src="res/PC500.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC530 | ✅ Working | <img src="res/PC530.png" width="120"> | Calendar, dictionary lookup, keyboard and power wake work |
| PC560 | 🚧 Preview | <img src="res/PC560.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| PC700 | 🚧 Preview | <img src="res/PC700.png" width="120"> | Device shell and keyboard preview only; the LCD shows a not-supported notice and native emulation is not available yet |
| GP150 | ⚠️ Partial | <img src="res/GP150.png" width="120"> | Boots to the icon menu. Navigation and dictionary menus tested. No touch input or application import. |
| GP160 | ⚠️ Partial | <img src="res/GP160.png" width="120"> | Press Esc at the opening sentence to reach the menu. The 160×160 LCD is downsampled to 160×80. Navigation and dictionary menus tested. No touch input or application import. |
| PC505 | ⚠️ Partial | <img src="res/PC505.png" width="120"> | Desktop firmware tested through calendar, English dictionary lookup, calculator and standby/wake. Speech and application import unavailable. |
| PC506 | ⚠️ Partial | <img src="res/PC506.png" width="120"> | Calendar, English dictionary lookup, calculator and standby/wake tested. No application import or listing. |
| PC1010 | ⚠️ Partial | <img src="res/PC1010.png" width="120"> | Boots to the menu; keypad, built-in hotkeys and dictionary/name-card screens work; application import is not supported |
| PC1300 | ⚠️ Partial | <img src="res/PC1300.png" width="120"> | Press N to keep data and open the calendar. English dictionary input and standby/wake tested. No application import or listing. |
| PC2300 | ⚠️ Partial | <img src="res/PC2300.png" width="120"> | Press N to keep data and open the menu. English dictionary input and standby/wake tested. No application import or listing. |

| Status | Description |
|--------|-------------|
| ✅ Working | Model boots and runs correctly |
| ⚠️ Partial | Model boots but has issues |
| 🚧 Preview | Device shell is drawn and the model boots to a placeholder screen |
| ❌ Not Working | Model does not boot or crashes |

## Contributing

Contributions are welcome! Whether you're interested in fixing bugs, adding features, improving documentation, or testing game compatibility, we'd love your help. See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for details.

## Acknowledgments

- [wangyu-/NC2000](https://github.com/wangyu-/NC2000)
- [banxian/Sim800](https://github.com/banxian/Sim800)

## License

This project is licensed under the [GNU General Public License v3.0 or later](LICENSE).
