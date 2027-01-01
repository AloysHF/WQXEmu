# Standalone Emulator

This guide covers the standalone WQXEmu desktop application: firmware layout,
command-line options, keyboard and gamepad controls, screenshots, and persistent sessions.

## Installation

### Download Pre-built Binaries

Download the latest release from the [Releases](https://github.com/AloysHF/WQXEmu/releases) page. Binaries are available for:

- Windows (x86_64)
- macOS (x86_64, aarch64)
- Linux (x86_64)

### Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (stable). On Linux,
install `pkg-config` and the libudev development package (`libudev-dev` on
Debian and Ubuntu) for Gilrs gamepad support.

```bash
cargo build -p wqxemu --release
```

The binary will be at `target/release/wqx-emu` (or `wqx-emu.exe` on Windows).

## GUI launcher

Starting `wqx-emu` with **no arguments** opens a launcher window instead of
printing a CLI error. It lets you pick the model, the firmware directory and
an optional application file, validates the selected model's firmware before
starting, and spawns the same executable with explicit CLI arguments. Dropping
an application file sets the application field; dropping a folder sets the
firmware directory.

The firmware directory is required and uses the same fixed layout as the CLI:
`<system-dir>/wqxemu/<model>/`, with the model selected from the five
supported models (`nc1020`, `pc1000`, `cc800`, `nc2000`, `nc3000`; default
`nc1020`). The launcher checks the folder with the emulator core and reports
the missing directory or files before launch: `nc1020` needs `obj_lu.bin` and
`nc1020.fls`, `pc1000` needs `pc1000.rom` and `pc1000.nor`, `cc800` needs
`obj.bin` and `cc800.fls`, `nc2000` needs `nc2000.nor`, `nc2000.nand` and
`nc2000.nand0`, and `nc3000` needs `nc3000.nor` and `nc3000.nand`
(`nc3000.nand0` optional).

The application file is optional. With the default normal launch the selected
application (if any) is installed and the device boots; leaving it empty boots
the firmware alone. A firmware-only launch boots the selected model's firmware
and ignores any selected application. The launcher shows the equivalent
command line (`wqx-emu.exe …`) live as you edit the form, with a copy button
for pasting into a terminal.

An optional extra-arguments field appends additional CLI flags (for example
`--scale 2` or `--state-file session.wqxs`) to both the preview and the
launched process. The `添加参数` list is generated from the real `wqx-emu` CLI
definition, so every available option is listed with its Chinese description,
value placeholder and default; clicking an entry inserts it. Typing `--` shows
matching completions, and the field checks the input live: unknown options,
missing values, values already set by the form (`--model`, `--system-dir`),
duplicates and stray positional arguments are reported and block launching
until fixed. `--screenshot-frames` is grouped with the batch/screenshot
options because it only takes effect together with `--screenshot`.

Passing **any** argument — including `--help`, `--version`, an application
path, or a headless flag — bypasses the launcher and keeps the command-line
behaviour described below. The launcher remembers the last model, firmware
directory and recent applications in the platform config directory
(`%APPDATA%\wqxemu` on Windows, `~/Library/Application Support/wqxemu` on
macOS, `$XDG_CONFIG_HOME/wqxemu` or `~/.config/wqxemu` on Linux). Child
output goes to `%TEMP%\wqxemu-last-launch.log` and its tail is shown if the
emulator exits with an error. When started by double-click on Windows, the
short-lived console window is hidden; a terminal you opened yourself stays
open.

The launcher UI lives in the shared [`emu-shell`](https://github.com/AloysHF/emu-shell)
crate so future emulator projects can reuse the same shell instead of copying
the window code.

## Firmware Layout

Every frontend reads the same fixed, case-sensitive layout below the system
directory. `--model` (default `nc1020`) selects the folder that is read:

```
<system-dir>/
└── wqxemu/
    ├── nc1020/
    │   ├── obj_lu.bin
    │   └── nc1020.fls
    ├── pc1000/
    │   ├── pc1000.rom
    │   └── pc1000.nor
    ├── cc800/
    │   ├── obj.bin
    │   └── cc800.fls
    ├── nc2000/
    │   ├── nc2000.nor
    │   ├── nc2000.nand
    │   └── nc2000.nand0
    └── nc3000/
        ├── nc3000.nor
        ├── nc3000.nand
        └── nc3000.nand0    # optional
```

| Model | Required files | Optional files |
|-------|----------------|----------------|
| NC1020 | `obj_lu.bin`, `nc1020.fls` | — |
| PC1000 | `pc1000.rom`, `pc1000.nor` | — |
| CC800 | `obj.bin`, `cc800.fls` | — |
| NC2000 | `nc2000.nor`, `nc2000.nand`, `nc2000.nand0` | — |
| NC3000 | `nc3000.nor`, `nc3000.nand` | `nc3000.nand0` |

The folder names and file names are compared byte-for-byte. `WQXEmu/`,
`NC1020/` or `OBJ_LU.BIN` are not recognized; only `wqxemu/`, `nc1020/`
and `obj_lu.bin` are. Other files in the folder are ignored.

## Quick Start

```bash
wqx-emu --model nc1020 --system-dir system
```

The device shell is drawn by the shared code skin.

## Command-Line Options

To install a native application before starting the emulator, see
[Flash Import](Flash-Import.md).

### Usage

```bash
wqx-emu [OPTIONS] [APP]
```

### Model and Firmware

- `--model <MODEL>` — Model to emulate (default: `nc1020`)
  - One of `nc1020`, `pc1000`, `cc800`, `nc2000`, `nc3000`
  - Selects `<system-dir>/wqxemu/<MODEL>/`
- `--system-dir <DIR>` — Root that contains the `wqxemu/` folder (default: `system`)

### Application Import

- `APP` installs a compatible BIN, NC1020 tokenized BAS, or NC3000 LAV before booting.
- `--name <NAME>` sets the device filename.
- `--list-apps` lists the applications stored in the selected device session.
- `--replace <NAME>` replaces the exact installed filename. NC2000 and NC3000 require this option.
- `--state-file <PATH>` keeps installed applications and other device data across launches.

### Display Options

- `-s, --scale <N>` — Window scale factor (default: 4)
- `--lcd-only` — Start with the LCD at the selected scale
- `--dump-skin <PATH>` — Export the device skin bitmap to a PNG file and exit
  - Honors `--model` and `--scale`; useful for previewing or documenting the skin
- `-S, --screenshot <PATH>` — Run some frames, save a PNG screenshot and exit
- `--screenshot-frames <N>` — Frames to run before the screenshot (default: 30)

For example, export the NC1020 device bitmap at the default scale:

```bash
wqx-emu --model nc1020 --system-dir system --dump-skin nc1020.png
```

The standalone app and the native libretro core use the same code skin, so a
device window has the same LCD rectangle and clickable key geometry in both
frontends. The code skin redraws the shell, controls, labels, speaker, and
keyboard with model-specific colors and raster primitives.

### State Management

- `--state-file <PATH>` — Path to save/load a compressed session state
  - Creates a gzip-compressed session state file
  - Restores the state on subsequent runs

### Help

- `-h, --help` — Print help information
- `-V, --version` — Print version information

## Keyboard Controls

The standalone frontend shares the default code-drawn device and physical
keyboard mapping with RetroArch. Click the pictured keys to use the virtual
keypad.

See [Physical Keyboard Controls](Keyboard-Controls.md) for the complete common
and model-specific mapping.

Escape operates the Wenquxing Escape/Back key. Close the window or use the
operating system's standard close shortcut to exit the emulator.

## Gamepad Controls

The standalone app uses the first connected gamepad recognized by Gilrs while
the emulator window has focus. Controllers can be connected during play.
The button positions use the same [RetroPad defaults](RetroArch-Core.md#retropad-button-mapping)
as RetroArch. The right face button confirms, the bottom face button goes
back, and pressing the left stick (**L3**) switches between the device and the
LCD. Gamepad, physical keyboard, and on-screen keypad input can be combined.

## Screenshots

```bash
wqx-emu --model nc1020 --screenshot nc1020.png --screenshot-frames 300
```

The emulator runs without opening a window, saves the LCD frame to the PNG
path and exits. `--screenshot-frames` controls how long the firmware runs
before the capture.

## Persistent Sessions

The `--state-file` option enables persistent sessions that save and restore emulator state.

### First Run

```bash
wqx-emu --model nc2000 --system-dir system --state-file nc2000.wqxs
```

On exit, the emulator saves a compressed session state to `nc2000.wqxs`.

### Subsequent Runs

```bash
wqx-emu --model nc2000 --system-dir system --state-file nc2000.wqxs
```

The emulator restores the saved state.

### Important Notes

- Use a separate state file for each machine and firmware configuration
- States from another model are rejected
- ROM, NOR, NAND, and NAND0 source dumps remain read-only and are never overwritten
- The state file must not point at one of the source dumps

## Examples

```bash
# NC1020 with ROM and NOR
wqx-emu --model nc1020 --system-dir system

# PC1000 with ROM and NOR
wqx-emu --model pc1000 --system-dir system

# CC800 with ROM and NOR
wqx-emu --model cc800 --system-dir system

# NC2000 with NOR, NAND, and NAND0
wqx-emu --model nc2000 --system-dir system

# NC3000 with NOR and NAND (NAND0 optional)
wqx-emu --model nc3000 --system-dir system

# 2x scale device window
wqx-emu --model nc1020 --system-dir system --scale 2

# Persistent session
wqx-emu --model nc2000 --system-dir system --state-file nc2000.wqxs
```

## Environment Variables

- `RUST_LOG` — Set logging level
  - `wqxemu=debug` — Enable debug logging
  - `wqxemu=trace` — Enable trace logging
  - `wqxemu=info` — Enable info logging
  - `wqxemu=warn` — Enable warning logging
  - `wqxemu=error` — Enable error logging

## Troubleshooting

1. **"Firmware directory not found: .../wqxemu/<model>"** — Check that
   `--system-dir` points at the folder that contains `wqxemu/`, and that the
   model folder name is lowercase and matches `--model`.
2. **"<model> firmware is incomplete in ..."** — The message lists every
   missing file. File names are case-sensitive; place the dumps with the
   exact names from the table above.
3. **"unknown model '...'"** — Use one of `nc1020`, `pc1000`, `cc800`,
   `nc2000`, `nc3000`.
4. **"State file mismatch"** — Use a state file created with the same model
   and firmware.

Enable debug logging to see more detail:

```bash
RUST_LOG=wqxemu=debug wqx-emu --model nc1020 --system-dir system
```

## Notes

1. **Firmware files are required** — The emulator cannot run without the
   complete set for the selected model.
2. **State files are optional** — You can run without a state file or never
   create one.
3. **Scale factor affects performance** — Higher scale factors may be slower.
