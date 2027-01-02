# WQXEmu Architecture

## Overview

WQXEmu emulates multiple Wenquxing (文曲星) models. All supported models
are built around the same SPDC1024-era 6502 SoC family and share the CPU,
LCD, keyboard matrix, timers, audio and NOR Flash controller. The models
differ in memory banking, IO register semantics and ROM file layout.

To keep the frontends model-agnostic, the core is split into:

- **Shared components** — used by every machine.
- **`Machine` trait** — abstracts model-specific hardware.
- **Per-model implementations** under `machines/`.
- **`Emulator` shell** — owns the shared CPU and the frame loop, and
  delegates everything else to the active `Machine`.

## Shared components (`crates/wqxemu-core/src/`)

| Module | Description |
|--------|-------------|
| `cpu.rs` | 6502/W65C02 CPU with cycle-accurate timing |
| `lcd.rs` | 160x80 LCD controller |
| `input.rs` | 8x8 keyboard matrix + sleep/wake logic |
| `timer.rs` | Timer0 (2 Hz) / Timer1 (256 Hz) + RTC |
| `audio.rs` | JG WAV audio |
| `flash.rs` | SPR4096 NOR Flash controller |
| `save.rs` | Save state serialization |
| `io.rs` | IO handler helpers used by machines |
| `memory.rs` | NC1020 memory banking (used by the NC1020 machine) |

## Memory Map

All Wenquxing models use a 6502 CPU with a 64KB address space (0x0000-0xFFFF). The memory is bank-switched, with different regions mapped to different hardware components.

### Common Memory Regions

| Address Range | Size | Description |
|---------------|------|-------------|
| 0x0000-0x0FFF | 4KB | Internal RAM (zero page, stack, etc.) |
| 0x1000-0x1FFF | 4KB | Internal RAM |
| 0x2000-0x3FFF | 8KB | Internal RAM (some models) |
| 0x4000-0xBFFF | 32KB | Bank-switched window (ROM/RAM) |
| 0xC000-0xDFFF | 8KB | BBS (Bank-Banked Storage) page |
| 0xE000-0xFFFF | 8KB | Fixed BIOS page |

### Bank-Switched Window (0x4000-0xBFFF)

The bank-switched window is the main area where ROM and RAM are mapped. The specific mapping depends on the model and bank register settings.

#### Bank Register 0x00

- **NC1020**: Selects ROM bank (0x80-0xFF indexes file banks directly)
- **PC1000**: Selects ROM bank with page order `{+0x4000, +0x6000, +0x0000, +0x2000}`
- **CC800**: Selects ROM bank with page order `{+0x0000, +0x2000, +0x4000, +0x6000}`
- **NC2000**: Selects NOR bank (0x00-0x0F)
- **NC3000**: Selects NOR bank (0x00-0x1F)

#### Bank Register 0x0A

- **Bits 0-3**: BBS page selector
- **Bit 7**: ROA (ROM/RAM Access) flag
  - 0 = ROM access
  - 1 = RAM access

#### Bank Register 0x0D

- **Bit 0**: Volume selector (for models with multiple ROM volumes)
- **Bit 2**: RAMB selector

### BBS Page (0xC000-0xDFFF)

The BBS (Bank-Banked Storage) page is an 8KB window that can be mapped to different memory regions.

| Page | Description |
|------|-------------|
| 0 | Default ROM/RAM |
| 1 | Internal RAM |
| 2-15 | Model-specific |

### Fixed BIOS Page (0xE000-0xFFFF)

The fixed BIOS page is always mapped to the same location. It contains:

- **Reset vector**: 0xFFFC-0xFFFD
- **IRQ vector**: 0xFFFE-0xFFFF
- **NMI vector**: 0xFFFA-0xFFFB
- **BIOS code**: System initialization and interrupt handlers

### Model-Specific Memory Maps

#### NC1020

- **ROM**: 24MB split into three 8MB volumes
- **NOR**: 1MB
- **RAM**: 24KB internal + 32KB external + 4KB SPR4096
- **Bank 0x80-0xFF**: Direct file bank indexing
- **Zero-page banks**: Register `0x0F` bits 0–2 select the bank for `0x0040–0x007F`.
  The emulator saves bank 0 when leaving it and restores its contents when returning to it.

#### PC1000

- **ROM**: 12MB (obj1 + obj2 + obj3)
- **NOR**: 512KB
- **RAM**: 24KB internal + 32KB external + 4KB SPR4096
- **Bank 0x00-0x3F**: ROM banks
- **Bank 0x40-0x7F**: NOR banks (with ROA set)

#### CC800

- **ROM**: 16MB
- **NOR**: 512KB
- **RAM**: 24KB internal + 32KB external + 4KB SPR4096
- **Bank 0x00-0x3F**: ROM banks
- **Bank 0x40-0x7F**: NOR banks (with ROA set)

#### NC2000

- **NOR**: 512KB (16 x 32KB banks)
- **NAND**: 32MB
- **RAM**: 24KB internal + 32KB external + 4KB SPR4096
- **Bank 0x00-0x0F**: NOR banks
- **Bank 0x80-0xFF**: Extended RAM

#### NC3000

- **NOR**: 1MB (32 x 32KB banks)
- **NAND**: ~66MB
- **RAM**: 24KB internal + 32KB external + 4KB SPR4096
- **Bank 0x00-0x1F**: NOR banks
- **Bank 0x80-0xFF**: Extended RAM

### Memory Access Modes

#### ROM Access

When ROA flag (0x0A bit 7) is clear:
- Bank window maps to ROM banks
- BBS page maps to ROM/RAM based on BBS page selector

#### RAM Access

When ROA flag (0x0A bit 7) is set:
- Bank window maps to RAM banks
- BBS page maps to RAM

## IO Registers

The Wenquxing models use memory-mapped IO registers in the address range 0x00-0x3F. These registers control various hardware components including timers, interrupts, LCD, keyboard, audio, and bank switching.

### Common IO Registers

| Address | Name | Description |
|---------|------|-------------|
| 0x00 | BANK | Bank switch register |
| 0x01 | ISR | Interrupt status register (clear-on-read) |
| 0x02 | IER | Interrupt enable register |
| 0x03 | — | Reserved |
| 0x04 | TM0 | Timer 0 control |
| 0x05 | TM1 | Timer 1 control |
| 0x06 | LCD_ADDR | LCD address register |
| 0x07 | — | Reserved |
| 0x08 | KB_ROW | Keyboard row register |
| 0x09 | KB_COL | Keyboard column register |
| 0x0A | BBS | BBS page selector + ROA flag |
| 0x0B | — | Reserved |
| 0x0C | — | Reserved |
| 0x0D | VOL | Volume/RAMB select register |
| 0x0E | — | Reserved |
| 0x0F | KB_EXT | Keyboard extension register |
| 0x10 | TM_A | Timer A control |
| 0x11 | TM_A_L | Timer A low byte |
| 0x12 | TM_A_H | Timer A high byte |
| 0x13 | TM_B | Timer B control |
| 0x14 | TM_B_L | Timer B low byte |
| 0x15 | KB_EXT2 | Keyboard extension 2 |
| 0x16 | — | Reserved |
| 0x17 | — | Reserved |
| 0x18 | BEEP | Beeper control |
| 0x19 | — | Reserved |
| 0x1A | — | Reserved |
| 0x1B | — | Reserved |
| 0x1C | BATT | Battery status register |
| 0x1D | — | Reserved |
| 0x1E | KB_EXT3 | Keyboard extension 3 (NC3000) |
| 0x1F | — | Reserved |
| 0x20 | DSP | DSP control register |
| 0x21 | DSP_L | DSP low byte |
| 0x22 | DSP_H | DSP high byte |
| 0x23 | DSP_F | DSP flags |
| 0x24-0x2F | — | Reserved |
| 0x30 | UART | UART data register |
| 0x31 | UART_STAT | UART status register |
| 0x32-0x39 | — | Reserved |
| 0x3A | RTC_SEC | RTC seconds register |
| 0x3B | RTC_MIN | RTC minutes register |
| 0x3C | RTC_HR | RTC hours register |
| 0x3D | RTC_DAY | RTC days register |
| 0x3E | RTC_CTL | RTC control register |
| 0x3F | RTC_INT | RTC interrupt register |

### Register Details

#### Bank Register (0x00)

Controls memory bank switching.

**NC1020**: Selects ROM bank (0x80-0xFF indexes file banks directly)
**PC1000**: Selects ROM bank with page order `{+0x4000, +0x6000, +0x0000, +0x2000}`
**CC800**: Selects ROM bank with page order `{+0x0000, +0x2000, +0x4000, +0x6000}`
**NC2000**: Selects NOR bank (0x00-0x0F)
**NC3000**: Selects NOR bank (0x00-0x1F)

#### Interrupt Status Register (0x01)

Shows pending interrupts. Reading clears the register.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM0 | Timer 0 interrupt |
| 1 | TM1 | Timer 1 interrupt |
| 2 | TM_A | Timer A interrupt |
| 3 | TM_B | Timer B interrupt |
| 4 | KB | Keyboard interrupt |
| 5 | RTC | RTC interrupt |
| 6 | UART | UART interrupt |
| 7 | NMI | NMI interrupt |

#### Interrupt Enable Register (0x02)

Controls which interrupts are enabled.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM0_EN | Timer 0 interrupt enable |
| 1 | TM1_EN | Timer 1 interrupt enable |
| 2 | TM_A_EN | Timer A interrupt enable |
| 3 | TM_B_EN | Timer B interrupt enable |
| 4 | KB_EN | Keyboard interrupt enable |
| 5 | RTC_EN | RTC interrupt enable |
| 6 | UART_EN | UART interrupt enable |
| 7 | NMI_EN | NMI interrupt enable |

#### Timer 0 Control (0x04)

Controls Timer 0 operation.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM0_EN | Timer 0 enable |
| 1 | TM0_INT | Timer 0 interrupt enable |
| 2-7 | — | Reserved |

#### Timer 1 Control (0x05)

Controls Timer 1 operation.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM1_EN | Timer 1 enable |
| 1 | TM1_INT | Timer 1 interrupt enable |
| 2-7 | — | Reserved |

#### LCD Address Register (0x06)

Sets the LCD framebuffer address.

**Formula**: `address = register_value << 4`

#### BBS Register (0x0A)

Controls BBS page selection and ROM/RAM access.

| Bit | Name | Description |
|-----|------|-------------|
| 0-3 | BBS_PAGE | BBS page selector (0-15) |
| 4-6 | — | Reserved |
| 7 | ROA | ROM/RAM Access flag |

**ROA Flag**:
- 0 = ROM access (bank window maps to ROM)
- 1 = RAM access (bank window maps to RAM)

#### Volume Register (0x0D)

Controls volume and RAM bank selection.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | VOL | Volume selector (for models with multiple ROM volumes) |
| 1 | — | Reserved |
| 2 | RAMB | RAM bank selector |
| 3-7 | — | Reserved |

#### Timer A Control (0x10)

Controls Timer A operation.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM_A_EN | Timer A enable |
| 1 | TM_A_INT | Timer A interrupt enable |
| 2 | TM_A_MODE | Timer A mode (0 = free-running, 1 = one-shot) |
| 3-7 | — | Reserved |

#### Timer A Low/High (0x11-0x12)

Timer A counter value (16-bit).

#### Timer B Control (0x13)

Controls Timer B operation.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | TM_B_EN | Timer B enable |
| 1 | TM_B_INT | Timer B interrupt enable |
| 2 | TM_B_MODE | Timer B mode (0 = free-running, 1 = one-shot) |
| 3-7 | — | Reserved |

#### Timer B Low/High (0x14)

Timer B counter value (16-bit).

#### Beeper Control (0x18)

Controls the beeper output.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | BEEP_EN | Beeper enable |
| 1 | BEEP_FREQ | Beeper frequency select |
| 2-7 | — | Reserved |

#### Battery Status Register (0x1C)

Shows battery status.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | BATT_LOW | Battery low flag |
| 1 | BATT_CHG | Battery charging flag |
| 2-7 | — | Reserved |

#### DSP Control Register (0x20)

Controls the DSP (Digital Signal Processor).

| Bit | Name | Description |
|-----|------|-------------|
| 0 | DSP_EN | DSP enable |
| 1 | DSP_PLAY | DSP play command |
| 2 | DSP_STOP | DSP stop command |
| 3-7 | — | Reserved |

#### DSP Low/High (0x21-0x22)

DSP data registers (16-bit).

#### DSP Flags (0x23)

DSP status flags.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | DSP_BUSY | DSP busy flag |
| 1 | DSP_INT | DSP interrupt flag |
| 2-7 | — | Reserved |

#### UART Data Register (0x30)

UART data register for serial communication.

#### UART Status Register (0x31)

UART status flags.

| Bit | Name | Description |
|-----|------|-------------|
| 0 | UART_TX_RDY | UART transmit ready |
| 1 | UART_RX_RDY | UART receive ready |
| 2 | UART_TX_EMPTY | UART transmit empty |
| 3 | UART_OVERRUN | UART overrun error |
| 4 | UART_FRAME | UART frame error |
| 5-7 | — | Reserved |

#### RTC Registers (0x3A-0x3F)

Real-Time Clock registers.

| Address | Name | Description |
|---------|------|-------------|
| 0x3A | RTC_SEC | Seconds (0-59) |
| 0x3B | RTC_MIN | Minutes (0-59) |
| 0x3C | RTC_HR | Hours (0-23) |
| 0x3D | RTC_DAY | Days (0-255) |
| 0x3E | RTC_CTL | RTC control register |
| 0x3F | RTC_INT | RTC interrupt register |

##### RTC Control Register (0x3E)

| Bit | Name | Description |
|-----|------|-------------|
| 0 | RTC_EN | RTC enable |
| 1 | RTC_INT_EN | RTC interrupt enable |
| 2-7 | — | Reserved |

##### RTC Interrupt Register (0x3F)

| Bit | Name | Description |
|-----|------|-------------|
| 0 | RTC_SEC_INT | Second interrupt flag |
| 1 | RTC_MIN_INT | Minute interrupt flag |
| 2 | RTC_HR_INT | Hour interrupt flag |
| 3 | RTC_DAY_INT | Day interrupt flag |
| 4-7 | — | Reserved |

### Model-Specific Registers

#### NC1020-Specific

- **0x0A**: BBS page selector + ROA flag
- **0x0D**: Volume selector

#### PC1000-Specific

- **0x0A**: BBS page selector + ROA flag
- **0x0D**: Volume selector
- **0x15**: Keyboard extension 2

#### CC800-Specific

- **0x0A**: BBS page selector + ROA flag
- **0x0D**: Volume selector
- **0x15**: Keyboard extension 2

#### NC2000-Specific

- **0x0F**: Bits 4–7 select output mode for P0.0, P0.1, P0.2–3 and P0.4–7 respectively.
- **0x15**: Port 1 direction mask.
- **0x18**: NAND control (CLE/ALE/CE). Reads also report ready on bit 5
  because NAND operations finish synchronously. The output latch is unchanged.
- **0x29**: NAND data register
- **0x3A-0x3D**: Banked UART/interrupt-vector registers

#### NC3000-Specific

- **0x18**: NAND control (CLE/ALE/CE)
- **0x1E**: Keyboard extension 3
- **0x39**: NAND data register
- **0x3D**: RTC/UART interrupt vectors

## Machine abstraction (`machine.rs`)

`Machine` is the trait a model must implement:

- `model()` / `MachineModel` — stable model identifier (`nc1020`, `pc1000`,
  `cc800`, `cc880`, `nc2000`, `nc2600c`, `pc1010`, `nc3000`, `tc1000`, `tc1000s`, `tc808`,
  `tc800`, `pc530`, `pc505`, `pc506`, `pc1300`, `pc2300`, `gp150`, `gp160`, plus the device-shell previews `tc806`, `cc100`, `cc180`, `cc300`,
  `cc360`, `nc360`, `pc1000a`, `pc110`, `pc120`, `pc200`, `pc220`, `pc260`,
  `pc270`, `pc500`, `pc560`, `pc700`). `MachineModel::is_preview()`
  marks the sixteen preview-only models, which boot without firmware.
- `load_rom(&RomFiles)` — load ROM / NOR / NAND dumps
- `reset()` / `step(&mut Cpu)` — reset and execute one instruction
- `end_of_frame(&mut Cpu)` — per-frame LCD copy and wake-up handling
- `peek()` / `peek_u16()` — debug reads
- `lcd()` / `drain_audio()` — framebuffer and audio access
- `save_state()` / `load_state()` — save/load support
- `save_persistent_state()` / `load_persistent_state()` — complete
  model-specific state used for cross-process sessions
- `load_nor()` / `save_nor()` / `set_speed_up()` — optional overrides

`RomFiles` carries the file paths for each storage device; the frontends
obtain it from `RomFiles::for_model`, which resolves the fixed layout:

```rust
pub struct RomFiles {
    pub rom: Option<PathBuf>,   // NC1020/PC1000 system ROM
    pub nor: Option<PathBuf>,   // NOR Flash dump
    pub nand: Option<PathBuf>,  // NAND dump for NAND-based models
    pub nand0: Option<PathBuf>, // first NAND plane for NAND-based models
    pub page12: Option<PathBuf>, // TC800 Page12 NOR dump
}
```

## Model implementations (`machines/`)

| Model | ROM files | Status |
|-------|-----------|--------|
| `nc1020.rs` | 24MB ROM (`obj_lu.bin`) + 1MB NOR (`nc1020.fls`) | Complete, boots to menu |
| `pc1000.rs` | 12MB ROM (`pc1000.rom` = obj1+obj2+obj3) + 512KB NOR | Complete, boots to menu, keyboard + NOR work |
| `cc800.rs` | 16MB ROM (`obj.bin`) + 512KB NOR (`cc800.fls`) | Complete, boots to menu, keyboard + NOR work |
| `nc2000.rs` (NC2000 / NC2600C) | NOR + NAND (`*.nor` / `*.nand`) | NC2000 boots to clock screen; NC2600C boots to menu; standby/wake works |
| `cc800.rs` (GP150) | 16 MiB ROM (`obj`) | Boots to the icon menu. Navigation and dictionary menus tested. No touch input or application import. |
| `cc800.rs` (GP160) | 16 MiB ROM (`obj`) | Press Esc at the opening sentence to reach the menu. The 160×160 LCD is downsampled to 160×80. Navigation and dictionary menus tested. No touch input or application import. |
| `cc800.rs` (PC505 / PC506) | 4 MiB ROM (`obj`) | Calendar, English dictionary lookup, calculator and standby/wake tested. No application import or listing. |
| `nc2000.rs` (PC1010) | 512KB NOR (`obj.bin`) + two NAND parts (`nd.bin`, `nd.fls`) | Boots to menu; keypad, hotkeys and dictionary/name-card screens work; application import is not supported |
| `nc2000.rs` (PC1300) | 1 MiB NOR (`obj.bin`) and NAND (`nd.bin`) | Press N to keep data and open the calendar. English dictionary input and standby/wake tested. No application import or listing. |
| `nc2000.rs` (PC2300) | 1 MiB NOR (`obj.bin`) and NAND (`nd.bin`) | Press N to keep data and open the menu. English dictionary input and standby/wake tested. No application import or listing. |
| `nc3000.rs` | 1MB NOR + ~66MB NAND (`*.nor` / `*.nand`) | Boots to clock screen, standby/wake works |
| `nc3000.rs` (TC1000 / TC1000S / TC808) | 1MB NOR + 32MB/64MB NAND (`*.nor` / `*.nand`) | TC1000 boots to menu after first-boot storage preparation and standby/wake; TC1000S and TC808 also accept desktop obj.bin + nd.bin and scan the first-boot keyboard before timer setup |
| `tc800.rs` | 2.38MB NOR + ~33MB NAND + optional 128KB Page12 (`*.nor` / `*.nand` / `*.page12`) | Boots to menu, 16-level grayscale LCD and 8×8 keyboard work |
| `cc800.rs` (PC530) | 5 MiB `obj` or `sys_obj.dat` | Calendar, English dictionary and standby/wake |
| `preview.rs` (TC806, CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700) | None (boots without firmware) | Device-shell preview only: the shell and keypad are drawn, the LCD shows a not-supported notice; native emulation is not available yet |

### NC1020

- 24MB ROM split into three 8MB "volumes"; bank 0x80-0xFF indexes file
  banks directly (no 0x80 offset).
- 16KB halves of each 32KB bank are swapped in the dump; both ROM and NOR
  are swapped on load.
- BBS pages selectable via IO register 0x0A; volume via 0x0D.
- Standby/wake: clearing the LCD/clock control register 0x05 (bit 3 and
  low nibble) enters standby, and a hotkey/power press triggers a wake-up
  reset to the firmware reset vector. Restoring a persisted session or save
  state captured in standby replays the wake key so the firmware boots
  normally instead of remaining in its power-off loop.

### PC1000

- The ROM dump is stored linearly (no 16KB half swap, unlike the NC1020).
  12MB = obj1 + obj2 + obj3; volume 0 covers obj1+obj2 (8MB) and volume 1
  covers obj1 + obj3. The 16MB Android/PC1000EMUX buffer layout is also
  accepted.
- Bank window (0x4000-0xBFFF) with register 0x00; page order is
  `{+0x4000, +0x6000, +0x0000, +0x2000}` inside each 32KB bank. With
  ROA (0x0A bit7) set the window selects one of the 16 NOR banks; with
  ROA clear it selects a BROM bank (0x0D bit0 picks volume 1).
- Bank 0 with ROA clear maps 0x4000-0x7FFF onto internal RAM (0x6000 is
  a mirror of 0x4000) so the firmware can copy itself into RAM at boot.
- 0xC000-0xDFFF is the BBS page (0x0A bits 0-3); page 1 is internal RAM.
  0xE000-0xFFFF is the fixed BIOS page (volume bank 0 + 0x6000); the
  reset vector for the official 3.9/3.5 firmware is 0xFFF4.
- IO follows the PC1000EMUX register model: timer start/stop via reads of
  0x04-0x07, interrupt status at 0x01 (clear-on-read), timer A/B at
  0x10-0x14, keypad ports 0x08/0x09/0x0B/0x0F/0x15, LCD address from
  register 0x06 (address << 4), DSP at 0x20-0x23, beeper at 0x18.
- Periodic sources: timer0/1 and timer A at 576*50 Hz ticks, time base at
  ~250 Hz (every 115 ticks), NMI at 2 Hz. Interrupt enable is the shadow
  register 0x40; status register 0x01 keeps its two high bits on read.
- NOR controller: SPR4096 command sequences (software ID 0xBF/0xD7,
  byte program, 4KB block erase, mass erase, info block). NOR dumps may
  be stored linear or with the half-swapped NC1020 convention (detected
  automatically and unswapped on load; `save_nor` restores the original
  layout).
- Keypad: 8x8 matrix; rows 0-5 are scanned through port 1 writes, rows
  6-7 (hotkeys and power) are read through port 3 with the port
  direction registers. Verified with the official PC1000 3.9 firmware:
  cold boot draws the main menu, arrows change the selection, and NOR
  user data persists.
- Standby/wake: when the firmware clears the clock control register 0x05
  from an active state (bit 3 set to low nibble 0) the device enters
  standby with the LCD blank; a key press on the power/hotkey rows triggers
  a warm reset that restores the clock and restarts the CPU. Restoring a
  persisted session or save state derives the standby state from the saved
  0x05 value and replays the ON key so the firmware boots normally.

### CC800

- The CC800 is the older sibling of the PC1000 and shares the SPDC1016
  SoC. Its 16MB `obj.bin` ROM and 512KB NOR are stored with the
  half-swapped 16KB bank convention (like the NC1020) and are unswapped
  on load.
- Bank window (0x4000-0xBFFF) page order is `{+0x0000, +0x2000, +0x4000,
  +0x6000}` inside each 32KB bank — different from the PC1000. With ROA
  set the window selects one of the 16 NOR banks; with ROA clear it
  selects a BROM bank (0x0D bit0 picks volume 1, the second 8MB).
- Bank 0 with ROA clear maps 0x4000-0x7FFF onto internal RAM (0x6000
  mirrors 0x4000) so the firmware can copy itself into RAM at boot;
  volume 1 bank 0 maps 0x4000-0x7FFF onto NOR page 0 instead.
- 0xC000-0xDFFF is the BBS page (0x0A bits 0-3); page 1 is internal RAM
  (or NOR + 0x2000 with volume 1). 0xE000-0xFFFF is the fixed BIOS page
  (volume bank 0 + 0x2000); the reset vector is 0xFFF4.
- IO follows the Sim800 register model: timer start/stop via reads of
  0x04-0x07 (returning the corresponding IO register), interrupt status
  at 0x01 (clear-on-read), timer A/B at 0x10-0x14, keypad ports
  0x08/0x09/0x0F/0x15 with an 8x8 port-conduction matrix, LCD address
  from register 0x06 (address << 4), JG WAV control at 0x20, beeper at
  0x18.
- Periodic sources match the shared SPDC1016 model: timer0/1 and timer A
  at 576*50 Hz ticks, time base at ~250 Hz, NMI at 2 Hz.
- Standby/wake: when the firmware clears the LCD clock (0x05 low
  nibble) the device enters standby; pressing the power/hotkey rows
  triggers a watchdog warm reset.
- Keypad layout is identical to the PC1000 (same matrix positions), so
  the desktop frontend reuses the PC1000 key mapping. Verified with the
  official CC800 2.x firmware: cold boot draws the main menu and arrows
  change the selection.

### NC3000

- The NC3000 is the faster sibling of the NC2000 (10.24 MHz CPU) and
  shares its NOR + NAND boot model. The NOR is 1MB (32 x 32KB banks) and
  the NAND covers two planes (~66MB plus an optional 64-page first-plane
  dump). The main NAND follows those 64 pages; when `nand0` is absent, the
  emulator initializes the NC3000 marker required by the firmware.
- NC3000 overrides the generic frame loop with its native 64 Hz schedule. Each
  frame runs 1202 CPU slices of 128 cycles and places the four 256 Hz timebase
  interrupts at fixed slice boundaries. The RTC subsecond register is derived
  from the current frame and slice, with 2 Hz IRQ/NMI events at phases 0 and 32.
- Memory map: 0x2000-0x3FFF is always RAM (no RAMB); banks 0x00-0x1F
  select NOR pages; banks 0x80+ are invalid (no extended RAM). Bank 0/1
  with ROA set map the whole 0x4000-0xBFFF window onto internal RAM
  pages (bank 0 -> ram00/02/04/06, bank 1 -> ram08/0A/0C/0E); bank 0
  without ROA maps 0x4000-0x7FFF onto RAM 0x4000/0x6000.
- 0xC000-0xDFFF is the BBS page (page 1 is RAM 0x6000-0x7FFF);
  0xE000-0xFFFF is the fixed BIOS page (NOR bank 0 + 0x6000). The reset
  vector of the official firmware is 0xFFF4.
- IO follows the SPDC1016 model shared with the NC2000, with two
  differences: the NAND data register is 0x39 (not 0x29) and the NAND
  control bits in port 4 are CLE=bit5, ALE=bit4, CE=bit2. The keypad has
  a port-6 extension at 0x1E. Battery register 0x1C is a plain read/write
  latch on the NC3000 and preserves the firmware-provided status bits.
- NOR block erase is 4KB. NAND commands (read/program/erase/status/ID)
  are shared with the NC2000.
- The one-bit LCD framebuffer is read from its fixed internal RAM window at
  0x19C0; the register-derived address is not used as the host buffer start.
- Standby/wake: the emulated 256 Hz RTC advances the firmware-visible `TR_MS`
  register. The firmware inactivity counter is reset at frame phase zero once
  per second, while an explicit ON/OFF press can still switch the clock off
  (CKS=7). The frontend's logical power key (0,0) triggers a warm reset and is
  translated to the NC3000 hardware scan position (4,0), allowing the firmware
  to observe the held key during startup.
- Network uses the separate switch at hardware position (0,0). The keypad
  scan reads inactive Port 0 inputs low when no driven row reaches them.
- RTC/UART register 0x3D exposes the prioritized 2 Hz, sample, and alarm
  interrupt vectors. RCR1 writes clear the selected vectors instead of leaving
  a permanently pending IRQ.
- The one-bit LCD framebuffer is published after every completed machine frame,
  matching the native display loop without cross-frame sampling or blending.
- Verified with the official NC3000 firmware: both first-boot choices remain
  visible without frame alternation, and an explicit ON/OFF power cycle wakes
  to a persistently visible screen.

### TC1000, TC1000S and TC808

- These models share the NC3000 memory map, IO register model, NOR/NAND
  controllers, keypad matrix and 64 Hz frame schedule, so `nc3000.rs` keeps a
  per-model variant instead of duplicating the backend.
- Differences handled by the variant: the NAND first-plane marker written when
  `nand0` is absent (`ggv tc1000`, `ggv tc1001
`, `ggv tc808
`), and the
  NAND READ_ID bytes returned by the selected flash chip.
- The TC1000-family NAND allocation header uses signature byte `0x7B` and
  accepts both the 32MB (65,472 pages) and 64MB (131,072 pages) layouts.
  Application listing and replacement key off this signature instead of the
  NC3000 `0x7A` layout.
- The TC1000 keypad adds a repeat key at matrix position (7,2); the shared
  code skin labels the device with the selected model name.
- TC1000 cold boot shows a storage-preparation message, enters standby, and
  enters the main menu after a power-key wake-up. TC1000S also accepts the
  desktop pair `obj.bin` and `nd.bin` when both named flash files are absent.
  Its keyboard timebase runs before timer setup. Press N to preserve data,
  wait for verification and press power to reach the menu. TC808 and TC1000S
  hardware dumps remain unverified.
- The persisted-state variant field is skipped by serde so existing NC3000
  session files keep their binary layout.

### TC800

- TC800 is an independent architecture rather than a 6502 machine: it runs a
  16-bit CPU core at 51.6096 MHz with a 30 Hz frame rate, driven from
  `Machine::step()` without using the shared 6502 `Cpu`.
- Storage consists of the NOR flash, the NAND flash, and the optional Page12
  state: 2,490,368 bytes of NOR, 34,603,008 bytes of NAND (528-byte pages),
  and a 131,072-byte Page12 NOR window. The NOR reset vector is read from the
  end of the NOR image.
- The LCD is 160×80 with 16 grayscale levels in addition to the 1-bit mode.
  Grayscale frames are published through the LCD RGBA override; the classic
  models keep the 1-bit path.
- Peripherals cover the audio channels and timer A interrupt, UART, RTC,
  NAND controller, GPIO, keypad scan matrix and Page12 NOR state machine.
  IRQ lines 0, 4, 5, 6 and 7 map to audio, timer A, key, RTC/timebase and RTC
  events respectively.
- The machine is exposed through the shared `Machine` trait, and the
  standalone, libretro and browser frontends select it like any other model.
- Because the firmware is large, libretro save states serialize only CPU, RAM
  and peripheral state through a compact snapshot; the firmware set is bound
  by a fingerprint instead of being copied into the state.

### PC530

The loader prefers `obj` over `sys_obj.dat`. Each 32 KiB bank stores the two
16 KiB halves in reverse order. Unpopulated banks read as 0xFF. The device
shares the CC800 CPU and bank windows. Its LCD reads 48 rows of 14 bytes
and expands them to the common 160×80 output. Port 4 selects seven rows,
Port 0 reads columns and the wake scan runs in reverse. The indexed RTC
and keyboard interrupt vector use registers 0x3D–0x3F. The timing is an
approximation based on desktop firmware. Application installation is unavailable.

### Device-shell preview models

- TC806, CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200,
  PC220, PC260, PC270, PC500, PC560, PC700 have no native emulation
  yet. They share `machines/preview.rs`, whose `PreviewMachine` implements the
  `Machine` trait as a placeholder so the model can be selected and started
  without firmware: it accepts an empty `RomFiles` set, ignores key presses
  and repaints a fixed 160×80 notice ("该机型尚未支持") every frame. The UI
  renders that notice on the LCD in the default whole-device view and in
  `--lcd-only`; `--shell-only` leaves the unpowered glass instead and works
  on every model without firmware.
- State handling is intentionally minimal: save states carry the default
  CPU snapshot, persistent sessions only store a format version, and both
  restore paths repaint the notice. Application listing is empty and
  installation is rejected.
- Each preview model has its own `wqxemu-ui/src/code_skin/<model>.rs` module
  exporting a `key_region()` hit-test geometry and a `draw()` routine that
  renders the shell, the printed legends and the keypad, including the
  rotated key captions used on PC110/PC120. The LCD stays at the model's
  glass rectangle and shows the not-supported notice; the green notice glyphs
  are 16×16 bitmaps embedded in `preview.rs`.
- `wqxemu-ui/src/lib.rs` keeps a `SkinSpec` (screen rectangle plus LCD
  colours) and a key-region dispatch entry per preview model, and the
  compatibility table in the README lists them as 🚧 Preview.

### NC2000

- No large ROM dump; firmware lives on NOR + NAND. Banks 0x00-0x0F select
  NOR pages (16 x 32KB), banks 0x80+ select extended RAM, and the fixed
  BIOS page at 0xE000-0xFFFF is NOR bank 0.
- NAND controller: 528-byte pages (512 main + 16 spare). Physical pages 0-63
  come from the `nand0` first-plane dump, followed by the main `nand` dump.
  Command sequencing uses IO 0x18 (CLE/ALE/CE) and data IO 0x29. Supports read
  (0x00/0x01/0x50), program (0x80/0x10), erase (0x60/0xD0), status (0x70)
  and ID (0x90).
- NOR controller: SPR4096 command sequences (software ID, byte program,
  block/mass erase, info block).
- IO: SPDC1016 register model — timers (0x04-0x07, 0x0C, 0x10-0x14),
  keypad ports (0x08/0x09) and directions (0x0F/0x15), LCD address (0x06/0x0B/0x0C), RTC
  (0x3E/0x3F), banked UART/interrupt-vector registers (0x3A-0x3D), DSP
  (0x30-0x33), battery (0x1C). RTC interrupt acknowledge bits clear their
  matching pending vectors.
- The one-bit LCD framebuffer is read from its fixed internal RAM window at
  0x19C0, preventing the bottom 20 rows from being displaced off-screen.
- Keypad: the 8x8 matrix supports both scan directions. Applications can
  drive columns on port 0 and read rows on port 1, or drive rows on port 1
  and read columns on port 0.
- Standby/wake: firmware switches the clock off (io[0x05] CKS=7) to enter
  standby; the CPU is suspended and a key press on matrix columns 0/1
  triggers a warm reset that restores the clock and restarts the CPU.
- Persistent sessions include NC2000 NOR, NAND, RAM, registers, timers and
  peripheral state, so a restored process resumes without rerunning first-boot
  recovery. Source Flash dumps remain unchanged.
- The NC2000 3.5 firmware completes first-boot recovery, reaches the menu,
  enters standby and wakes on key press. UART and infrared file transfer are
  outside the current emulation scope.

### NC2600C

- NC2600C shares the NC2000 memory map, IO register model, keypad matrix and
  NAND controller, so `nc2000.rs` keeps a per-model variant instead of a
  separate backend. The variant is skipped by serde to preserve existing
  NC2000 session files.
- The firmware identifies its first NAND plane with the `ggv nc2010` marker
  instead of `ggv nc2000`. When `nc2600c.nand0` is absent, the emulator
  synthesizes the 64-page first plane and writes this marker.
- The main NAND dump is 32MB (65,472 pages) and uses the NC2000 allocation
  signature `0x79`; application listing and replacement accept both 65,472
  and 65,536 pages.
- The NC2600C 3.2 firmware boots to the icon menu, lists its NAND
  applications, and supports standby/wake through the shared NC2000 path.
  The code skin has its own `code_skin/nc2600c.rs` shell drawn from
  `res/NC2600C.png`.

### PC2300

The 32 NOR banks share the NC2000 memory map. NAND starts at page 64 after two reserved 32-page blocks. The keypad and NAND ports follow the PC1010 layout. Press N to keep data and open the menu. English dictionary input and standby/wake tested. No application import or listing. Formatting, speech and network access are unverified.

### GP150

The first four banks contain the system code. Banks 4–127 expose writable flash with 4 KiB sectors. An idle serial receive status lets the boot monitor time out. The display reads 160×80 pixels at `0x09c0`. Port 1 selects the directional and Enter/Esc keys. Handwriting, direct touch shortcuts and application management are unavailable.

### GP160

The GP160 uses the GP150 flash layout. The display reads 160×160 pixels at `0x1060`. Pairs of scanlines are averaged for the shared 160×80 surface. Port 0 selects rows for navigation and wake keys. Handwriting, direct touch shortcuts and application management are unavailable.

### PC505

The desktop `obj` is a 4 MiB image. Its [documented byte format](https://github.com/legendtired/cn-bitmap/blob/main/docs/wqx-pc505.md)
is converted before swapping the 16 KiB halves of each bank. The reset
vector then points to $FFF4. The 112×48 LCD starts at $0560. Seven rows
drive eight keyboard columns, including column zero. The active-low power
input on port 3 is separate from the matrix.

### PC506

The 4 MiB image uses 128 banks with swapped 16 KiB halves. The 112×48 LCD reads 14 bytes per row from RAM at `0x0560`. Port 1 selects seven keyboard rows. Column zero is active low on LCD control bit 0 during scanning and signals wake with all rows low. Speech and persistent data have not been verified.

### PC1300

The 32 NOR banks share the NC2000 memory map. NAND starts at page 64 after two reserved 32-page blocks. The keypad and NAND ports follow the PC1010 layout. Press N to keep data and open the calendar. English dictionary input and standby/wake tested. No application import or listing. Formatting, speech and network access are unverified.

### PC1010

- PC1010 shares the NC2000-family 6502 core, memory map and LCD layout but
  varies hardware details in `nc2000.rs`. Its firmware is a 512 KiB
  half-page-swapped NOR (`obj.bin`; reset vector at 0xFFF4 jumps to 0xE0A5)
  plus two NAND image parts: `nd.bin` fills logical pages from page 0 and
  `nd.fls` continues at logical page 0x6E80 after one reserved block.
- The NAND controller is wired to control port 0x1E (CLE bit 0, ALE bit 1)
  and data port 0x39. The DSP interface sits at 0x20-0x23. The battery
  selector at 0x1C reports a healthy pack above threshold 16 (24 is used),
  matching the firmware's sweep.
- `LAYOUT_PC1010` describes the six-row physical keypad (54 keys). Keys in
  matrix column 0 (the top hotkey strip and ON/OFF) are read through the low
  bit of port 3 (0x0B), which goes low when the scanned row's column-0 key
  is pressed.
- Verified with the PC1010 firmware: first-run prompt, main menu, all six
  hotkeys and ON/OFF, dictionary submenu and input screen, and the empty
  name-card screen. Application listing and import are not supported for
  PC1010 yet; persistent sessions still store the full NAND, NOR and hardware
  state.

### Offline flash import

Both frontends use the core's application installer to update the device's
writable flash before the firmware boots. Device sessions persist the
modified flash, and source firmware files are opened read-only.
On NC2000, NC2600C, NC3000 and the TC1000 family, the tool resolves directory slots and
the target's existing block allocation through active NOR records. The NAND output
updates the selected directory entry and its data pages, including their
ECC and checksums. See [Flash Import](Flash-Import.md).

NC1020 imports tokenized BAS into the GFFS application directory for the
firmware's GVBASIC interpreter. NC3000 LAV replacements resolve an existing
allocation in the `LAVA` folder and run through the device's LAVA launcher.

## `Emulator` shell (`emulator.rs`)

The shell exposes the frontend API and keeps the CPU:

```rust
pub struct Emulator {
    pub cpu: Cpu,
    machine: Box<dyn Machine>,
    frame_count: u64,
    speed_up: bool,
}
```

`Emulator::new(model, &files)` instantiates the machine, loads its ROMs
and initializes the CPU from the machine's reset vector. `from_rom` is
kept as a convenience for the NC1020 case. The frame loop calls the machine's
`run_frame()` implementation; the default uses `cycles_per_frame()`, while
models with hardware-specific scheduling can override the whole frame.

Persistent sessions use a gzip-compressed, versioned envelope that binds the
session to its hardware model and immutable firmware identity. Each `Machine`
implementation serializes all mutable model-specific storage and peripheral
state. Writes use a temporary file in the destination directory followed by an
atomic replace.

The standalone frontend enables this behavior with `--state-file`. The libretro
frontend manages it automatically under the frontend save directory as
`<model>/<firmware fingerprint>.wqxs`; the fingerprint covers the complete source
firmware set, which remains read-only. Persistent sessions are separate from
libretro's compact manual Save State API.

## Firmware layout and model selection

Every frontend resolves firmware from one fixed, case-sensitive layout below
its system directory:

```
<system>/
└── wqxemu/
    ├── nc1020/{obj_lu.bin, nc1020.fls}
    ├── cc880/{obj_lu.bin, cc880.fls}
    ├── cc800/{obj.bin, cc800.fls}
    ├── pc1000/{pc1000.rom, pc1000.nor}
    ├── nc2000/{nc2000.nor, nc2000.nand, nc2000.nand0}
    ├── nc2600c/{nc2600c.nor, nc2600c.nand[, nc2600c.nand0]}
    ├── nc3000/{nc3000.nor, nc3000.nand[, nc3000.nand0]}
    ├── tc1000/{tc1000.nor, tc1000.nand[, tc1000.nand0]}
    ├── tc1000s/{tc1000s.nor, tc1000s.nand[, tc1000s.nand0]}
    ├── tc808/{tc808.nor, tc808.nand[, tc808.nand0]}
    ├── pc530/obj  # or sys_obj.dat
    ├── tc800/{tc800.nor, tc800.nand[, tc800.page12]}
    ├── gp150/obj
    ├── gp160/obj
    ├── pc505/obj
    ├── pc506/obj
    ├── pc1010/{obj.bin, nd.bin, nd.fls}
    ├── pc1300/{obj.bin, nd.bin}
    ├── pc2300/{obj.bin, nd.bin}
    └── tc806/ (no firmware required; the same applies to the other
        device-shell previews: cc100, cc180, cc300, cc360, nc360, pc1000a,
        pc110, pc120, pc200, pc220, pc260, pc270, pc500, pc560,
        pc700)
```

The NC1020 and CC800 system ROMs keep their historical dump names
(`obj_lu.bin`, `obj.bin`); every other name is the one the dump already uses.

`RomFiles::for_model(system_dir, model)` in `machine.rs` is the single
resolver. It lists each model's directory entries and compares names
byte-for-byte, so `WQXEmu/`, `NC1020/` or `OBJ_LU.BIN` are rejected even on a
case-insensitive filesystem. Every missing required file is reported.

- Standalone frontend: `--system-dir <DIR>` (default `system`) and
  `--model nc1020|pc1000|cc800|cc880|nc2000|nc2600c|nc3000|tc1000|tc1000s|tc808|tc800|tc806|cc100|cc180|cc300|cc360|nc360|pc1000a|pc110|pc120|pc200|pc220|pc260|pc270|pc500|pc530|pc560|pc700|gp150|gp160|pc505|pc506|pc1010|pc1300|pc2300`
  (default `nc1020`).
- Libretro frontend: reads the `wqxemu_model` core option, resolves that
  model's files under the frontend system directory, and starts without
  content. The core accepts `retro_load_game(NULL)` and ignores any content
  path the frontend passes.
- EmulatorJS: extracts the firmware ZIP into the wasm filesystem root and
  treats `/` as the system directory. The archive must contain exactly one
  model folder under `wqxemu/`; that folder selects the model. Zero or several
  model folders are rejected rather than guessed.

There is no auto-detection from dump sizes or file names in any frontend.

## Keyboard layouts (`keyboard.rs`)

The core's `keyboard.rs` defines the model-specific key matrices.
Each `KeyDef` carries a matrix position, a key-face label, and a PC key hint.
`HostKey` and `FrontendInputState` merge physical keyboard, RetroPad, and pointer
sources before updating the emulated matrix and pressed-key highlights.
The standalone app translates Gilrs gamepad buttons to `RetroPadButton`.
Both frontends sample the same RetroPad bindings through
`FrontendInputState::set_retropad`.

The standalone app and native libretro core both use `wqxemu-ui` to draw the
model's code skin, composite the live LCD, and hit-test the pictured keys.
Every model's shell lives in `wqxemu-ui/src/code_skin/` as its own module
(`nc1020.rs`, `pc1000.rs`, `cc800.rs`, `nc2000.rs`, `nc2600c.rs`, `nc3000.rs`,
`tc1000.rs`, `tc808.rs`, `tc800.rs`, `tc806.rs`, `cc100.rs` … `pc2300.rs`),
each exporting its own key geometry and drawing routine. The preview-only
models additionally carry their printed legends and, where the device needs
them, rotated key captions.
The native libretro core converts normalized
`RETRO_DEVICE_POINTER` coordinates to the shared canvas and switches between
the device framebuffer and the raw LCD using libretro video geometry. The
EmulatorJS build outputs the raw LCD for its own controls and player layout.

## Adding a new model

1. Add a variant to `MachineModel` in `machine.rs`.
2. Create `machines/<model>.rs` implementing `Machine`.
3. Register it in `machines::create_machine`.
4. Add the model to `from_name`, the `wqxemu_model` core option values, and the fixed file names in `RomFiles::for_model`.
5. Update the frontend documentation, CLI help, and core-info firmware metadata.
