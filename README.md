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

WQXEmu is a Rust emulator for Wenquxing (文曲星) electronic dictionaries that uses Low-Level Emulation (LLE) to run real firmware on the NC1020, PC1000, CC800, NC2000 and NC3000 models. It runs on the desktop, in RetroArch, and in the browser via EmulatorJS.

## Features

- **6502/W65C02 CPU emulation** — cycle-accurate execution with BCD support
- **Multi-model architecture** — shared `Machine` trait with NC1020 / PC1000 / CC800 / NC2000 / NC3000 backends, bank-switched memory and NOR/NAND flash
- **LCD and device skin** — 160×80 display with 4 grayscale levels, ghosting, and a code-drawn device with live LCD, interactive keys and an optional LCD-only view
- **Input and audio** — full QWERTY keyboard matrix, RetroPad bindings, virtual keypad, timer interrupts and SPDS104A DSP tone generation
- **Persistent sessions** — optional compressed state files and flash application import (native BIN, NC1020 GVBASIC BAS, NC3000 LAV)
- **Three frontends** — standalone window, libretro core and EmulatorJS/WebAssembly core that runs from a firmware ZIP

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable); Linux standalone builds need `pkg-config` and `libudev-dev`. Firmware is not distributed; place each model's dumps in `--system-dir` using the [firmware layout](docs/Standalone-Emulator.md#firmware-layout).

```bash
cargo build -p wqxemu --release
target/release/wqx-emu --model nc1020 --system-dir system
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — firmware layout, options, controls and application import
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, core options and RetroPad mapping
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player and firmware ZIP rules

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — crate structure, memory map, IO registers and per-model status
- [Standalone Emulator](docs/Standalone-Emulator.md) — installation, firmware layout, options and controls
- [RetroArch Core](docs/RetroArch-Core.md) and [Android](docs/Android-Libretro-Core.md) / [iOS](docs/iOS-Libretro-Core.md) / [PS Vita](docs/PSV-Libretro-Core.md) / [Switch](docs/Switch-Libretro-Core.md) / [EmulatorJS](docs/EmulatorJS-Core.md) cores
- [Keyboard Controls](docs/Keyboard-Controls.md) and [Flash / Application Import](docs/Flash-Import.md)
- [Contributing](docs/CONTRIBUTING.md) — development setup and smoke tests

## Acknowledgments

- [wangyu-/NC2000](https://github.com/wangyu-/NC2000)
- [banxian/Sim800](https://github.com/banxian/Sim800)

## License

This project is licensed under the [GNU General Public License v3.0 or later](LICENSE).
