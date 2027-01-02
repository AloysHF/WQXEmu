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
    ├── cc880/
    │   ├── obj_lu.bin
    │   └── cc880.fls
    ├── cc800/
    │   ├── obj.bin
    │   └── cc800.fls
    ├── nc2000/
    │   ├── nc2000.nor
    │   ├── nc2000.nand
    │   └── nc2000.nand0
    ├── nc2600c/
    │   ├── nc2600c.nor
    │   ├── nc2600c.nand
    │   └── nc2600c.nand0    # optional
    ├── nc3000/
    │   ├── nc3000.nor
    │   ├── nc3000.nand
    │   └── nc3000.nand0    # optional
    ├── tc1000/
    │   ├── tc1000.nor
    │   ├── tc1000.nand
    │   └── tc1000.nand0    # optional
    ├── tc1000s/
    │   ├── tc1000s.nor
    │   ├── tc1000s.nand
    │   └── tc1000s.nand0    # optional
    ├── tc808/
    │   ├── tc808.nor      # or obj.bin + nd.bin instead of the hardware set
    │   ├── tc808.nand
    │   └── tc808.nand0    # optional
    ├── pc530/obj             # or sys_obj.dat
    ├── tc800/
    │   ├── tc800.nor
    │   ├── tc800.nand
    │   └── tc800.page12    # optional
    ├── gp150/obj
    ├── gp160/obj
    ├── pc505/obj
    ├── pc506/obj
    ├── pc1010/
    │   ├── obj.bin
    │   ├── nd.bin
    │   └── nd.fls
    ├── pc1300/
    │   ├── obj.bin
    │   └── nd.bin
    ├── pc2300/
    │   ├── obj.bin
    │   └── nd.bin
    └── tc806/              # shell preview only; no files required
                            # (the other 16 preview models work the same way)
```

| Model | Required files | Optional files |
|-------|----------------|----------------|
| NC1020 | `obj_lu.bin`, `nc1020.fls` | — |
| PC1000 | `pc1000.rom`, `pc1000.nor` | — |
| CC800 | `obj.bin`, `cc800.fls` | — |
| CC880 | `obj_lu.bin`, `cc880.fls` | — |
| NC2000 | `nc2000.nor`, `nc2000.nand`, `nc2000.nand0` | — |
| NC2600C | `nc2600c.nor`, `nc2600c.nand` | `nc2600c.nand0` |
| NC3000 | `nc3000.nor`, `nc3000.nand` | `nc3000.nand0` |
| TC1000 | `tc1000.nor`, `tc1000.nand` | `tc1000.nand0` |
| TC1000S | `obj.bin` + `nd.bin` or `tc1000s.nor`, `tc1000s.nand` | `tc1000s.nand0` |
| TC808 | `tc808.nor`, `tc808.nand` or desktop `obj.bin`, `nd.bin` | `tc808.nand0` |
| PC530 | `obj` or `sys_obj.dat` (5 MiB) | — |
| TC800 | `tc800.nor`, `tc800.nand` | `tc800.page12` |
| GP150 | `obj` | — |
| GP160 | `obj` | — |
| PC505, PC506 | `obj` | — |
| PC1010 | `obj.bin`, `nd.bin`, `nd.fls` | — |
| PC1300 | `obj.bin` + `nd.bin` | — |
| PC2300 | `obj.bin` + `nd.bin` | — |
| TC806 | none (shell preview only) | — |
| CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700 | none (shell preview only) | — |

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
  - One of `nc1020`, `pc1000`, `cc800`, `cc880`, `nc2000`, `nc2600c`, `nc3000`, `tc1000`, `tc1000s`, `tc808`, `tc800`, `pc530`, `tc806`, `cc100`, `cc180`, `cc300`, `cc360`, `nc360`, `pc1000a`, `pc110`, `pc120`, `pc200`, `pc220`, `pc260`, `pc270`, `pc500`, `pc560`, `pc700`, `gp150`, `gp160`, `pc505`, `pc506`, `pc1010`, `pc1300`, `pc2300`
  - Selects `<system-dir>/wqxemu/<MODEL>/`
- `--system-dir <DIR>` — Root that contains the `wqxemu/` folder (default: `system`)

### Application Import

- `APP` installs a compatible BIN, NC1020 tokenized BAS, or NC3000/TC1000-family LAV before booting. TC800 and PC530 application installation is not supported.
- `--name <NAME>` sets the device filename.
- `--list-apps` lists the applications stored in the selected device session.
- `--replace <NAME>` replaces the exact installed filename. NC2000, NC2600C, NC3000 and TC1000-family models require this option.
- `--state-file <PATH>` keeps installed applications and other device data across launches.

### Display Options

- `-s, --scale <N>` — Integer scale factor for the window, screenshots and `--lcd-only` output (default: 4)
- `--lcd-only` — Show only the screen at `--scale`: the LCD panel, or the “该机型尚未支持” notice drawn as the screen for preview models. Mutually exclusive with `--shell-only`.
- `--shell-only` — Show only the device shell with a blank screen; skips firmware and emulation for every model. Mutually exclusive with `--lcd-only`.
- `-S, --screenshot <PATH>` — Run `--screenshot-frames` frames, save a PNG screenshot and exit
- `--screenshot-frames <N>` — Frames to run before the screenshot (default: 30)

By default the window shows the whole device: the live LCD on firmware models,
or the “该机型尚未支持” notice on preview models. `--lcd-only` shows only the
screen, and `--shell-only` shows a blank-glass shell for any model without
loading firmware. Press **L3** on a gamepad to toggle between the whole device
and the screen alone (disabled in `--shell-only`). `--screenshot` saves what
the window shows at `--scale`: the whole device by default or with
`--shell-only`, or just the screen with `--lcd-only`. Emulation-only options
(`--state-file`, `--screenshot-frames`) are ignored in `--shell-only`.

For example, export a blank shell PNG for a model without loading firmware:

```bash
wqx-emu --model nc1020 --shell-only --screenshot nc1020.png
wqx-emu --model pc505 --shell-only --scale 10 --screenshot pc505.png
```

The standalone app and the native libretro core use the same code skin, so a
device window has the same LCD rectangle and clickable key geometry in both
frontends. The code skin redraws the shell, controls, labels, speaker, and
keyboard with model-specific colors and raster primitives.

To compare a shell with its reference photo, capture a `--shell-only` PNG at a
scale that gives a device box at least 1200 pixels high and run the comparison
script. The script needs Pillow and NumPy. Run these commands from the
repository root with the output directories already created.

```bash
wqx-emu --model pc505 --shell-only --scale 10 --screenshot tmp/work/render/PC505.png
python scripts/gen-shell-compare.py --render-dir tmp/work/render --out-dir tmp/work/shell-compare PC505
```

`--shell-only` skips firmware and emulation, so it works for every model even
when firmware dumps are unavailable. Repeat the capture for each model to fill
`--render-dir`, then omit the model ids to build a sheet for every render that
matches a reference photo in `res/`. Scale 10 gives a device box about 1400
pixels high on portrait models; the landscape CC100 and PC110 need a larger
scale (scale 18 gives about 1270 and 1305 pixels).

The reference photos in `res/` are the comparison frame: each PNG is cropped
tight to the device silhouette, with a binary alpha channel (shadow removed),
and sits in its natural orientation. The code skin declares the same silhouette
as a device rectangle (`code_skin::device_rect`); a unit test keeps every
declared device box within 1.5% of its reference photo's aspect ratio and
anchored to the drawn shell, so normalising a render to the device box maps
device to device without stretching.

The sheet header and terminal report the same mean absolute error (MAE) over a
device-normalised canvas 1200 pixels high whose width follows the reference
box's aspect ratio. The reference is cropped to its alpha bounding box and
fills the canvas; the render is cropped to its non-background bounding box and
contained, never stretched, inside the canvas. Changing `--height` only
resizes the displayed panels and never changes the score. The render must give
a device box at least 1200 pixels high so the score never comes from upsampled
pixels. A shell is accepted at an MAE below 17 with a visual match; see
[Device Shells](Device-Shells.md) for the full guide to adding a model,
reference photo requirements and skin drawing conventions.

### State Management

- `--state-file <PATH>` — Path to save/load a compressed session state
  - Creates a gzip-compressed session state file
  - Restores the state on subsequent runs

### Help

- `-h, --help` — Print help information
- `-V, --version` — Print version information

### TC808 desktop firmware

Use the matching `obj.bin` and `nd.bin` pair in `wqxemu/tc808/`. Press N
when prompted to keep the existing data. To list the factory BIN entries,
run `wqx-emu --model tc808 --system-dir system --list-apps` against the
original pair without a saved state. This reads the factory index only
when the NOR journal is blank. Replacing factory entries is unsupported.

## Keyboard Controls

PC505 uses F5 for the English dictionary, F7 for the calculator and F12
for standby/wake. Type a word and press Enter to open its definition.
Speech, auxiliary lid buttons and application import are not supported.


The standalone frontend shares the default code-drawn device and physical
keyboard mapping with RetroArch. Click the pictured keys to use the virtual
keypad. On PC506, click the bottom-left ON/OFF key for power. The SHIFT
label above the 中英数 key and the key face are separate click targets for
Shift and input mode. On PC1000A the MR key is part of the preview layout.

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

# CC880 desktop pair, with the dedicated CC880 shell
wqx-emu --model cc880 --system-dir system

# NC2000 with NOR, NAND, and NAND0
wqx-emu --model nc2000 --system-dir system

# NC2600C with NOR and NAND (NAND0 optional)
wqx-emu --model nc2600c --system-dir system

# NC3000 with NOR and NAND (NAND0 optional)
wqx-emu --model nc3000 --system-dir system

# TC1000 with NOR and NAND (NAND0 optional)
wqx-emu --model tc1000 --system-dir system

# TC800 with NOR, NAND, and Page12 (Page12 optional)
wqx-emu --model tc800 --system-dir system

# TC806 device-shell preview (no firmware required)
wqx-emu --model tc806 --system-dir system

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
3. **"unknown model '...'"** — Use one of `nc1020`, `pc1000`, `cc800`, `cc880`,
   `nc2000`, `nc2600c`, `nc3000`, `tc1000`, `tc1000s`, `tc808`, `tc800`, `pc530`,
   `gp150`, `gp160`, `pc505`, `pc506`, `pc1010`, `pc1300`, `pc2300`,
   or one of the 16 device-shell previews (`tc806`, `cc100`, `cc180`, `cc300`,
   `cc360`, `nc360`, `pc1000a`, `pc110`, `pc120`, `pc200`, `pc220`, `pc260`,
   `pc270`, `pc500`, `pc560`, `pc700`).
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
