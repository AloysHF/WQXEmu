# RetroArch Core

This guide covers using WQXEmu as a libretro core with RetroArch, including installation, supported platforms, RetroPad mapping, and features.

## Installation

### Online Updater (Recommended)

1. Open RetroArch
2. Go to **Main Menu → Online Updater → Core Downloader**
3. Select **WQXEmu** from the list

### Manual Installation

1. Download the core from the [Releases](https://github.com/AloysHF/WQXEmu/releases) page
2. Copy the core file to RetroArch's `cores/` directory:
   - Windows: `wqxemu_libretro.dll`
   - Linux: `libwqxemu_libretro.so`
   - macOS: `libwqxemu_libretro.dylib`
3. Copy the info file to RetroArch's `info/` directory:
   - `wqxemu_libretro.info`

### Build from Source

```bash
cargo build -p wqxemu-libretro --release
```

The compiled core will be at:
- Windows: `target/release/wqxemu.dll`
- Linux: `target/release/libwqxemu.so`
- macOS: `target/release/libwqxemu.dylib`

Rename to `wqxemu_libretro.<ext>` before placing in RetroArch's `cores/` directory.

## Supported Platforms

- Windows (x86_64)
- Linux (x86_64)
- macOS (x86_64, aarch64)
- Android (arm64-v8a, armeabi-v7a)
- iOS (arm64)
- webOS
- Nintendo Switch 1 (libnx) and Switch 2 (libounce), see
  [Switch Libretro Core](Switch-Libretro-Core.md)
- PlayStation Vita, see
  [PS Vita Libretro Core](PSV-Libretro-Core.md)

## Starting a Machine

WQXEmu is a low-level emulator that boots original hardware firmware. The firmware
is system data, not game content, so the core starts without content and does not
accept ROM, NOR, or NAND files through **Load Content**.

1. Install the required files in RetroArch's system directory using the layout below
2. Select **Load Core → WQXEmu**
3. Select **Start Core**; the initial default is NC1020
4. To use another model, open **Quick Menu → Core Options → Machine Model** while the core is running
5. Select **Quick Menu → Close Content**, then **Start Core** again

The selected model is applied when the core starts, so changing it always requires
closing and starting the core again.

### Firmware File Requirements

Firmware lives in the fixed, case-sensitive layout below the RetroArch system
directory. File names are matched byte-for-byte; dumps with other names or a
different case are not used. Only the selected model's files are required.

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

### Firmware File Placement

```
system/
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
    │   └── nc2600c.nand0    # Optional
    ├── nc3000/
    │   ├── nc3000.nor
    │   ├── nc3000.nand
    │   └── nc3000.nand0    # Optional
    ├── tc1000/
    │   ├── tc1000.nor
    │   ├── tc1000.nand
    │   └── tc1000.nand0    # Optional
    ├── tc1000s/
    │   ├── tc1000s.nor
    │   ├── tc1000s.nand
    │   └── tc1000s.nand0    # Optional
    ├── tc808/
    │   ├── tc808.nor
    │   ├── tc808.nand
    │   └── tc808.nand0    # Optional
    ├── pc530/obj             # or sys_obj.dat
    ├── tc800/
    │   ├── tc800.nor
    │   ├── tc800.nand
    │   └── tc800.page12    # Optional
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
    └── tc806/              # Shell preview only; no files required
                            # (the other 16 preview models work the same way)
```

RetroArch's core information page lists the firmware for all supported models. Those
entries are conditional: a complete set is required only for the model selected in
Core Options. The core validates the selected set at startup and reports every
missing file.

## Importing Applications

Select a compatible model and use **Load Content** to open a native BIN or an
NC1020 tokenized GVBASIC BAS.
NC1020, PC1000 and CC800 can import it when a visible free slot is available.
Open the new application from the firmware menu. The core saves this device
session under the frontend's save directory, separately from **Start Core**
and other applications. For replacements and NAND models, use the standalone
import options in the [Application Import](Flash-Import.md) guide.

## Virtual Keypad

The default `enabled` device shell shows the same code-drawn device and live
LCD as the standalone app. Click or tap the keys to use the whole keypad,
including letters, number keys, and model-specific hotkeys. Keys highlight
while held. You can use the keypad alongside the physical keyboard and RetroPad.

On a phone, use portrait orientation for larger keys. If the RetroArch gamepad
overlay covers the device, turn it off under **Quick Menu → On-Screen Overlay**.

Set **Quick Menu → Core Options → Device Shell (Full Keyboard)** to `disabled`
for the 160×80 LCD view with physical keyboard and RetroPad input. **L3**
switches views for the current session.

## Physical Keyboard

The core accepts the same physical keyboard mapping as the standalone frontend.
See [Physical Keyboard Controls](Keyboard-Controls.md) for the complete common
and model-specific mapping.

Enable RetroArch **Game Focus** before using the keyboard. RetroArch otherwise
reserves Escape and several function keys for its menu, save-state, screenshot,
and other frontend commands. The default Game Focus toggle is usually **Scroll
Lock** and can be changed in RetroArch's input settings. A startup message
reminds keyboard users to enable it.

Physical keyboard and RetroPad input can be used simultaneously. Quick Menu >
Controls remaps the RetroPad; it does not change the physical keyboard mapping.

## RetroPad Button Mapping

The standalone app uses the same default bindings by button position.

| RetroPad Button | WQX Key | Action |
|-----------------|---------|--------|
| D-Pad Up | Up | Navigate up |
| D-Pad Down | Down | Navigate down |
| D-Pad Left | Left | Navigate left |
| D-Pad Right | Right | Navigate right |
| A | Enter | Confirm |
| B | Escape | Back / Cancel |
| X | F1 | Function key 1 |
| Y | F4 | Function key 4 |
| L1 | Page Up | Previous page |
| R1 | Page Down | Next page |
| L2 | — | — |
| R2 | — | — |
| L3 | — | Toggle device shell and LCD views |
| Select | F11 | Model-specific hotkey |
| Start | F10 | Model-specific hotkey |

## Core Options

**Machine Model** selects NC1020, PC1000, CC800, CC880, NC2000, NC2600C, NC3000, TC1000, TC1000S, TC808, or TC800. NC1020 is the
default, and a running machine must be restarted after this option changes.

**Device Shell (Full Keyboard)** switches between the complete device shell
(`enabled`, default) and the bare LCD (`disabled`) while the machine is
running. Audio volume, input bindings, scaling, and logging use RetroArch's
frontend settings.

## Persistent Device State

The core keeps the source firmware files in the system directory read-only. On a
normal content unload or core shutdown, it writes the complete writable device
state to:

```
<RetroArch save directory>/<model>/<firmware fingerprint>.wqxs
```

The compressed file includes writable flash/NAND, RAM, CPU, RTC, and peripheral
state. The model and a fingerprint of the complete source firmware set isolate
incompatible sessions. It is restored automatically the next time the same model
and firmware set starts. An abnormal frontend termination cannot flush changes
from the current session.

## Save States

Save states are supported through RetroArch's save state system.

### Save State

- Press **F2** or use **Quick Menu → Save State**

### Load State

- Press **F4** or use **Quick Menu → Load State**

### Important Notes

- The core rejects save states created for a different model
- Use the same firmware set when loading a save state
- Manual save states are separate from the automatically managed persistent device state
- Source firmware dumps remain read-only

## Screenshots

Screenshots can be taken through RetroArch:

- Press **F8** or use **Quick Menu → Take Screenshot**

## Troubleshooting

### Common Issues

1. **"Missing firmware"** — Verify `<system>/wqxemu/<model>/` exists and contains exactly the file names listed above, including their case
2. **The wrong machine starts** — Change **Core Options → Machine Model**, then restart the core
3. **"Black screen"** — Check firmware file integrity
4. **The game runs faster than real time** — Keep RetroArch audio output enabled (the default). The core submits one video frame's worth of audio on every `retro_run`, including silence, so the frontend can pace emulation with its audio clock. If audio is disabled deliberately, set the VSync swap interval to **Auto** or enable precise game-frame synchronization.

### Debug Logging

Enable debug logging in RetroArch:

1. Go to **Settings → Logging**
2. Set **Logging Verbosity** to **Debug**
3. Restart RetroArch

### Core Information

View core information:

1. Go to **Quick Menu → Information**
2. Check **Core Name**, **Core Version**, and **System Name**

## Android

For Android-specific instructions, see [Android Libretro Core](Android-Libretro-Core.md).

## iOS

For iOS-specific instructions, see [iOS Libretro Core](iOS-Libretro-Core.md).
