// TC800 hardware machine implementation.
//
// The TC800 uses a 16-bit processor (unlike the 6502 family shared by the
// other models), a 160x80 LCD with 16 gray levels, 2.5MB NOR, 33MB NAND and
// a 128KB page12 NOR Flash. Its CPU, memory map, IO registers and keyboard
// matrix are independent, so this module implements a self-contained core
// behind the shared `Machine` interface. The shared 6502 `Cpu` owned by
// `Emulator` is left idle for this model.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

use crate::cpu::Cpu;
use crate::lcd::Lcd;
use crate::machine::{Machine, MachineModel, RomFiles};
use crate::save::SaveState;

const CPU_CLOCK_HZ: u64 = 51_609_600;
const FRAME_RATE: u32 = 30;
const CYCLES_PER_FRAME: u64 = CPU_CLOCK_HZ / FRAME_RATE as u64;
const AUDIO_QUEUE_MAX_SAMPLES: usize = 96_000;

const LCD_WIDTH: usize = 160;
const LCD_HEIGHT: usize = 80;
const LCD_RGBA_SIZE: usize = LCD_WIDTH * LCD_HEIGHT * 4;

const NOR_BYTE_SIZE: usize = 2_490_368;
const NOR_WORD_SIZE: usize = 1_245_184;
const NAND_BYTE_SIZE: usize = 34_603_008;
const PAGE12_BYTE_SIZE: usize = 131_072;
const PAGE12_WORD_SIZE: usize = 65_536;
const INT_RAM_WORDS: usize = 8_192;
const EXT_RAM_WORDS: usize = 131_072;
const IO_REG_WORDS: usize = 4_096;
const BATTERY_SETTINGS_WORDS: usize = 13;

const GPIO_MASKS: [u16; 4] = [0xF00F, 0x0E00, 0xFFFF, 0xFFFF];
const AUDIO_TIMER_A_RATES: [u64; 5] = [25_804_800, 201_600, 32_768, 8_192, 4_096];

impl Default for CpuState {
    fn default() -> Self {
        Self {
            irq_lines: [0; 8],
            regs: [0; 8],
            alt_regs: [0; 4],
            inst_count: 0,
            irq_enable: 0,
            fiq_enable: 0,
            nested_irq: 0,
            in_irq: 0,
            in_fiq: 0,
            sb: 0,
            aq: 0,
            fra: 0,
            fir_mov: 1,
            halted: 0,
            sec_bank: 0,
            pri: 8,
            sb_ext: [0; 2],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CpuState {
    irq_lines: [u8; 8],
    /// 0:SP, 1:R1, 2:R2, 3:R3, 4:R4, 5:BP, 6:SR, 7:PC
    regs: [u16; 8],
    alt_regs: [u16; 4],
    inst_count: u64,
    irq_enable: u8,
    fiq_enable: u8,
    nested_irq: u8,
    in_irq: u8,
    in_fiq: u8,
    /// Secondary register bank flag (SR bit 13).
    sb: u8,
    /// Division sign flag (SR bit 14).
    aq: u8,
    /// Fractional multiply mode (SR bit 12).
    fra: u8,
    /// FIR delay-line shift enable (SR bit 11).
    fir_mov: u8,
    halted: u8,
    sec_bank: u8,
    pri: u8,
    sb_ext: [u8; 2],
}

impl CpuState {
    fn reset(&mut self, reset_vector: u16) {
        *self = Self::default();
        self.regs[7] = reset_vector;
    }

    fn pc22(&self) -> u32 {
        ((u32::from(self.regs[6] & 0x3F)) << 16) | u32::from(self.regs[7])
    }

    fn set_pc22(&mut self, addr: u32) {
        self.regs[7] = addr as u16;
        self.regs[6] = (self.regs[6] & 0xFFC0) | (((addr >> 16) & 0x3F) as u16);
    }

    fn set_ds(&mut self, val: u16) {
        self.regs[6] = (self.regs[6] & 0x03FF) | ((val & 0x3F) << 10);
    }

    fn read_fr(&self) -> u16 {
        (u16::from(self.aq & 1) << 14)
            | (u16::from(self.sb & 1) << 13)
            | (u16::from(self.fra & 1) << 12)
            | (u16::from(self.fir_mov & 1) << 11)
            | (u16::from(self.sb_ext[self.sec_bank as usize & 1] & 0x0F) << 7)
            | (u16::from(self.fiq_enable & 1) << 6)
            | (u16::from(self.irq_enable & 1) << 5)
            | 0x0010
            | u16::from(self.pri & 0x0F)
    }

    fn write_fr(&mut self, val: u16) {
        self.aq = ((val >> 14) & 1) as u8;
        self.set_sb(((val >> 13) & 1) as u8);
        self.fra = ((val >> 12) & 1) as u8;
        self.fir_mov = ((val >> 11) & 1) as u8;
        self.sb_ext[self.sec_bank as usize & 1] = ((val >> 7) & 0x0F) as u8;
        self.fiq_enable = ((val >> 6) & 1) as u8;
        self.irq_enable = ((val >> 5) & 1) as u8;
        self.pri = (val & 0x0F) as u8;
    }

    fn set_sb(&mut self, new_sb: u8) {
        let new_sb = new_sb & 1;
        if self.sb != new_sb {
            for i in 0..4 {
                std::mem::swap(&mut self.regs[1 + i], &mut self.alt_regs[i]);
            }
            self.sb = new_sb;
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct AudioState {
    pcm_queue: std::collections::VecDeque<i16>,
    fifo: [[u16; 8]; 2],
    fifo_read_idx: [u32; 2],
    fifo_write_idx: [u32; 2],
    fifo_count: [u32; 2],
    timer_a_acc: u64,
    timer_b_acc: u64,
    sample_acc: u64,
    ch_ctrl: [u16; 2],
    ch_fifo_ctrl: [u16; 2],
    ch_dac: [u16; 2],
    timer_a_ctrl: u16,
    timer_a_preload: u16,
    timer_b_ctrl: u16,
    timer_b_preload: u16,
    global_ctrl: u16,
    beeper_level: u8,
}

impl AudioState {
    fn reset(&mut self) {
        *self = Self::default();
        for ch in 0..2 {
            self.fifo[ch].fill(0x8000);
            self.ch_dac[ch] = 0x8000;
        }
        self.global_ctrl = 0x4000;
    }

    fn read(&self, io_offset: u16) -> u16 {
        match io_offset {
            200 => self.timer_a_ctrl,
            202 => self.timer_a_preload,
            208 => self.timer_b_ctrl,
            210 => self.timer_b_preload,
            224 => self.global_ctrl,
            240 => self.ch_ctrl[0],
            241 => self.ch_dac[0],
            242 => {
                let cnt = self.fifo_count[0];
                (self.ch_fifo_ctrl[0] & 0x7FF0) | cnt as u16 | if cnt == 8 { 0x8000 } else { 0 }
            }
            248 => self.ch_ctrl[1],
            249 => self.ch_dac[1],
            250 => {
                let cnt = self.fifo_count[1];
                (self.ch_fifo_ctrl[1] & 0x7FF0) | cnt as u16 | if cnt == 8 { 0x8000 } else { 0 }
            }
            _ => 0xFFFF,
        }
    }

    fn write(&mut self, io_offset: u16, val: u16) {
        match io_offset {
            200 => {
                let old = self.timer_a_ctrl;
                let keep_irq = if (val as i16) < 0 { 0 } else { old & 0x8000 };
                self.timer_a_ctrl = keep_irq | (val & 0x7FFF);
                if ((old ^ val) & 0x200F) != 0 {
                    self.timer_a_acc = 0;
                }
            }
            202 => {
                self.timer_a_acc = 0;
                self.timer_a_preload = val;
            }
            208 => {
                self.timer_b_acc = 0;
                self.timer_b_ctrl = val & 0x7FFF;
            }
            210 => {
                self.timer_b_acc = 0;
                self.timer_b_preload = val;
            }
            224 => {
                self.global_ctrl = val;
                if (val & 0x0800) != 0 {
                    for ch in 0..2 {
                        self.fifo_read_idx[ch] = 0;
                        self.fifo_write_idx[ch] = 0;
                        self.fifo_count[ch] = 0;
                    }
                    self.global_ctrl = val & 0xF7FF;
                }
            }
            240 | 248 => {
                let ch = if io_offset == 248 { 1 } else { 0 };
                self.ch_ctrl[ch] = val & 0x7FFF;
            }
            241 | 249 => {
                let ch = if io_offset == 249 { 1 } else { 0 };
                if ((self.ch_ctrl[ch] >> 8) & 3) == 0 {
                    self.ch_dac[ch] = val;
                } else if self.fifo_count[ch] < 8 {
                    self.fifo[ch][(self.fifo_write_idx[ch] & 7) as usize] = val;
                    self.fifo_count[ch] += 1;
                    self.fifo_write_idx[ch] = (self.fifo_write_idx[ch] + 1) & 7;
                }
            }
            242 | 250 => {
                let ch = if io_offset == 250 { 1 } else { 0 };
                self.ch_fifo_ctrl[ch] = val & 0x00F0;
                if (val & 0x0100) != 0 {
                    self.fifo_read_idx[ch] = 0;
                    self.fifo_write_idx[ch] = 0;
                    self.fifo_count[ch] = 0;
                }
            }
            _ => {}
        }
    }

    fn advance(&mut self, cycles: u64) {
        if (self.timer_a_ctrl & 0x2000) != 0 {
            let sel = (self.timer_a_ctrl & 0x0F) as usize;
            if sel <= 4 {
                self.timer_a_acc = sat_add_u64(
                    self.timer_a_acc,
                    AUDIO_TIMER_A_RATES[sel].saturating_mul(cycles),
                );
                let threshold = (65536 - u64::from(self.timer_a_preload)) * CPU_CLOCK_HZ;
                if threshold > 0 && self.timer_a_acc >= threshold {
                    self.timer_a_ctrl |= 0x8000;
                    self.timer_a_acc %= threshold;
                }
            }
        }

        let mut rem = cycles;
        while rem > 0 {
            let to_sample = sat_sub_u64(CPU_CLOCK_HZ, self.sample_acc);
            let cyc_for_sample = to_sample.saturating_add(47_999) / 48_000;

            let tb_en = (self.timer_b_ctrl & 0x2000) != 0;
            let tb_rate = if (self.timer_b_ctrl & 8) != 0 {
                96_000
            } else {
                25_804_800
            };
            let tb_threshold = (65536 - u64::from(self.timer_b_preload)) * CPU_CLOCK_HZ;
            let mut cyc_for_tb = u64::MAX;
            if tb_en {
                let to_tb = sat_sub_u64(tb_threshold, self.timer_b_acc);
                cyc_for_tb = to_tb.saturating_add(tb_rate - 1) / tb_rate;
            }

            let mut step = rem.min(cyc_for_sample).min(cyc_for_tb);
            if step == 0 {
                step = 1;
            }
            self.sample_acc = sat_add_u64(self.sample_acc, step.saturating_mul(48_000));

            if tb_en && tb_threshold > 0 {
                self.timer_b_acc = sat_add_u64(self.timer_b_acc, sat_mul_u64(step, tb_rate));
                while self.timer_b_acc >= tb_threshold {
                    self.timer_b_acc -= tb_threshold;
                    for ch in 0..2 {
                        if (self.ch_ctrl[ch] & 0x2300) == 0x2300 {
                            let level_thresh = ((self.ch_fifo_ctrl[ch] >> 4) & 0x0F) as u32;
                            if self.fifo_count[ch] > 0 {
                                let s = self.fifo[ch][(self.fifo_read_idx[ch] & 7) as usize];
                                self.fifo_count[ch] -= 1;
                                self.fifo_read_idx[ch] = (self.fifo_read_idx[ch] + 1) & 7;
                                self.ch_dac[ch] = s;
                                if self.fifo_count[ch] <= level_thresh
                                    && (self.ch_ctrl[ch] & 0x4000) != 0
                                {
                                    self.ch_ctrl[ch] |= 0x8000;
                                }
                            } else if (self.ch_ctrl[ch] & 0x4000) != 0 {
                                self.ch_ctrl[ch] |= 0x8000;
                            }
                        }
                    }
                }
            }

            rem -= step;
            while self.sample_acc >= CPU_CLOCK_HZ {
                self.sample_acc -= CPU_CLOCK_HZ;
                let s0 = ((self.ch_dac[0] & 0xFFC0) ^ 0x8000) as i16 as i32;
                let s1 = ((self.ch_dac[1] & 0xFFC0) ^ 0x8000) as i16 as i32;
                let mut mixed = ((s0 + s1) >> 1) + if self.beeper_level != 0 { 8191 } else { 0 };
                mixed = mixed.clamp(-32768, 32767);
                let out_s = mixed as i16;
                if (self.pcm_queue.len() & !1) == AUDIO_QUEUE_MAX_SAMPLES {
                    self.pcm_queue.pop_front();
                    self.pcm_queue.pop_front();
                }
                self.pcm_queue.push_back(out_s);
                self.pcm_queue.push_back(out_s);
            }
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct UartState {
    rx_fifo: std::collections::VecDeque<u8>,
    rx_pending: std::collections::VecDeque<u8>,
    tx_fifo: std::collections::VecDeque<u8>,
    rx_period: u64,
    rx_timer: u64,
    tx_timer: u64,
    regs: [u16; 10],
    tx_busy: u8,
    tx_byte: u8,
}

impl UartState {
    fn reset(&mut self) {
        *self = Self::default();
        self.regs[4] = 0x0010;
    }

    fn refresh_status(&mut self) {
        self.regs[4] &= !0x0030;
        if self.rx_fifo.is_empty() {
            self.regs[4] |= 0x0010;
        }
        if self.tx_busy == 1 {
            self.regs[4] |= 0x0020;
        }
    }

    fn read(&mut self, reg_idx: u16) -> u16 {
        if reg_idx == 0 {
            let b = self.rx_fifo.pop_front().unwrap_or(0);
            self.refresh_status();
            return u16::from(b);
        }
        if reg_idx == 4 {
            self.refresh_status();
        }
        if reg_idx < 10 {
            self.regs[reg_idx as usize]
        } else {
            0
        }
    }

    fn write(&mut self, reg_idx: u16, val: u16) {
        if reg_idx == 0 {
            if self.tx_busy == 0 {
                self.tx_busy = 1;
                self.tx_byte = val as u8;
                self.tx_timer = 4480;
                self.refresh_status();
            }
            return;
        }
        if reg_idx < 10 {
            self.regs[reg_idx as usize] = val;
            if reg_idx == 4 {
                self.refresh_status();
            }
        }
    }

    fn advance(&mut self, cycles: u64) {
        if !self.rx_pending.is_empty() {
            let mut rem = cycles;
            while !self.rx_pending.is_empty() {
                if rem < self.rx_timer {
                    self.rx_timer -= rem;
                    break;
                }
                rem -= self.rx_timer;
                self.rx_timer = self.rx_period;
                if self.rx_fifo.len() < 64 {
                    let b = self.rx_pending.pop_front().unwrap();
                    self.rx_fifo.push_back(b);
                    self.refresh_status();
                }
            }
            if self.rx_pending.is_empty() {
                self.rx_timer = 0;
                self.rx_period = 0;
            }
        } else {
            self.rx_timer = 0;
            self.rx_period = 0;
        }

        if self.tx_busy == 1 {
            if self.tx_timer > cycles {
                self.tx_timer -= cycles;
            } else {
                self.tx_timer = 0;
                if self.tx_fifo.len() < 64 {
                    self.tx_fifo.push_back(self.tx_byte);
                    self.tx_busy = 0;
                }
                self.refresh_status();
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RtcState {
    sec_acc: u64,
    timer_acc: u64,
    sec: u16,
    min: u16,
    hour: u16,
    alarm_sec: u16,
    alarm_min: u16,
    alarm_hour: u16,
    ctrl: u16,
    status: u16,
    enable: u16,
    half_sec: u8,
}

impl Default for RtcState {
    fn default() -> Self {
        Self {
            sec_acc: 0,
            timer_acc: 0,
            sec: 0,
            min: 0,
            hour: 0,
            alarm_sec: 0,
            alarm_min: 0,
            alarm_hour: 0,
            ctrl: 0x8000,
            status: 0,
            enable: 0,
            half_sec: 0,
        }
    }
}

impl RtcState {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn read(&self, io_offset: u16) -> u16 {
        match io_offset {
            288 => self.sec,
            289 => self.min,
            290 => self.hour,
            292 => self.alarm_sec,
            293 => self.alarm_min,
            294 => self.alarm_hour,
            308 => self.ctrl,
            309 => self.status,
            310 => self.enable,
            _ => 0,
        }
    }

    fn write(&mut self, io_offset: u16, val: u16) {
        match io_offset {
            288 => self.sec = val & 63,
            289 => self.min = val & 63,
            290 => self.hour = val & 31,
            292 => self.alarm_sec = val & 63,
            293 => self.alarm_min = val & 63,
            294 => self.alarm_hour = val & 31,
            308 => {
                let old = self.ctrl;
                self.ctrl = val & 0x8707;
                if (val & 0x8200) == 0x8200 && (old & 0x8200) != 0x8200 {
                    self.sec_acc = 0;
                }
                if (val & 0x8100) == 0x8100 && ((old & 0x8100) != 0x8100 || ((old ^ val) & 7) != 0)
                {
                    self.timer_acc = 0;
                }
            }
            309 => self.status &= (!val) | 0xFAF0,
            310 => self.enable = val & 0x050F,
            _ => {}
        }
    }

    fn advance(&mut self, cycles: u64) {
        if (self.ctrl & 0x8200) == 0x8200 {
            self.sec_acc = sat_add_u64(self.sec_acc, cycles << 1);
            while self.sec_acc >= CPU_CLOCK_HZ {
                self.sec_acc -= CPU_CLOCK_HZ;
                self.half_sec ^= 1;
                if self.half_sec & 1 != 0 {
                    self.status |= 1;
                } else {
                    self.sec += 1;
                    if self.sec < 60 {
                        self.status |= 3;
                    } else {
                        self.sec = 0;
                        self.min += 1;
                        if self.min < 60 {
                            self.status |= 7;
                        } else {
                            self.min = 0;
                            self.hour = (self.hour + 1) % 24;
                            self.status |= 15;
                        }
                    }
                    if (self.ctrl & 0x0400) != 0
                        && self.hour == self.alarm_hour
                        && self.min == self.alarm_min
                        && self.sec == self.alarm_sec
                    {
                        self.status |= 0x0400;
                    }
                }
            }
        }
        if (self.ctrl & 0x8100) == 0x8100 {
            let shift = ((self.ctrl & 7) + 4) as u32;
            self.timer_acc = sat_add_u64(self.timer_acc, cycles << shift);
            if self.timer_acc >= CPU_CLOCK_HZ {
                self.status |= 0x0100;
                self.timer_acc %= CPU_CLOCK_HZ;
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct NandState {
    ctrl: u16,
    cmd_reg: u16,
    addr_reg: u16,
    write_reg: u16,
    read_trig: u16,
    #[serde(with = "BigArray")]
    page_buf: [u8; 528],
    page_addr: u32,
    write_count: u32,
    col_addr: u16,
    read_latch: u16,
    dirty_page: u8,
    op_error: u8,
    nand_dirty: u8,
    state: u8,
    addr_phase: u8,
    status_byte: u8,
}

impl Default for NandState {
    fn default() -> Self {
        Self {
            ctrl: 0,
            cmd_reg: 0,
            addr_reg: 0,
            write_reg: 0,
            read_trig: 0,
            page_buf: [0xFF; 528],
            page_addr: 0,
            write_count: 0,
            col_addr: 0,
            read_latch: 0xFFFF,
            dirty_page: 0,
            op_error: 0,
            nand_dirty: 0,
            state: 0,
            addr_phase: 0,
            status_byte: 0x40,
        }
    }
}

impl NandState {
    fn reset_controller(&mut self) {
        *self = Self::default();
    }

    fn address_byte(&mut self, byte: u8) {
        match self.state {
            1 | 3 => {
                if self.addr_phase == 0 {
                    self.col_addr = (self.col_addr & 0xFF00) | u16::from(byte);
                    self.addr_phase = 1;
                } else if self.addr_phase == 1 {
                    self.page_addr = u32::from(byte);
                    self.addr_phase = 2;
                } else if self.addr_phase == 2 {
                    self.page_addr |= u32::from(byte) << 8;
                    self.addr_phase = 3;
                    self.state = if self.state == 3 { 4 } else { 2 };
                } else if self.state == 3 {
                    self.op_error = 1;
                }
            }
            5 => {
                if self.addr_phase == 0 {
                    self.page_addr = u32::from(byte);
                    self.addr_phase = 1;
                } else if self.addr_phase == 1 {
                    self.page_addr |= u32::from(byte) << 8;
                    self.addr_phase = 2;
                    self.state = 6;
                } else {
                    self.op_error = 1;
                }
            }
            4 | 6 => self.op_error = 1,
            _ => {}
        }
    }

    fn read_byte(&mut self, nand_data: &[u8]) -> u8 {
        let mut out = 0xFF;
        if self.col_addr == 528 {
            self.page_addr += 1;
            self.col_addr = 0;
        }
        if self.col_addr <= 527 {
            let idx = (self.page_addr as usize) * 528 + self.col_addr as usize;
            if idx < nand_data.len() {
                out = nand_data[idx];
            }
        }
        self.col_addr = self.col_addr.saturating_add(1);
        out
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HardwareState {
    audio: AudioState,
    uart: UartState,
    rtc: RtcState,
    nand_ctrl: NandState,

    nor: Vec<u16>,
    nand: Vec<u8>,
    page12: Vec<u16>,
    int_ram: Vec<u16>,
    ext_ram: Vec<u16>,
    io_regs: Vec<u16>,

    page12_flash_state: u8,
    page12_dirty: u8,
    page12_write_count: u32,

    key_matrix: [u8; 8],
    gpio_buf: [u16; 4],
    gpio_dir: [u16; 4],
    gpio_attrib: [u16; 4],
    gpio_latch: [u16; 2],
    gpio_wake_armed: [u8; 2],

    timebase_acc: u64,
    timebase_ctrl: u16,
    bswap_input: u16,
    key_irq_pending: u8,

    initial_boot: u8,
    battery_settings_ready: u8,
    powered_off: u8,
    sync_datetime_pending: u8,
    reset_requested: u8,
    halt_requested: u8,

    staged_battery_valid: u16,
    staged_battery_words: [u16; BATTERY_SETTINGS_WORDS],

    lcd_rgba: Vec<u8>,
    #[serde(with = "BigArray")]
    aux_lcd: [u8; LCD_HEIGHT],
}

impl Default for HardwareState {
    fn default() -> Self {
        Self {
            audio: AudioState::default(),
            uart: UartState::default(),
            rtc: RtcState::default(),
            nand_ctrl: NandState::default(),
            nor: Vec::new(),
            nand: Vec::new(),
            page12: Vec::new(),
            int_ram: Vec::new(),
            ext_ram: Vec::new(),
            io_regs: Vec::new(),
            page12_flash_state: 0,
            page12_dirty: 0,
            page12_write_count: 0,
            key_matrix: [0; 8],
            gpio_buf: [0; 4],
            gpio_dir: [0; 4],
            gpio_attrib: [0; 4],
            gpio_latch: [0; 2],
            gpio_wake_armed: [0; 2],
            timebase_acc: 0,
            timebase_ctrl: 0,
            bswap_input: 0,
            key_irq_pending: 0,
            initial_boot: 1,
            battery_settings_ready: 0,
            powered_off: 0,
            sync_datetime_pending: 1,
            reset_requested: 0,
            halt_requested: 0,
            staged_battery_valid: 0,
            staged_battery_words: [0; BATTERY_SETTINGS_WORDS],
            lcd_rgba: vec![0xFF; LCD_RGBA_SIZE],
            aux_lcd: [0; LCD_HEIGHT],
        }
    }
}

fn sat_add_u64(a: u64, b: u64) -> u64 {
    a.saturating_add(b)
}

fn sat_mul_u64(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        a.saturating_mul(b)
    }
}

fn sat_sub_u64(a: u64, b: u64) -> u64 {
    a.saturating_sub(b)
}

fn clz32(x: u32) -> u32 {
    x.leading_zeros()
}

impl HardwareState {
    fn init_buffers(&mut self) {
        self.int_ram = vec![0; INT_RAM_WORDS];
        self.ext_ram = vec![0; EXT_RAM_WORDS];
        self.io_regs = vec![0xFFFF; IO_REG_WORDS];
        self.io_regs[0x0A0] = 0;
        self.io_regs[0x1F0] = 0;
        self.lcd_rgba = vec![0xFF; LCD_RGBA_SIZE];
        self.aux_lcd.fill(0);

        self.audio.reset();
        self.uart.reset();
        self.rtc.reset();
        self.nand_ctrl.reset_controller();

        self.page12_flash_state = 0;
        self.page12_dirty = 0;
        self.page12_write_count = 0;
        self.key_matrix.fill(0);
        self.gpio_buf.fill(0);
        self.gpio_dir.fill(0);
        self.gpio_attrib.fill(0);
        self.gpio_latch.fill(0);
        self.gpio_wake_armed.fill(0);

        self.timebase_acc = 0;
        self.timebase_ctrl = 0;
        self.bswap_input = 0;
        self.key_irq_pending = 0;
        self.initial_boot = 1;
        self.battery_settings_ready = 0;
        self.powered_off = 0;
        self.sync_datetime_pending = 1;
        self.reset_requested = 0;
        self.halt_requested = 0;
        self.staged_battery_valid = 0;
        self.staged_battery_words.fill(0);
    }

    fn reset_peripherals_for_reboot(&mut self) {
        self.io_regs.fill(0xFFFF);
        self.io_regs[0x0A0] = 0;
        self.io_regs[0x1F0] = 0;
        self.gpio_buf.fill(0);
        self.gpio_dir.fill(0);
        self.gpio_attrib.fill(0);
        self.gpio_latch.fill(0);
        self.gpio_wake_armed.fill(0);
        self.timebase_acc = 0;
        self.timebase_ctrl = 0;
        self.bswap_input = 0;
        self.key_irq_pending = 0;

        self.audio.reset();
        self.uart.reset();
        self.nand_ctrl.reset_controller();
        self.halt_requested = 0;
        self.page12_flash_state = 0;
        self.powered_off = 0;
        self.io_regs[6] &= !1;

        if (self.staged_battery_valid & 1) != 0 {
            self.staged_battery_valid = 0;
            for i in 0..BATTERY_SETTINGS_WORDS {
                self.int_ram[3068 + i] = self.staged_battery_words[i];
            }
        } else {
            self.staged_battery_valid = 0;
        }
    }

    fn compute_keypad_scan_cols(&self) -> u8 {
        let d = self.gpio_dir[2];
        let b = self.gpio_buf[2];
        let a = self.gpio_attrib[2];
        let active_rows = ((!(b ^ a) & d) | (b & !(a | d))) & 0xFF;
        let mut cols = 0u8;
        for (r, &row) in self.key_matrix.iter().enumerate() {
            if ((active_rows >> r) & 1) != 0 {
                cols |= row;
            }
        }
        cols
    }

    fn read_gpio_input(&self, port: usize) -> u16 {
        let cols = self.compute_keypad_scan_cols();
        let (ext_bits, input_mask) = match port {
            0 => (
                ((((u32::from(cols)) << 8) | u32::from(cols & 0x0F)) & 0x100F)
                    | (((u32::from(cols)) << 9) & 0xC000),
                0x2FF0u32,
            ),
            1 => ((u32::from(cols) << 2) & 0x0200, 0xFDFF),
            _ => (0, 0xFFFF),
        };
        let a = u32::from(self.gpio_attrib[port]);
        let b = u32::from(self.gpio_buf[port]);
        let d = u32::from(self.gpio_dir[port]);
        let in_val = (input_mask & (!a) & b) | ext_bits;
        let pins = ((!((a ^ b) ^ in_val) & d) ^ in_val) & u32::from(GPIO_MASKS[port]);
        pins as u16
    }

    fn update_beeper_from_port_b(&mut self) {
        let bit = ((self.gpio_dir[1] & !(self.gpio_buf[1] ^ self.gpio_attrib[1])) >> 11) & 1;
        self.audio.beeper_level = bit as u8;
    }

    fn sync_datetime_now(&mut self) {
        // Deterministic host date/time: use system local date via a small
        // civil-from-days conversion so boot shows a plausible clock.
        let (hour, min, sec, year_since_1900, month_0based, day_1based) = host_datetime();
        self.rtc.hour = hour % 24;
        self.rtc.min = min % 60;
        self.rtc.sec = sec % 60;
        self.rtc.half_sec = 0;
        self.rtc.sec_acc = 0;
        self.int_ram[3062] = year_since_1900;
        self.int_ram[3063] = month_0based;
        self.int_ram[3064] = day_1based;
        self.sync_datetime_pending = 0;
    }

    fn read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x3F_FFFF;
        if a < INT_RAM_WORDS as u32 {
            return self.int_ram[a as usize];
        }
        if (a & 0x3FF_000) == 0x007_000 {
            let io = (a - 0x7000) as u16;
            return self.read_io(io);
        }
        if (0x008_000..0x120_000).contains(&a) {
            let idx = a as usize;
            return if idx < self.nor.len() {
                self.nor[idx]
            } else {
                0xFFFF
            };
        }
        if (a & 0x3F_0000) == 0x12_0000 {
            self.page12_flash_state = 0;
            let off = (a - 0x12_0000) as usize;
            return if off < self.page12.len() {
                self.page12[off]
            } else {
                0xFFFF
            };
        }
        if (0x130_000..0x150_000).contains(&a) {
            return self.ext_ram[(a - 0x130_000) as usize];
        }
        0xFFFF
    }

    fn read_io(&mut self, io: u16) -> u16 {
        if io == 0x00A0 {
            let base = self.io_regs[0x0A0] & !0x0030;
            let ch0 = (self.audio.ch_ctrl[0] >> 11) & 0x0010;
            let ch1 = (self.audio.ch_ctrl[1] >> 10) & 0x0020;
            return base | ch0 | ch1;
        }
        if io == 0x00A1 {
            let rtc_en = self.rtc.enable & self.rtc.status;
            let b0 = u16::from((rtc_en & 0x000F) != 0);
            let b1 = (rtc_en >> 9) & 2;
            let b2 = (rtc_en >> 6) & 4;
            let b10 = if self.timebase_ctrl >= 0xC000 {
                0x0400
            } else {
                0
            };
            let b13 = (self.audio.timer_a_ctrl >> 2) & 0x2000;
            return b0 | b1 | b2 | b10 | b13;
        }
        if io == 0x00B2 {
            return self.timebase_ctrl;
        }
        if io == 0x01F0 {
            return self.io_regs[0x1F0];
        }
        if (0x0060..0x007C).contains(&io) {
            let port = ((io - 0x0060) >> 3) as usize;
            let reg = io & 7;
            return match reg {
                0 => self.read_gpio_input(port),
                1 => self.gpio_buf[port] & GPIO_MASKS[port],
                2 => self.gpio_dir[port] & GPIO_MASKS[port],
                3 => self.gpio_attrib[port] & GPIO_MASKS[port],
                4 if io < 0x0070 => {
                    let v = self.read_gpio_input(port);
                    self.gpio_latch[port] = v;
                    self.gpio_wake_armed[port] = 1;
                    v
                }
                _ => 0,
            };
        }
        if (0x0050..0x0056).contains(&io) {
            let sub = io - 0x0050;
            return match sub {
                0 => (if self.nand_ctrl.ctrl != 0 { 0x8000 } else { 0 }) | self.nand_ctrl.ctrl,
                5 => {
                    if self.nand_ctrl.state == 7 {
                        u16::from(self.nand_ctrl.status_byte)
                    } else {
                        self.nand_ctrl.read_latch
                    }
                }
                1 => self.nand_ctrl.cmd_reg,
                2 => self.nand_ctrl.addr_reg,
                3 => self.nand_ctrl.write_reg,
                4 => self.nand_ctrl.read_trig,
                _ => 0xFFFF,
            };
        }
        if (0x0100..0x010A).contains(&io) {
            return self.uart.read(io - 0x0100);
        }
        if (0x0120..0x0127).contains(&io) || (0x0134..0x0138).contains(&io) {
            return self.rtc.read(io);
        }
        if io == 200
            || io == 202
            || io == 208
            || io == 210
            || io == 224
            || (240..=242).contains(&io)
            || (248..=250).contains(&io)
        {
            return self.audio.read(io);
        }
        self.io_regs[io as usize]
    }

    fn nand_read_dma(&mut self) {
        let ram_lo = self.io_regs[896];
        let ram_hi = self.io_regs[897];
        let len_m1 = self.io_regs[898];
        let count = u32::from(len_m1) + 1;

        if (ram_hi == 19 || ram_hi == 20) && (u32::from(ram_lo) + count <= 65536) {
            let ext_idx = ((u32::from(ram_hi) << 16) | u32::from(ram_lo)) as usize - 0x130_000;
            if self.nand_ctrl.state == 2 && self.nand_ctrl.addr_phase == 3 {
                for i in 0..count as usize {
                    self.ext_ram[ext_idx + i] = u16::from(self.nand_ctrl.read_byte(&self.nand));
                }
            } else {
                for i in 0..count as usize {
                    self.ext_ram[ext_idx + i] = 0x00FF;
                }
            }
        }
        self.io_regs[902] |= 0x8000;
    }

    fn nand_write_dma(&mut self) {
        let ram_lo = self.io_regs[896];
        let ram_hi = self.io_regs[897];
        let len_m1 = self.io_regs[898];
        let count = u32::from(len_m1) + 1;

        let mut tmp = Vec::new();
        let mut valid_src = false;
        if ram_hi == 0 && (u32::from(ram_lo) + count <= INT_RAM_WORDS as u32) {
            for i in 0..count as usize {
                tmp.push(self.int_ram[ram_lo as usize + i] as u8);
            }
            valid_src = true;
        } else if (ram_hi == 19 || ram_hi == 20) && (u32::from(ram_lo) + count <= 65536) {
            let ext_idx = ((u32::from(ram_hi) << 16) | u32::from(ram_lo)) as usize - 0x130_000;
            for i in 0..count as usize {
                tmp.push(self.ext_ram[ext_idx + i] as u8);
            }
            valid_src = true;
        }

        if !valid_src || self.nand_ctrl.state != 4 {
            self.nand_ctrl.op_error = 1;
        } else {
            for &byte in &tmp {
                if (self.nand_ctrl.col_addr as usize) <= 527 {
                    let idx = self.nand_ctrl.col_addr as usize;
                    self.nand_ctrl.page_buf[idx] &= byte;
                    self.nand_ctrl.dirty_page = 1;
                    self.nand_ctrl.col_addr += 1;
                } else {
                    self.nand_ctrl.op_error = 1;
                }
            }
        }
        self.io_regs[901] |= 0x8000;
        self.io_regs[899] &= 0x7FFF;
    }

    fn write_word(&mut self, addr: u32, val: u16) {
        let a = addr & 0x3F_FFFF;
        if a < INT_RAM_WORDS as u32 {
            self.int_ram[a as usize] = val;
            if a == 3080 && val != 0 && (self.initial_boot & 1) == 0 {
                self.battery_settings_ready = 1;
            }
            return;
        }
        if (a & 0x3FF_000) == 0x007_000 {
            self.write_io((a - 0x7000) as u16, val);
            return;
        }
        if (a & 0x3F_0000) == 0x12_0000 {
            self.write_page12((a - 0x12_0000) as usize, val);
            return;
        }
        if (0x130_000..0x150_000).contains(&a) {
            self.ext_ram[(a - 0x130_000) as usize] = val;
        }
    }

    fn write_io(&mut self, io: u16, val: u16) {
        if io == 0x00A0 {
            if (val as i16) < 0 {
                self.io_regs[0x0A0] &= 0x7FFF;
                self.key_irq_pending = 0;
            }
            return;
        }
        if io == 0x00B2 {
            let old = self.timebase_ctrl;
            let mut next = (old & 0x9FFC) | (val & 0x6003);
            if (val & 0x8000) != 0 {
                next &= 0x7FFF;
            }
            self.timebase_ctrl = next;
            if ((next ^ old) & 0x2003) != 0 {
                self.timebase_acc = 0;
            }
            return;
        }
        if io == 0x01F0 {
            self.bswap_input = val;
            self.io_regs[0x1F0] = val.rotate_right(8);
            return;
        }
        if (0x0060..0x007C).contains(&io) {
            let port = ((io - 0x0060) >> 3) as usize;
            let reg = io & 7;
            if reg <= 3 {
                let masked = val & GPIO_MASKS[port];
                match reg {
                    0 | 1 => self.gpio_buf[port] = masked,
                    2 => self.gpio_dir[port] = masked,
                    3 => self.gpio_attrib[port] = masked,
                    _ => {}
                }
                if port == 1 {
                    self.update_beeper_from_port_b();
                }
            }
            return;
        }
        if (0x0050..0x0056).contains(&io) {
            self.write_nand_ctrl(io - 0x0050, val);
            return;
        }
        if (0x0100..0x010A).contains(&io) {
            self.uart.write(io - 0x0100, val);
            return;
        }
        if (0x0120..0x0127).contains(&io) || (0x0134..0x0138).contains(&io) {
            self.rtc.write(io, val);
            return;
        }
        if io == 200
            || io == 202
            || io == 208
            || io == 210
            || io == 224
            || (240..=242).contains(&io)
            || (248..=250).contains(&io)
        {
            self.audio.write(io, val);
            return;
        }

        self.io_regs[io as usize] = val;
        match io {
            0x0383 => {
                if (val & 0x8000) != 0 {
                    self.nand_write_dma();
                }
            }
            0x0384 => {
                if (val & 0x8000) != 0 {
                    self.nand_read_dma();
                    self.io_regs[0x0384] &= 0x7FFF;
                }
            }
            0x0385 | 0x0386 => {
                if (val & 0x8000) != 0 {
                    self.io_regs[io as usize] &= 0x7FFF;
                }
            }
            0x000C => {
                if val == 0x5005 {
                    if self.sync_datetime_pending == 1 {
                        self.sync_datetime_now();
                    }
                    self.halt_requested = 1;
                }
            }
            0x000D if val == 0x500A => {
                if self.initial_boot == 0 {
                    self.powered_off = 1;
                } else {
                    self.reset_requested = 1;
                    self.initial_boot = 0;
                    self.reset_peripherals_for_reboot();
                }
            }
            0x000D => {}
            _ => {}
        }
    }

    fn write_nand_ctrl(&mut self, sub: u16, val: u16) {
        match sub {
            0 => self.nand_ctrl.ctrl = val & 0x7FFF,
            1 => {
                let cmd = val as u8;
                self.nand_ctrl.cmd_reg = u16::from(cmd);
                self.nand_ctrl.read_latch = if (self.nand_ctrl.ctrl & 0x4000) != 0 {
                    0xFFFF
                } else {
                    0x00FF
                };
                let prev_state = self.nand_ctrl.state;
                match cmd {
                    0x00 | 0x01 | 0x50 => {
                        let col = if cmd == 0x00 {
                            0
                        } else if cmd == 0x01 {
                            256
                        } else {
                            512
                        };
                        self.nand_ctrl.page_addr = 0;
                        self.nand_ctrl.col_addr = col;
                        self.nand_ctrl.state = 1;
                        self.nand_ctrl.addr_phase = 0;
                    }
                    0x80 => {
                        self.nand_ctrl.page_buf.fill(0xFF);
                        self.nand_ctrl.dirty_page = 0;
                        let keep_col = prev_state == 1 && self.nand_ctrl.addr_phase == 0;
                        self.nand_ctrl.op_error = if keep_col { 0 } else { 1 };
                        if !keep_col {
                            self.nand_ctrl.col_addr = 0;
                        }
                        self.nand_ctrl.page_addr = 0;
                        self.nand_ctrl.state = 3;
                        self.nand_ctrl.addr_phase = 0;
                    }
                    0x10 => {
                        let mut st = 0x41;
                        let base = (self.nand_ctrl.page_addr as usize) * 528;
                        if base < self.nand.len()
                            && base + 528 <= self.nand.len()
                            && prev_state == 4
                            && self.nand_ctrl.addr_phase == 3
                            && (self.nand_ctrl.dirty_page & 1) != 0
                            && (self.nand_ctrl.op_error & 1) == 0
                        {
                            let mut changed = false;
                            for i in 0..528 {
                                let old_b = self.nand[base + i];
                                let new_b = old_b & self.nand_ctrl.page_buf[i];
                                self.nand[base + i] = new_b;
                                if new_b != old_b {
                                    changed = true;
                                }
                            }
                            st = 0x40;
                            if changed {
                                self.nand_ctrl.nand_dirty = 1;
                                self.nand_ctrl.write_count += 1;
                            }
                        }
                        self.nand_ctrl.status_byte = st;
                        self.nand_ctrl.page_buf.fill(0xFF);
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                        self.nand_ctrl.state = 0;
                        self.nand_ctrl.addr_phase = 0;
                    }
                    0x60 => {
                        self.nand_ctrl.page_buf.fill(0xFF);
                        self.nand_ctrl.col_addr = 0;
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                        self.nand_ctrl.page_addr = 0;
                        self.nand_ctrl.state = 5;
                        self.nand_ctrl.addr_phase = 0;
                    }
                    0xD0 => {
                        let mut st = 0x41;
                        if prev_state == 6
                            && self.nand_ctrl.addr_phase == 2
                            && self.nand_ctrl.op_error == 0
                        {
                            let blk_page = self.nand_ctrl.page_addr & 0x0FFF_FFE0;
                            let base = (blk_page as usize) * 528;
                            if base + 16896 <= self.nand.len() {
                                let changed =
                                    self.nand[base..base + 16896].iter().any(|&b| b != 0xFF);
                                self.nand[base..base + 16896].fill(0xFF);
                                if changed {
                                    self.nand_ctrl.nand_dirty = 1;
                                    self.nand_ctrl.write_count += 1;
                                }
                                st = 0x40;
                            }
                        }
                        self.nand_ctrl.state = 0;
                        self.nand_ctrl.addr_phase = 0;
                        self.nand_ctrl.status_byte = st;
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                    }
                    0x70 => {
                        if (3..=6).contains(&prev_state) {
                            self.nand_ctrl.status_byte = 0x41;
                        }
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                        self.nand_ctrl.state = 7;
                    }
                    0xFF => {
                        self.nand_ctrl.page_buf.fill(0xFF);
                        self.nand_ctrl.page_addr = 0;
                        self.nand_ctrl.col_addr = 0;
                        self.nand_ctrl.status_byte = 0x40;
                        self.nand_ctrl.state = 0;
                        self.nand_ctrl.addr_phase = 0;
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                    }
                    _ => {
                        self.nand_ctrl.page_buf.fill(0xFF);
                        self.nand_ctrl.status_byte = 0x41;
                        self.nand_ctrl.state = 0;
                        self.nand_ctrl.addr_phase = 0;
                        self.nand_ctrl.dirty_page = 0;
                        self.nand_ctrl.op_error = 0;
                    }
                }
            }
            2 => {
                self.nand_ctrl.addr_reg = val;
                self.nand_ctrl.address_byte(val as u8);
                if (self.nand_ctrl.ctrl & 0x4000) != 0 {
                    self.nand_ctrl.address_byte((val >> 8) as u8);
                }
            }
            3 => {
                let b = val as u8;
                self.nand_ctrl.write_reg = u16::from(b);
                if self.nand_ctrl.state != 4 {
                    self.nand_ctrl.status_byte = 0x41;
                    self.nand_ctrl.op_error = 1;
                    return;
                }
                if (self.nand_ctrl.col_addr as usize) > 527 {
                    self.nand_ctrl.op_error = 1;
                    return;
                }
                let idx = self.nand_ctrl.col_addr as usize;
                self.nand_ctrl.page_buf[idx] &= b;
                self.nand_ctrl.dirty_page = 1;
                self.nand_ctrl.col_addr += 1;
            }
            4 => {
                self.nand_ctrl.read_trig = val;
                if self.nand_ctrl.state == 2 && self.nand_ctrl.addr_phase == 3 {
                    let lo = self.nand_ctrl.read_byte(&self.nand);
                    self.nand_ctrl.read_latch = u16::from(lo);
                    if (self.nand_ctrl.ctrl & 0x4000) != 0 {
                        let hi = self.nand_ctrl.read_byte(&self.nand);
                        self.nand_ctrl.read_latch = (u16::from(hi) << 8) | u16::from(lo);
                    }
                } else {
                    self.nand_ctrl.read_latch = if (self.nand_ctrl.ctrl & 0x4000) != 0 {
                        0xFFFF
                    } else {
                        0x00FF
                    };
                }
            }
            _ => {}
        }
    }

    fn write_page12(&mut self, off: usize, val: u16) {
        if off >= self.page12.len() {
            return;
        }
        let st = self.page12_flash_state;
        if val == 0x00F0 && st != 6 {
            self.page12_flash_state = 0;
            return;
        }
        match st {
            0 => self.page12_flash_state = u8::from(off == 0x0555 && val == 0x00AA),
            1 => {
                if off == 0x02AA && val == 0x0055 {
                    self.page12_flash_state = 2;
                } else {
                    self.page12_flash_state = u8::from(off == 0x0555 && val == 0x00AA);
                }
            }
            2 => {
                if off == 0x0555 && val == 0x00A0 {
                    self.page12_flash_state = 6;
                } else if off == 0x0555 && val == 0x0080 {
                    self.page12_flash_state = 3;
                } else if off == 0x0555 && val == 0x00AA {
                    self.page12_flash_state = 1;
                } else {
                    self.page12_flash_state = 0;
                }
            }
            3 => self.page12_flash_state = u8::from(off == 0x0555 && val == 0x00AA) * 4,
            4 => {
                if off == 0x02AA && val == 0x0055 {
                    self.page12_flash_state = 5;
                } else {
                    self.page12_flash_state = u8::from(off == 0x0555 && val == 0x00AA);
                }
            }
            5 => {
                if val == 0x0030 {
                    let sec_base = off & 0x8000;
                    let changed = self.page12[sec_base..sec_base + 32768]
                        .iter()
                        .any(|&w| w != 0xFFFF);
                    if changed {
                        self.page12[sec_base..sec_base + 32768].fill(0xFFFF);
                        self.page12_dirty = 1;
                        self.page12_write_count += 1;
                    }
                    self.page12_flash_state = 0;
                } else {
                    self.page12_flash_state = u8::from(off == 0x0555 && val == 0x00AA);
                }
            }
            6 => {
                let old_w = self.page12[off];
                let new_w = old_w & val;
                if new_w != old_w {
                    self.page12[off] = new_w;
                    self.page12_dirty = 1;
                    self.page12_write_count += 1;
                }
                self.page12_flash_state = 0;
            }
            _ => self.page12_flash_state = 0,
        }
    }

    fn advance_cycles(&mut self, cycles: u64) {
        self.rtc.advance(cycles);
        self.audio.advance(cycles);
        self.uart.advance(cycles);
        if (self.timebase_ctrl & 0x2000) != 0 {
            let shift = ((self.timebase_ctrl & 3) + 7) as u32;
            self.timebase_acc = sat_add_u64(self.timebase_acc, cycles << shift);
            if self.timebase_acc >= CPU_CLOCK_HZ {
                self.timebase_ctrl |= 0x8000;
                self.timebase_acc %= CPU_CLOCK_HZ;
            }
        }
    }

    fn is_grayscale_mode(&self) -> bool {
        self.io_regs.len() > 0x189 && (self.io_regs[0x189] & 4) != 0
    }

    fn render_lcd(&mut self) {
        if self.powered_off != 0 {
            self.lcd_rgba.fill(0xFF);
            self.aux_lcd.fill(0);
            return;
        }
        let gray4 = self.is_grayscale_mode();
        if gray4 {
            const WORDS_PER_ROW: usize = 40;
            for y in 0..LCD_HEIGHT {
                let row_off = y * WORDS_PER_ROW;
                let w0_idx = 0x8000 | row_off;
                self.aux_lcd[y] =
                    u8::from(w0_idx < self.ext_ram.len() && self.ext_ram[w0_idx] > 0x0FFF);
                let dst = y * LCD_WIDTH * 4;
                self.lcd_rgba[dst] = 255;
                self.lcd_rgba[dst + 1] = 255;
                self.lcd_rgba[dst + 2] = 255;
                self.lcd_rgba[dst + 3] = 255;
                for x in 1..LCD_WIDTH {
                    let w_idx = 0x8000 + row_off + (x >> 2);
                    let word = if w_idx < self.ext_ram.len() {
                        self.ext_ram[w_idx]
                    } else {
                        0
                    };
                    let shift = ((!x) & 3) << 2;
                    let nib = (word >> shift) & 0x0F;
                    let gray = 255 - (nib * 17) as u8;
                    let p = dst + x * 4;
                    self.lcd_rgba[p] = gray;
                    self.lcd_rgba[p + 1] = gray;
                    self.lcd_rgba[p + 2] = gray;
                    self.lcd_rgba[p + 3] = 255;
                }
            }
        } else {
            const WORDS_PER_ROW: usize = 10;
            for y in 0..LCD_HEIGHT {
                let row_off = y * WORDS_PER_ROW;
                let w0_idx = 0x8000 | row_off;
                self.aux_lcd[y] =
                    u8::from(w0_idx < self.ext_ram.len() && (self.ext_ram[w0_idx] & 0x8000) != 0);
                let dst = y * LCD_WIDTH * 4;
                self.lcd_rgba[dst] = 255;
                self.lcd_rgba[dst + 1] = 255;
                self.lcd_rgba[dst + 2] = 255;
                self.lcd_rgba[dst + 3] = 255;
                for x in 1..LCD_WIDTH {
                    let w_idx = 0x8000 + row_off + (x >> 4);
                    let word = if w_idx < self.ext_ram.len() {
                        self.ext_ram[w_idx]
                    } else {
                        0
                    };
                    let shift = (!x) & 15;
                    let gray = if ((word >> shift) & 1) != 0 { 0 } else { 255 };
                    let p = dst + x * 4;
                    self.lcd_rgba[p] = gray;
                    self.lcd_rgba[p + 1] = gray;
                    self.lcd_rgba[p + 2] = gray;
                    self.lcd_rgba[p + 3] = 255;
                }
            }
        }
    }

    fn set_key_matrix_raw(&mut self, next_matrix: [u8; 8]) {
        let old_matrix = self.key_matrix;
        self.key_matrix = next_matrix;
        if old_matrix == next_matrix {
            return;
        }
        if self.powered_off != 0 {
            const WAKE_ROWS: [usize; 7] = [0, 1, 2, 3, 4, 5, 7];
            for r in WAKE_ROWS {
                if (next_matrix[r] & 1) != 0 {
                    self.reset_requested = 1;
                    self.powered_off = 0;
                    let mask = 1u16 << r;
                    self.gpio_attrib[2] = mask;
                    self.gpio_dir[2] = mask;
                    self.gpio_buf[2] = mask;
                    self.io_regs[0x0A0] |= 0x8000;
                    self.io_regs[6] &= !0x001F;
                    return;
                }
            }
            return;
        }
        let mut old_cols = 0u8;
        let mut new_cols = 0u8;
        for i in 0..8 {
            old_cols |= old_matrix[i];
            new_cols |= next_matrix[i];
        }
        let map_a = |c: u8| -> u32 {
            ((((u32::from(c)) << 8) | u32::from(c)) & 0x100F) | (((u32::from(c)) << 9) & 0xC000)
        };
        let mut trigger = self.gpio_wake_armed[0] != 0
            && ((map_a(new_cols) ^ map_a(old_cols)) & !u32::from(self.gpio_dir[0])) != 0;
        if !trigger && self.gpio_wake_armed[1] == 1 {
            trigger =
                ((u32::from(new_cols ^ old_cols) << 2) & !u32::from(self.gpio_dir[1]) & 0x0200)
                    != 0;
        }
        if trigger {
            self.key_irq_pending = 1;
            self.gpio_wake_armed[0] = 0;
            self.gpio_wake_armed[1] = 0;
            self.io_regs[0x0A0] |= 0x8000;
        }
    }
}

/// Deterministic host date/time for the TC800 RTC synchronization.
fn host_datetime() -> (u16, u16, u16, u16, u16, u16) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        + 8 * 3600; // China Standard Time
    let days = (secs / 86400) as i64;
    let sod = secs % 86400;
    let hour = (sod / 3600) as u16;
    let min = ((sod / 60) % 60) as u16;
    let second = (sod % 60) as u16;

    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    (
        hour,
        min,
        second,
        (y - 1900) as u16,
        (m - 1) as u16,
        d as u16,
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MachineStatus {
    #[default]
    Running = 0,
    Halted = 1,
    PoweredOff = 2,
    Faulted = 4,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Tc800Snapshot {
    cpu: CpuState,
    hw_small: HardwareSmall,
    total_cycles: u64,
    nor_fingerprint: u64,
}

/// Compact hardware state that fits within the 1MiB libretro save-state
/// buffer. Large Flash images (NOR/NAND/page12) are kept by persistent sessions.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct HardwareSmall {
    audio: AudioState,
    uart: UartState,
    rtc: RtcState,
    nand_ctrl: NandState,
    int_ram: Vec<u16>,
    ext_ram: Vec<u16>,
    io_regs: Vec<u16>,
    page12_flash_state: u8,
    page12_dirty: u8,
    page12_write_count: u32,
    key_matrix: [u8; 8],
    gpio_buf: [u16; 4],
    gpio_dir: [u16; 4],
    gpio_attrib: [u16; 4],
    gpio_latch: [u16; 2],
    gpio_wake_armed: [u8; 2],
    timebase_acc: u64,
    timebase_ctrl: u16,
    bswap_input: u16,
    key_irq_pending: u8,
    initial_boot: u8,
    battery_settings_ready: u8,
    powered_off: u8,
    sync_datetime_pending: u8,
    reset_requested: u8,
    halt_requested: u8,
    staged_battery_valid: u16,
    staged_battery_words: [u16; BATTERY_SETTINGS_WORDS],
    #[serde(with = "BigArray")]
    aux_lcd: [u8; LCD_HEIGHT],
}

/// TC800 hardware machine.
#[derive(Serialize, Deserialize)]
pub struct Tc800Machine {
    hw: HardwareState,
    cpu: CpuState,
    nor_fingerprint: u64,
    total_cycles: u64,
    #[serde(skip)]
    status: MachineStatus,
    #[serde(skip)]
    last_error: String,
    lcd: Lcd,
    key_matrix: [u8; 8],
}

impl Default for Tc800Machine {
    fn default() -> Self {
        Self {
            hw: HardwareState::default(),
            cpu: CpuState::default(),
            nor_fingerprint: 0,
            total_cycles: 0,
            status: MachineStatus::Running,
            last_error: String::new(),
            lcd: Lcd::new(),
            key_matrix: [0; 8],
        }
    }
}

impl Tc800Machine {
    pub fn new(files: &RomFiles) -> Result<Self> {
        let mut machine = Self::default();
        machine.load_rom(files)?;
        Ok(machine)
    }

    fn load_rom(&mut self, files: &RomFiles) -> Result<()> {
        if let Some(nor_path) = &files.nor {
            let nor = std::fs::read(nor_path)
                .with_context(|| format!("Failed to read TC800 NOR: {}", nor_path.display()))?;
            if nor.len() != NOR_BYTE_SIZE {
                anyhow::bail!("invalid TC800 NOR size (expected {NOR_BYTE_SIZE} bytes)");
            }
            self.nor_fingerprint = fnv1a_64(&nor);
            self.hw.nor = nor
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from(c[0]) | (u16::from(c[1]) << 8))
                .collect();
        } else {
            self.hw.nor = vec![0xFFFF; NOR_WORD_SIZE];
        }
        if let Some(nand_path) = &files.nand {
            let nand = std::fs::read(nand_path)
                .with_context(|| format!("Failed to read TC800 NAND: {}", nand_path.display()))?;
            if nand.len() != NAND_BYTE_SIZE {
                anyhow::bail!("invalid TC800 NAND size (expected {NAND_BYTE_SIZE} bytes)");
            }
            self.hw.nand = nand;
        } else {
            self.hw.nand = vec![0xFF; NAND_BYTE_SIZE];
        }
        if let Some(p12_path) = &files.page12 {
            let p12 = std::fs::read(p12_path)
                .with_context(|| format!("Failed to read TC800 page12: {}", p12_path.display()))?;
            if p12.len() != PAGE12_BYTE_SIZE {
                anyhow::bail!("invalid TC800 page12 size (expected {PAGE12_BYTE_SIZE} bytes)");
            }
            self.hw.page12 = p12
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from(c[0]) | (u16::from(c[1]) << 8))
                .collect();
        } else {
            self.hw.page12 = vec![0xFF; PAGE12_WORD_SIZE];
        }
        self.hw.init_buffers();
        self.reset();
        Ok(())
    }

    fn reset(&mut self) {
        let mut saved_batt = [0u16; BATTERY_SETTINGS_WORDS];
        let mut has_batt = false;
        if self.hw.initial_boot == 1 {
            if (self.hw.staged_battery_valid & 1) != 0 {
                saved_batt = self.hw.staged_battery_words;
                has_batt = true;
            }
        } else if self.hw.int_ram.len() > 3080 {
            saved_batt.copy_from_slice(&self.hw.int_ram[3068..3081]);
            has_batt = true;
        }
        self.hw.init_buffers();
        if has_batt {
            self.hw.staged_battery_valid = 1;
            self.hw.staged_battery_words = saved_batt;
        }
        let reset_vec = if self.hw.nor.len() > 65527 {
            self.hw.nor[65527]
        } else {
            0xFFFF
        };
        self.cpu.reset(reset_vec);
        self.total_cycles = 0;
        self.status = MachineStatus::Running;
        self.last_error.clear();
        self.render_lcd();
    }

    fn apply_reset_if_requested(&mut self) {
        if self.hw.reset_requested == 0 {
            return;
        }
        self.hw.reset_requested = 0;
        let reset_vec = if self.hw.nor.len() > 65527 {
            self.hw.nor[65527]
        } else {
            0xFFFF
        };
        self.cpu.reset(reset_vec);
        self.status = if self.hw.powered_off != 0 {
            MachineStatus::PoweredOff
        } else {
            MachineStatus::Running
        };
    }

    fn update_irq_lines(&mut self) {
        let aud_irq = (self.hw.audio.ch_ctrl[0] | self.hw.audio.ch_ctrl[1]) & 0x8000;
        let rtc_en = self.hw.rtc.enable & self.hw.rtc.status;
        let irq0 = u8::from(aud_irq != 0);
        let irq4 = u8::from(self.hw.audio.timer_a_ctrl >= 0xC000);
        let irq5 = self.hw.key_irq_pending & 1;
        let irq6 = u8::from((rtc_en & 0x0100) != 0 || self.hw.timebase_ctrl >= 0xC000);
        let irq7 = u8::from((rtc_en & 0x040F) != 0);
        self.cpu.irq_lines = [irq0, 0, 0, 0, irq4, irq5, irq6, irq7];
    }

    fn run_cycles(&mut self, max_cycles: u64) -> u64 {
        if max_cycles == 0
            || (self.status != MachineStatus::Running && self.status != MachineStatus::Halted)
        {
            return 0;
        }
        let start_cycles = self.total_cycles;
        let mut last_powered_off = self.hw.powered_off;

        while self.total_cycles - start_cycles < max_cycles {
            self.apply_reset_if_requested();
            last_powered_off = self.hw.powered_off;
            if self.hw.powered_off != 0 {
                self.status = MachineStatus::PoweredOff;
                break;
            }
            self.update_irq_lines();

            if self.cpu.halted == 1 {
                let any_pending = (self.cpu.irq_lines[0]
                    | self.cpu.irq_lines[4]
                    | self.cpu.irq_lines[5]
                    | self.cpu.irq_lines[6]
                    | self.cpu.irq_lines[7])
                    != 0;
                if !any_pending {
                    let mut jump = (max_cycles - (self.total_cycles - start_cycles)).min(50400);
                    if jump == 0 {
                        jump = 1;
                    }
                    self.hw.advance_cycles(jump);
                    self.status = MachineStatus::Halted;
                    self.total_cycles += jump;
                    continue;
                }
                let mut cycles = 1u32;
                if self.cpu.irq_enable == 1 && (self.cpu.in_irq != 1 || self.cpu.nested_irq == 1) {
                    for i in 0..8 {
                        if self.cpu.irq_lines[i] == 1 && (i as u8) < self.cpu.pri {
                            self.enter_irq(i as u8);
                            cycles = 8;
                            break;
                        }
                    }
                }
                self.hw.advance_cycles(u64::from(cycles));
                if self.hw.halt_requested != 0 {
                    self.hw.halt_requested = 0;
                    self.cpu.halted = 1;
                }
                self.total_cycles += u64::from(cycles);
                self.status = if self.cpu.halted == 1 {
                    MachineStatus::Halted
                } else {
                    MachineStatus::Running
                };
                continue;
            }

            let mut cycles = 1u32;
            match self.step_cpu(&mut cycles) {
                Ok(()) => {}
                Err(err) => {
                    self.last_error = err;
                    self.status = MachineStatus::Faulted;
                    break;
                }
            }
            if cycles < 1 {
                cycles = 1;
            }
            self.hw.advance_cycles(u64::from(cycles));
            if self.hw.halt_requested != 0 {
                self.hw.halt_requested = 0;
                self.cpu.halted = 1;
            }
            self.total_cycles += u64::from(cycles);
            self.status = if self.cpu.halted == 1 {
                MachineStatus::Halted
            } else {
                MachineStatus::Running
            };
        }
        self.apply_reset_if_requested();
        if self.hw.powered_off != 0 {
            self.status = MachineStatus::PoweredOff;
        } else if last_powered_off != 0 && self.hw.powered_off == 0 {
            self.status = MachineStatus::Running;
        }
        self.render_lcd();
        self.total_cycles - start_cycles
    }

    fn render_lcd(&mut self) {
        self.hw.render_lcd();
        self.lcd.set_rgba_override(self.hw.lcd_rgba.clone());
    }

    fn drain_audio_interleaved(&mut self, out: &mut Vec<i16>, max_frames: usize) {
        let frames = self.hw.audio.pcm_queue.len() / 2;
        let take = frames.min(max_frames);
        for _ in 0..take {
            out.push(self.hw.audio.pcm_queue.pop_front().unwrap_or(0));
            out.push(self.hw.audio.pcm_queue.pop_front().unwrap_or(0));
        }
    }

    fn fetch_extension(&mut self) -> u16 {
        let addr = self.cpu.pc22();
        let w = self.hw.read_word(addr);
        self.cpu.set_pc22(addr + 1);
        w
    }

    fn enter_irq(&mut self, irq_num: u8) {
        let prev_bank = self.cpu.sec_bank;
        self.cpu.sec_bank = 1;
        self.cpu.sb_ext[prev_bank as usize & 1] &= 0x0F;

        let sp = self.cpu.regs[0];
        self.hw.write_word(u32::from(sp), self.cpu.regs[7]);
        self.hw
            .write_word(u32::from(sp.wrapping_sub(1)), self.cpu.regs[6]);
        let sp2 = sp.wrapping_sub(2);
        self.cpu.regs[0] = sp2;

        if self.cpu.nested_irq != 0 {
            let fr = self.cpu.read_fr();
            self.hw.write_word(u32::from(sp2), fr);
            self.cpu.pri = irq_num;
            self.cpu.regs[0] = sp.wrapping_sub(3);
        }
        self.cpu.in_irq = 1;
        let vec = self.hw.read_word(0xFFF8 + u32::from(irq_num));
        self.cpu.halted = 0;
        self.cpu.regs[6] = 0;
        self.cpu.regs[7] = vec;
    }

    fn software_break(&mut self) {
        let sp = self.cpu.regs[0];
        self.hw.write_word(u32::from(sp), self.cpu.regs[7]);
        self.hw
            .write_word(u32::from(sp.wrapping_sub(1)), self.cpu.regs[6]);
        self.cpu.regs[0] = sp.wrapping_sub(2);
        let vec = if self.hw.nor.len() >= 65526 {
            self.hw.nor[65525]
        } else {
            0xFFFF
        };
        self.cpu.regs[6] = 0;
        self.cpu.regs[7] = vec;
    }

    fn call_register(&mut self) {
        let sp = self.cpu.regs[0];
        let sr = self.cpu.regs[6];
        self.hw.write_word(u32::from(sp), self.cpu.regs[7]);
        self.hw.write_word(u32::from(sp.wrapping_sub(1)), sr);
        self.cpu.regs[0] = sp.wrapping_sub(2);
        self.cpu.regs[7] = self.cpu.regs[3];
        self.cpu.regs[6] = (sr & 0xFFC0) | (self.cpu.regs[4] & 0x003F);
    }

    fn divs_step(&mut self) {
        let r2 = self.cpu.regs[2];
        let addend = if self.cpu.aq != 0 {
            r2.wrapping_neg()
        } else {
            r2
        };
        let sum = u32::from(addend) + u32::from(self.cpu.regs[4]);
        self.cpu.aq = ((sum >> 15) & 1) as u8;
        let r3_shl = u32::from(self.cpu.regs[3]) << 1;
        let qbit = u32::from((sum as i16) >= 0);
        self.cpu.regs[3] = (r3_shl | qbit) as u16;
        self.cpu.regs[4] = ((r3_shl | (sum << 17)) >> 16) as u16;
    }

    fn divq_step(&mut self) {
        let r2 = self.cpu.regs[2];
        let addend = if self.cpu.aq != 0 {
            r2.wrapping_neg()
        } else {
            r2
        };
        let sum = u32::from(self.cpu.regs[4]) + u32::from(addend);
        self.cpu.aq = ((sum >> 15) & 1) as u8;
        let r3_shl = u32::from(self.cpu.regs[3]) << 1;
        let qbit = u32::from((sum as i16) >= 0);
        self.cpu.regs[3] = (r3_shl | qbit) as u16;
        self.cpu.regs[4] = ((r3_shl | (sum << 17)) >> 16) as u16;
    }

    fn execute_branch(&mut self, ins: u16) -> u32 {
        let sr = self.cpu.regs[6];
        let c = (sr & 0x0040) != 0;
        let s = (sr & 0x0080) != 0;
        let z = (sr & 0x0100) != 0;
        let n = (sr & 0x0200) != 0;
        let take = match (ins >> 12) & 0x0F {
            0 => !c,
            1 => c,
            2 => !s,
            3 => s,
            4 => !z,
            5 => z,
            6 => !n,
            7 => n,
            8 => !c || z,
            9 => c && !z,
            10 => s || z,
            11 => !s && !z,
            12 => n == s,
            13 => n != s,
            14 => true,
            _ => false,
        };
        if !take {
            return 2;
        }
        let disp = u32::from(ins & 0x3F);
        let cur = u64::from(self.cpu.pc22());
        let next = if (ins & 0x40) != 0 {
            cur.saturating_sub(u64::from(disp))
        } else {
            cur + u64::from(disp)
        };
        self.cpu.set_pc22(next as u32);
        4
    }

    fn alu_op(
        &mut self,
        op: u8,
        a: u16,
        b: u16,
        update_flags: bool,
    ) -> Result<(bool, u16), String> {
        let set_zn = |cpu: &mut CpuState, r: u16| {
            if !update_flags {
                return;
            }
            let mut sr = cpu.regs[6] & 0xFCFF;
            if (r & 0x8000) != 0 {
                sr |= 0x0200;
            }
            if r == 0 {
                sr |= 0x0100;
            }
            cpu.regs[6] = sr;
        };
        let set_nzsc = |cpu: &mut CpuState, res: u32, lhs: u16, rhs: u16| {
            if !update_flags {
                return;
            }
            let mut sr = cpu.regs[6] & 0xFC3F;
            let carry = (res >> 16) & 1;
            let xor_sign = ((u32::from(lhs) ^ u32::from(rhs)) >> 15) & 1;
            if carry != xor_sign {
                sr |= 0x0080;
            }
            let r16 = res as u16;
            if (r16 & 0x8000) != 0 {
                sr |= 0x0200;
            } else if r16 == 0 {
                sr |= 0x0100;
            }
            if carry != 0 {
                sr |= 0x0040;
            }
            cpu.regs[6] = sr;
        };

        Ok(match op {
            0 => {
                let res = u32::from(a) + u32::from(b);
                set_nzsc(&mut self.cpu, res, a, b);
                (true, res as u16)
            }
            1 => {
                let c = u32::from((self.cpu.regs[6] >> 6) & 1);
                let res = u32::from(a) + u32::from(b) + c;
                set_nzsc(&mut self.cpu, res, a, b);
                (true, res as u16)
            }
            2 | 4 => {
                let nb = !b;
                let res = u32::from(a) + u32::from(nb) + 1;
                set_nzsc(&mut self.cpu, res, a, nb);
                if op == 4 {
                    (false, 0)
                } else {
                    (true, res as u16)
                }
            }
            3 => {
                let nb = !b;
                let c = u32::from((self.cpu.regs[6] >> 6) & 1);
                let res = u32::from(a) + u32::from(nb) + c;
                set_nzsc(&mut self.cpu, res, a, nb);
                (true, res as u16)
            }
            6 => {
                let res = b.wrapping_neg();
                set_zn(&mut self.cpu, res);
                (true, res)
            }
            8 => {
                let res = a ^ b;
                set_zn(&mut self.cpu, res);
                (true, res)
            }
            9 => {
                set_zn(&mut self.cpu, b);
                (true, b)
            }
            10 => {
                let res = a | b;
                set_zn(&mut self.cpu, res);
                (true, res)
            }
            11 | 12 => {
                let res = a & b;
                set_zn(&mut self.cpu, res);
                if op == 12 {
                    (false, 0)
                } else {
                    (true, res)
                }
            }
            13 => (false, 0),
            _ => return Err(format!("invalid ALU op {op}")),
        })
    }

    fn execute_muls(&mut self, ins: u16, is_signed: bool, ext_len: bool) -> Result<u32, String> {
        let ra = ((ins >> 9) & 7) as usize;
        let rb = (ins & 7) as usize;
        let valid_ptr = |r: usize| r <= 5 && ((1u32 << r) & 38) != 0;
        if !valid_ptr(ra) || !valid_ptr(rb) || ra == rb {
            return Err(format!("invalid MULS opcode 0x{ins:04X}"));
        }
        let addr_a = self.cpu.regs[ra];
        let addr_b = self.cpu.regs[rb];
        let len_field = u32::from((ins >> 3) & 7);
        let count = if ext_len {
            len_field | 8
        } else if len_field != 0 {
            len_field
        } else {
            16
        };
        let mut history = [0u16; 16];
        let mut acc = 0i64;
        let fra = u32::from(self.cpu.fra & 1);
        for (i, slot) in history.iter_mut().enumerate().take(count as usize) {
            let wa = self.hw.read_word(u32::from(addr_a.wrapping_add(i as u16)));
            let wb = self.hw.read_word(u32::from(addr_b.wrapping_add(i as u16)));
            *slot = wa;
            let prod = if is_signed {
                i64::from(wa as i16) * i64::from(wb as i16)
            } else {
                i64::from(wa) * i64::from(wb as i16)
            };
            acc += prod << fra;
        }
        let uacc = acc as u64;
        let ext4 = ((uacc >> 32) & 0x0F) as u8;
        self.cpu.sb_ext[self.cpu.sec_bank as usize & 1] = ext4;
        let bit31 = (uacc & 0x8000_0000) != 0;
        let expected_ext = if bit31 { 15 } else { 0 };
        let mut sr = self.cpu.regs[6] & 0xFF7F;
        if ext4 != expected_ext {
            sr |= 0x0080;
        }
        self.cpu.regs[6] = sr;
        if self.cpu.fir_mov == 1 && count >= 2 {
            for i in (2..=count).rev() {
                self.hw.write_word(
                    u32::from(addr_a.wrapping_add(i as u16)),
                    history[(i - 1) as usize],
                );
            }
            self.hw
                .write_word(u32::from(addr_a.wrapping_add(1)), history[0]);
        }
        self.cpu.regs[ra] = addr_a.wrapping_add(count as u16);
        self.cpu.regs[rb] = addr_b.wrapping_add(count as u16);
        self.cpu.regs[3] = uacc as u16;
        self.cpu.regs[4] = (uacc >> 16) as u16;
        Ok(count * 10 + 6)
    }

    fn step_cpu(&mut self, out_cycles: &mut u32) -> Result<(), String> {
        let pc_before = self.cpu.pc22();
        let ins = self.hw.read_word(pc_before);
        self.cpu.inst_count += 1;
        let sr_before = self.cpu.regs[6];
        self.cpu.set_pc22(pc_before.wrapping_add(1));
        let sr_after = self.cpu.regs[6];

        let op = ((ins >> 12) & 0x0F) as u8;
        let mut skip_irq_check = false;
        *out_cycles = 2;

        if op == 15 {
            let op1 = (ins >> 6) & 7;
            match op1 {
                0 => {
                    if (ins & 0xFFC0) == 0xFE00 {
                        self.cpu.set_ds(ins & 0x3F);
                        *out_cycles = 2;
                    } else {
                        let rb = (ins & 7) as usize;
                        let sub = (ins & 0xF1F8).wrapping_sub(0xF020);
                        if sub == 0x0000 {
                            self.cpu.regs[rb] = (sr_before >> 10) & 0x3F;
                            *out_cycles = 2;
                        } else if sub == 0x0008 {
                            let v = self.cpu.regs[rb];
                            self.cpu.set_ds(v);
                            *out_cycles = 2;
                        } else if sub == 0x0010 {
                            self.cpu.regs[rb] = self.cpu.read_fr();
                            *out_cycles = 2;
                        } else if sub == 0x0018 {
                            let v = self.cpu.regs[rb];
                            self.cpu.write_fr(v);
                            *out_cycles = 2;
                        } else {
                            let ra = ((ins >> 9) & 7) as usize;
                            let prod =
                                i32::from(self.cpu.regs[rb] as i16) * i32::from(self.cpu.regs[ra]);
                            let uprod = prod as u32;
                            self.cpu.regs[3] = uprod as u16;
                            self.cpu.regs[4] = (uprod >> 16) as u16;
                            *out_cycles = 12;
                        }
                    }
                }
                1 => {
                    if (ins & 0xF3C0) == 0xF040 {
                        let pc_next = (u64::from(pc_before) + 1) & 0x3F_FFFF;
                        let target_pc = self.hw.read_word(pc_next as u32);
                        let ret_pc22 = pc_next + 1;
                        let sp = self.cpu.regs[0];
                        let ret_sr = (sr_before & 0xFFC0) | (((ret_pc22 >> 16) & 0x3F) as u16);
                        self.hw.write_word(u32::from(sp), ret_pc22 as u16);
                        self.hw.write_word(u32::from(sp.wrapping_sub(1)), ret_sr);
                        self.cpu.regs[0] = sp.wrapping_sub(2);
                        self.cpu.regs[7] = target_pc;
                        self.cpu.regs[6] = (sr_before & 0xFFC0) | (ins & 0x3F);
                        *out_cycles = 9;
                    } else {
                        return Err(format!("invalid F-op1=1 opcode 0x{ins:04X}"));
                    }
                }
                2 => {
                    if (ins & 0xFFC0) == 0xFE80 {
                        let pc_next = (u64::from(pc_before) + 1) & 0x3F_FFFF;
                        let target_pc = self.hw.read_word(pc_next as u32);
                        self.cpu.regs[6] = (sr_before & 0xFFC0) | (ins & 0x3F);
                        self.cpu.regs[7] = target_pc;
                        *out_cycles = 5;
                    } else {
                        *out_cycles = self.execute_muls(ins, false, false)?;
                    }
                }
                3 => {
                    if (ins & 0xFFC0) == 0xFEC0 {
                        self.cpu.regs[7] = self.cpu.regs[3];
                        self.cpu.regs[6] = (sr_before & 0xFFC0) | (self.cpu.regs[4] & 0x3F);
                        *out_cycles = 5;
                    } else {
                        *out_cycles = self.execute_muls(ins, false, true)?;
                    }
                }
                4 => {
                    if (ins & 0xF1F8) == 0xF108 {
                        let ra = ((ins >> 9) & 7) as usize;
                        let rb = (ins & 7) as usize;
                        let prod = i32::from(self.cpu.regs[rb] as i16)
                            * i32::from(self.cpu.regs[ra] as i16);
                        let uprod = prod as u32;
                        self.cpu.regs[3] = uprod as u16;
                        self.cpu.regs[4] = (uprod >> 16) as u16;
                        *out_cycles = 12;
                    } else {
                        return Err(format!("invalid F-op1=4 opcode 0x{ins:04X}"));
                    }
                }
                5 => {
                    if (ins & 0x01FC) == 0x0140 {
                        self.cpu.irq_enable = (ins & 1) as u8;
                        self.cpu.fiq_enable = ((ins >> 1) & 1) as u8;
                        *out_cycles = 2;
                    } else {
                        let low9 = ins & 0x01FF;
                        if (0x0144..=0x014F).contains(&low9) {
                            *out_cycles = 2;
                            match low9 {
                                0x0144 => self.cpu.fir_mov = 1,
                                0x0145 => self.cpu.fir_mov = 0,
                                0x0146 => self.cpu.fra = 0,
                                0x0147 => self.cpu.fra = 1,
                                0x0148 => self.cpu.irq_enable = 0,
                                0x0149 => self.cpu.irq_enable = 1,
                                0x014A => self.cpu.set_sb(0),
                                0x014B => self.cpu.set_sb(1),
                                0x014C => self.cpu.fiq_enable = 0,
                                0x014D => self.cpu.nested_irq = 0,
                                0x014E => self.cpu.fiq_enable = 1,
                                0x014F => self.cpu.nested_irq = 1,
                                _ => {}
                            }
                        } else {
                            let ctrl = ins & 0x01E7;
                            match ctrl {
                                0x0160 => {
                                    self.software_break();
                                    *out_cycles = 8;
                                }
                                0x0161 => {
                                    self.call_register();
                                    *out_cycles = 9;
                                }
                                0x0162 => {
                                    self.divs_step();
                                    *out_cycles = 2;
                                }
                                0x0163 => {
                                    self.divq_step();
                                    *out_cycles = 2;
                                }
                                0x0164 => {
                                    let r4s = self.cpu.regs[4] as i16;
                                    let v = if r4s < 0 {
                                        (!r4s as u16) as u32
                                    } else {
                                        u32::from(r4s as u16)
                                    };
                                    self.cpu.regs[2] = (clz32(v) as i32 - 17) as u16;
                                    *out_cycles = 2;
                                }
                                0x0165 => *out_cycles = 2,
                                _ => return Err(format!("invalid control opcode 0x{ins:04X}")),
                            }
                        }
                    }
                }
                6 => *out_cycles = self.execute_muls(ins, true, false)?,
                7 => *out_cycles = self.execute_muls(ins, true, true)?,
                _ => unreachable!(),
            }
        } else if (ins & 0x0F80) == 0x0E00 {
            *out_cycles = self.execute_branch(ins);
        } else if op == 14 {
            if (ins & 0xE1F8) == 0xE008 {
                let ra = ((ins >> 9) & 7) as usize;
                let rb = (ins & 7) as usize;
                let prod = u32::from(self.cpu.regs[ra]) * u32::from(self.cpu.regs[rb]);
                self.cpu.regs[3] = prod as u16;
                self.cpu.regs[4] = (prod >> 16) as u16;
                *out_cycles = 12;
            } else if (ins & 0xE188) == 0xE108 {
                let ra = ((ins >> 9) & 7) as usize;
                let rb = (ins & 7) as usize;
                let a_u = self.cpu.regs[ra];
                let a_s = a_u as i16;
                let b_u = self.cpu.regs[rb];
                let cnt = u32::from(b_u) & 31;
                let rot = u32::from(b_u) & 15;
                let sh_op = (ins >> 4) & 7;
                match sh_op {
                    0 => self.cpu.regs[ra] = (i32::from(a_s) >> cnt) as u16,
                    1 => {
                        let v = ((u32::from(a_u) << 16) as i32) >> cnt;
                        let uv = v as u32;
                        self.cpu.regs[4] = (uv >> 16) as u16;
                        self.cpu.regs[3] |= (uv & 0xFFFF) as u16;
                    }
                    2 => {
                        self.cpu.regs[ra] = if cnt < 16 { a_u << cnt } else { 0 };
                    }
                    3 => {
                        let v = u32::from(a_u) << cnt;
                        self.cpu.regs[3] = v as u16;
                        self.cpu.regs[4] |= (v >> 16) as u16;
                    }
                    4 => {
                        self.cpu.regs[ra] = if cnt < 16 { a_u >> cnt } else { 0 };
                    }
                    5 => {
                        let v = (u32::from(a_u) << 16) >> cnt;
                        self.cpu.regs[4] = (v >> 16) as u16;
                        self.cpu.regs[3] |= (v & 0xFFFF) as u16;
                    }
                    6 => {
                        self.cpu.regs[ra] = (a_u << rot) | (a_u >> ((16 - rot) & 15));
                    }
                    7 => {
                        self.cpu.regs[ra] = (a_u >> rot) | (a_u << ((16 - rot) & 15));
                    }
                    _ => unreachable!(),
                }
                *out_cycles = 5;
            } else {
                let ra = ((ins >> 9) & 7) as usize;
                let rb = (ins & 7) as usize;
                let (is_reg, mem_addr, bit_idx) = if (ins & 0xE1C8) == 0xE000 {
                    (true, 0u32, u32::from(self.cpu.regs[rb]) & 0x0F)
                } else if (ins & 0xE1C0) == 0xE040 {
                    (true, 0u32, u32::from(ins & 0x0F))
                } else if (ins & 0xE1C0) == 0xE180 {
                    (false, u32::from(self.cpu.regs[ra]), u32::from(ins & 0x0F))
                } else if (ins & 0xE1C0) == 0xE1C0 {
                    (
                        false,
                        (u32::from(sr_before & 0xFC00) << 6) | u32::from(self.cpu.regs[ra]),
                        u32::from(ins & 0x0F),
                    )
                } else if ((ins & 0xE1C8) | 0x0040) == 0xE140 {
                    let ds_hi = if (ins & 0x0040) != 0 {
                        u32::from(sr_before & 0xFC00) << 6
                    } else {
                        0
                    };
                    (
                        false,
                        ds_hi | u32::from(self.cpu.regs[ra]),
                        u32::from(self.cpu.regs[rb]) & 0x0F,
                    )
                } else {
                    return Err(format!("invalid extended opcode 0x{ins:04X}"));
                };
                let mut val = if is_reg {
                    self.cpu.regs[ra]
                } else {
                    self.hw.read_word(mem_addr)
                };
                let mask = 1u16 << bit_idx;
                let mut sr = sr_after & 0xFEFF;
                if (val & mask) == 0 {
                    sr |= 0x0100;
                }
                self.cpu.regs[6] = sr;
                *out_cycles = 5;
                let bit_op = (ins >> 4) & 3;
                if bit_op != 0 {
                    if bit_op == 1 {
                        val |= mask;
                    } else if bit_op == 2 {
                        val &= !mask;
                    } else {
                        val ^= mask;
                    }
                    if is_reg {
                        self.cpu.regs[ra] = val;
                    } else {
                        self.hw.write_word(mem_addr, val);
                    }
                }
            }
        } else {
            let ra = ((ins >> 9) & 7) as usize;
            let op1 = (ins >> 6) & 7;
            let opn = (ins >> 3) & 7;
            let rb = (ins & 7) as usize;

            if op1 == 2 && op == 13 {
                for i in 0..opn {
                    let reg_idx = (ra as i32 - i as i32) & 7;
                    let sp = self.cpu.regs[rb];
                    self.hw
                        .write_word(u32::from(sp), self.cpu.regs[reg_idx as usize]);
                    self.cpu.regs[rb] = sp.wrapping_sub(1);
                }
                *out_cycles = 4 + 2 * u32::from(opn);
            } else if op1 == 2 && op == 9 {
                if ins == 0x9A98 {
                    skip_irq_check = true;
                    if self.cpu.nested_irq != 0 {
                        let sp1 = self.cpu.regs[0].wrapping_add(1);
                        let fr = self.hw.read_word(u32::from(sp1));
                        self.cpu.write_fr(fr);
                        self.cpu.regs[0] = sp1;
                    }
                    let sp = self.cpu.regs[0];
                    let sr_pop = self.hw.read_word(u32::from(sp.wrapping_add(1)));
                    let pc_pop = self.hw.read_word(u32::from(sp.wrapping_add(2)));
                    self.cpu.regs[0] = sp.wrapping_add(2);
                    self.cpu.regs[6] = sr_pop;
                    self.cpu.regs[7] = pc_pop;
                    self.cpu.sb_ext[self.cpu.sec_bank as usize & 1] &= 0x0F;
                    if self.cpu.in_fiq != 0 {
                        self.cpu.in_fiq = 0;
                        self.cpu.sec_bank = self.cpu.in_irq;
                    } else {
                        self.cpu.in_irq = 0;
                        self.cpu.sec_bank = 0;
                    }
                    *out_cycles = 8;
                } else {
                    let mut last_val = 0u16;
                    for i in 1..=opn {
                        let addr = self.cpu.regs[rb].wrapping_add(1);
                        self.cpu.regs[rb] = addr;
                        last_val = self.hw.read_word(u32::from(addr));
                        let dst = ra + i as usize;
                        if dst < 8 {
                            self.cpu.regs[dst] = last_val;
                        }
                    }
                    if ins != 0x9A90 {
                        let mut sr = self.cpu.regs[6] & 0xFCFF;
                        if (last_val & 0x8000) != 0 {
                            sr |= 0x0200;
                        }
                        if last_val == 0 {
                            sr |= 0x0100;
                        }
                        self.cpu.regs[6] = sr;
                    }
                    *out_cycles = 4 + 2 * u32::from(opn);
                }
            } else {
                let mut lhs = self.cpu.regs[ra];
                let mut rhs = 0u16;
                let mut ea = 0u32;
                let mut write_mem_result = false;

                match op1 {
                    0 => {
                        ea = u32::from(self.cpu.regs[5].wrapping_add(ins & 0x3F));
                        *out_cycles = 6;
                        if op != 13 {
                            rhs = self.hw.read_word(ea);
                        }
                    }
                    1 => {
                        rhs = ins & 0x3F;
                        *out_cycles = 2;
                    }
                    7 => {
                        ea = u32::from(ins & 0x3F);
                        *out_cycles = if ra == 7 { 6 } else { 5 };
                        if op != 13 {
                            rhs = self.hw.read_word(ea);
                        }
                    }
                    3 => {
                        let is_far = opn >= 4;
                        let mode = opn & 3;
                        let mut r_val = self.cpu.regs[rb];
                        if mode == 3 {
                            r_val = r_val.wrapping_add(1);
                            self.cpu.regs[rb] = r_val;
                            if is_far && r_val == 0 {
                                self.cpu.regs[6] = self.cpu.regs[6].wrapping_add(1024);
                            }
                        }
                        ea = if is_far {
                            (u32::from(self.cpu.regs[6] & 0xFC00) << 6) | u32::from(r_val)
                        } else {
                            u32::from(r_val)
                        };
                        if mode == 1 {
                            let prev = r_val;
                            self.cpu.regs[rb] = r_val.wrapping_sub(1);
                            if is_far && prev == 0 {
                                self.cpu.regs[6] = self.cpu.regs[6].wrapping_sub(1024);
                            }
                        } else if mode == 2 {
                            let next_r = u32::from(r_val) + 1;
                            self.cpu.regs[rb] = next_r as u16;
                            if is_far && (next_r & 0xFFFF) != next_r {
                                self.cpu.regs[6] = self.cpu.regs[6].wrapping_add(1024);
                            }
                        }
                        *out_cycles = if ra == 7 { 7 } else { 6 };
                        if op != 13 {
                            rhs = self.hw.read_word(ea);
                        }
                    }
                    4 => {
                        let rb_val = self.cpu.regs[rb];
                        if opn == 0 {
                            rhs = rb_val;
                            *out_cycles = if ra == 7 { 5 } else { 3 };
                        } else if opn == 1 {
                            lhs = rb_val;
                            rhs = self.fetch_extension();
                            *out_cycles = if ra == 7 { 5 } else { 4 };
                        } else if opn == 2 {
                            lhs = rb_val;
                            ea = u32::from(self.fetch_extension());
                            if op != 13 {
                                rhs = self.hw.read_word(ea);
                            }
                            *out_cycles = if ra == 7 { 8 } else { 7 };
                        } else if opn == 3 {
                            lhs = rb_val;
                            ea = u32::from(self.fetch_extension());
                            rhs = self.cpu.regs[ra];
                            write_mem_result = true;
                            *out_cycles = if ra == 7 { 8 } else { 7 };
                        } else {
                            let sb = &mut self.cpu.sb_ext[self.cpu.sec_bank as usize & 1];
                            let mut combined = (u32::from(rb_val) << 4) | u32::from(*sb);
                            if (rb_val as i16) < 0 {
                                combined |= 0x00F0_0000;
                            }
                            let sh = u32::from(opn - 3);
                            let res = combined >> sh;
                            *sb = (res & 0x0F) as u8;
                            rhs = (res >> 4) as u16;
                            *out_cycles = if ra == 7 { 5 } else { 3 };
                        }
                    }
                    5 => {
                        let rb_val = self.cpu.regs[rb];
                        let sb = &mut self.cpu.sb_ext[self.cpu.sec_bank as usize & 1];
                        if opn < 4 {
                            let sh = u32::from(opn + 1);
                            let res = ((u32::from(*sb) << 16) | u32::from(rb_val)) << sh;
                            *sb = ((res >> 16) & 0x0F) as u8;
                            rhs = res as u16;
                        } else {
                            let sh = u32::from(opn - 3);
                            let res = ((u32::from(rb_val) << 4) | u32::from(*sb)) >> sh;
                            *sb = (res & 0x0F) as u8;
                            rhs = (res >> 4) as u16;
                        }
                        *out_cycles = if ra == 7 { 5 } else { 3 };
                    }
                    6 => {
                        let rb_val = self.cpu.regs[rb];
                        let sb = &mut self.cpu.sb_ext[self.cpu.sec_bank as usize & 1];
                        let ring =
                            (u32::from(*sb) << 20) | (u32::from(rb_val) << 4) | u32::from(*sb);
                        if opn < 4 {
                            let sh = u32::from(opn + 1);
                            let res = ring << sh;
                            *sb = ((res >> 20) & 0x0F) as u8;
                            rhs = ((res >> 4) & 0xFFFF) as u16;
                        } else {
                            let sh = u32::from(opn - 3);
                            let res = ring >> sh;
                            *sb = (res & 0x0F) as u8;
                            rhs = ((res >> 4) & 0xFFFF) as u16;
                        }
                        *out_cycles = if ra == 7 { 5 } else { 3 };
                    }
                    _ => return Err(format!("invalid addressing mode op1=7 opcode 0x{ins:04X}")),
                }

                let (has_result, res) = self.alu_op(op, lhs, rhs, ra != 7)?;
                if has_result {
                    if write_mem_result {
                        self.hw.write_word(ea, res);
                    } else {
                        self.cpu.regs[ra] = res;
                    }
                } else if op == 13 {
                    self.hw.write_word(ea, lhs);
                }
            }
        }

        if !skip_irq_check
            && self.cpu.irq_enable == 1
            && (self.cpu.in_irq != 1 || self.cpu.nested_irq == 1)
        {
            for i in 0..8 {
                if self.cpu.irq_lines[i] == 1 && (i as u8) < self.cpu.pri {
                    self.enter_irq(i as u8);
                    *out_cycles += 8;
                    break;
                }
            }
        }
        Ok(())
    }

    fn small_state(&self) -> HardwareSmall {
        HardwareSmall {
            audio: self.hw.audio.clone(),
            uart: self.hw.uart.clone(),
            rtc: self.hw.rtc.clone(),
            nand_ctrl: self.hw.nand_ctrl.clone(),
            int_ram: self.hw.int_ram.clone(),
            ext_ram: self.hw.ext_ram.clone(),
            io_regs: self.hw.io_regs.clone(),
            page12_flash_state: self.hw.page12_flash_state,
            page12_dirty: self.hw.page12_dirty,
            page12_write_count: self.hw.page12_write_count,
            key_matrix: self.hw.key_matrix,
            gpio_buf: self.hw.gpio_buf,
            gpio_dir: self.hw.gpio_dir,
            gpio_attrib: self.hw.gpio_attrib,
            gpio_latch: self.hw.gpio_latch,
            gpio_wake_armed: self.hw.gpio_wake_armed,
            timebase_acc: self.hw.timebase_acc,
            timebase_ctrl: self.hw.timebase_ctrl,
            bswap_input: self.hw.bswap_input,
            key_irq_pending: self.hw.key_irq_pending,
            initial_boot: self.hw.initial_boot,
            battery_settings_ready: self.hw.battery_settings_ready,
            powered_off: self.hw.powered_off,
            sync_datetime_pending: self.hw.sync_datetime_pending,
            reset_requested: self.hw.reset_requested,
            halt_requested: self.hw.halt_requested,
            staged_battery_valid: self.hw.staged_battery_valid,
            staged_battery_words: self.hw.staged_battery_words,
            aux_lcd: self.hw.aux_lcd,
        }
    }

    fn restore_small_state(&mut self, small: HardwareSmall) {
        self.hw.audio = small.audio;
        self.hw.uart = small.uart;
        self.hw.rtc = small.rtc;
        self.hw.nand_ctrl = small.nand_ctrl;
        self.hw.int_ram = small.int_ram;
        self.hw.ext_ram = small.ext_ram;
        self.hw.io_regs = small.io_regs;
        self.hw.page12_flash_state = small.page12_flash_state;
        self.hw.page12_dirty = small.page12_dirty;
        self.hw.page12_write_count = small.page12_write_count;
        self.hw.key_matrix = small.key_matrix;
        self.hw.gpio_buf = small.gpio_buf;
        self.hw.gpio_dir = small.gpio_dir;
        self.hw.gpio_attrib = small.gpio_attrib;
        self.hw.gpio_latch = small.gpio_latch;
        self.hw.gpio_wake_armed = small.gpio_wake_armed;
        self.hw.timebase_acc = small.timebase_acc;
        self.hw.timebase_ctrl = small.timebase_ctrl;
        self.hw.bswap_input = small.bswap_input;
        self.hw.key_irq_pending = small.key_irq_pending;
        self.hw.initial_boot = small.initial_boot;
        self.hw.battery_settings_ready = small.battery_settings_ready;
        self.hw.powered_off = small.powered_off;
        self.hw.sync_datetime_pending = small.sync_datetime_pending;
        self.hw.reset_requested = small.reset_requested;
        self.hw.halt_requested = small.halt_requested;
        self.hw.staged_battery_valid = small.staged_battery_valid;
        self.hw.staged_battery_words = small.staged_battery_words;
        self.hw.aux_lcd = small.aux_lcd;
        self.status = if self.hw.powered_off != 0 {
            MachineStatus::PoweredOff
        } else {
            MachineStatus::Running
        };
        self.last_error.clear();
        self.render_lcd();
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Map an iLava key tag to the TC800 8x8 matrix.
#[allow(dead_code)]
fn ilava_tag_to_matrix(tag: u8) -> Option<(u8, u8)> {
    Some(match tag {
        13 => (0, 7),
        14 => (6, 7),
        16 => (2, 6),
        17 => (3, 6),
        18 => (4, 6),
        19 => (5, 7),
        20 => (1, 7),
        21 => (2, 7),
        22 => (4, 7),
        23 => (3, 7),
        25 => (7, 7),
        26 => (5, 6),
        27 => (6, 6),
        28 => (0, 1),
        29 => (1, 1),
        30 => (2, 1),
        31 => (3, 1),
        32 => (7, 6),
        b'-' => (1, 6),
        b'.' => (1, 5),
        b'0' => (5, 2),
        b'1' => (4, 1),
        b'2' => (5, 1),
        b'3' => (6, 1),
        b'4' => (7, 1),
        b'5' => (0, 2),
        b'6' => (1, 2),
        b'7' => (2, 2),
        b'8' => (3, 2),
        b'9' => (4, 2),
        b'A' | b'a' => (0, 4),
        b'B' | b'b' => (6, 5),
        b'C' | b'c' => (4, 5),
        b'D' | b'd' => (2, 4),
        b'E' | b'e' => (0, 3),
        b'F' | b'f' => (3, 4),
        b'G' | b'g' => (4, 4),
        b'H' | b'h' => (5, 4),
        b'I' | b'i' => (5, 3),
        b'J' | b'j' => (6, 4),
        b'K' | b'k' => (7, 4),
        b'L' | b'l' => (0, 5),
        b'M' | b'm' => (0, 6),
        b'N' | b'n' => (7, 5),
        b'O' | b'o' => (6, 3),
        b'P' | b'p' => (7, 3),
        b'Q' | b'q' => (6, 2),
        b'R' | b'r' => (1, 3),
        b'S' | b's' => (1, 4),
        b'T' | b't' => (2, 3),
        b'U' | b'u' => (4, 3),
        b'V' | b'v' => (5, 5),
        b'W' | b'w' => (7, 2),
        b'X' | b'x' => (3, 5),
        b'Y' | b'y' => (3, 3),
        b'Z' | b'z' => (2, 5),
        128 => (0, 0),
        129 => (1, 0),
        130 => (2, 0),
        131 => (3, 0),
        132 => (4, 0),
        133 => (5, 0),
        134 => (6, 0),
        135 => (7, 0),
        _ => return None,
    })
}

impl Machine for Tc800Machine {
    fn model(&self) -> MachineModel {
        MachineModel::Tc800
    }

    fn reset(&mut self) {
        Tc800Machine::reset(self);
    }

    fn load_rom(&mut self, files: &RomFiles) -> Result<()> {
        Tc800Machine::load_rom(self, files)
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
        anyhow::bail!("TC800 application installation is not supported")
    }

    fn set_key(&mut self, key_id: u8, pressed: bool) {
        // Key ids use row<<3 | col, matching the 8x8 matrix.
        let row = (key_id >> 3) as usize;
        let col = (key_id & 7) as usize;
        if row >= 8 {
            return;
        }
        if pressed {
            self.key_matrix[row] |= 1 << col;
        } else {
            self.key_matrix[row] &= !(1 << col);
        }
        self.hw.set_key_matrix_raw(self.key_matrix);
    }

    fn is_sleeping(&self) -> bool {
        self.hw.powered_off != 0
    }

    fn step(&mut self, _cpu: &mut Cpu) -> u64 {
        let mut cycles = 1;
        match self.step_cpu(&mut cycles) {
            Ok(()) => {
                if cycles < 1 {
                    cycles = 1;
                }
                self.hw.advance_cycles(u64::from(cycles));
                self.total_cycles += u64::from(cycles);
                u64::from(cycles)
            }
            Err(err) => {
                self.last_error = err;
                self.status = MachineStatus::Faulted;
                1
            }
        }
    }

    fn cycles_per_frame(&self) -> u64 {
        CYCLES_PER_FRAME
    }

    fn frame_rate(&self) -> u32 {
        FRAME_RATE
    }

    fn run_frame(&mut self, _cpu: &mut Cpu) {
        self.run_cycles(CYCLES_PER_FRAME);
    }

    fn end_of_frame(&mut self, _cpu: &mut Cpu) {
        self.render_lcd();
    }

    fn peek(&self, addr: u16) -> u8 {
        let a = u32::from(addr);
        if a < INT_RAM_WORDS as u32 {
            return (self.hw.int_ram[a as usize] & 0xFF) as u8;
        }
        ((self.hw.read_word_for_peek(a)) & 0xFF) as u8
    }

    fn peek_u16(&self, addr: u16) -> u16 {
        self.hw.read_word_for_peek(u32::from(addr))
    }

    fn lcd(&self) -> &Lcd {
        &self.lcd
    }

    fn lcd_mut(&mut self) -> &mut Lcd {
        &mut self.lcd
    }

    fn drain_audio(&mut self, out: &mut Vec<i16>) {
        let mut stereo = Vec::new();
        self.drain_audio_interleaved(&mut stereo, 4096);
        for chunk in stereo.as_chunks::<2>().0.iter() {
            out.push(chunk[0]);
        }
    }

    fn save_state(&self, cpu: &Cpu) -> SaveState {
        let snapshot = Tc800Snapshot {
            cpu: self.cpu.clone(),
            hw_small: self.small_state(),
            total_cycles: self.total_cycles,
            nor_fingerprint: self.nor_fingerprint,
        };
        let blob = bincode::serialize(&snapshot).unwrap_or_default();
        let mut state = SaveState::new(
            cpu,
            &[],
            &[],
            &crate::timer::Timer::new(),
            &crate::input::Input::new(),
            &crate::audio::Audio::new(),
            &crate::flash::Flash::new(),
            0,
        );
        state.ram = blob;
        state
    }

    fn load_state(&mut self, cpu: &mut Cpu, state: &SaveState) {
        *cpu = state.cpu.clone();
        if let Ok(snapshot) = bincode::deserialize::<Tc800Snapshot>(&state.ram) {
            if snapshot.nor_fingerprint == self.nor_fingerprint {
                self.cpu = snapshot.cpu;
                self.total_cycles = snapshot.total_cycles;
                self.restore_small_state(snapshot.hw_small);
            }
        }
    }

    fn save_persistent_state(&self) -> Result<Vec<u8>> {
        bincode::serialize(self).context("Failed to serialize TC800 persistent state")
    }

    fn load_persistent_state(&mut self, data: &[u8]) -> Result<()> {
        let restored =
            bincode::deserialize(data).context("Failed to deserialize TC800 persistent state")?;
        *self = restored;
        self.render_lcd();
        Ok(())
    }

    fn persistent_state_identity(&self) -> u64 {
        self.nor_fingerprint
    }
}

impl HardwareState {
    /// Read-only peek without side effects on latches or wake flags.
    fn read_word_for_peek(&self, addr: u32) -> u16 {
        let a = addr & 0x3F_FFFF;
        if a < INT_RAM_WORDS as u32 {
            return self.int_ram[a as usize];
        }
        if (a & 0x3FF_000) == 0x007_000 {
            let io = (a - 0x7000) as usize;
            if io < self.io_regs.len() {
                return self.io_regs[io];
            }
            return 0xFFFF;
        }
        if (0x008_000..0x120_000).contains(&a) && (a as usize) < self.nor.len() {
            return self.nor[a as usize];
        }
        if (a & 0x3F_0000) == 0x12_0000 {
            let off = (a - 0x12_0000) as usize;
            if off < self.page12.len() {
                return self.page12[off];
            }
        }
        if (0x130_000..0x150_000).contains(&a) {
            return self.ext_ram[(a - 0x130_000) as usize];
        }
        0xFFFF
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_machine() -> Tc800Machine {
        let mut m = Tc800Machine::default();
        m.hw.init_buffers();
        m.cpu.reset(0);
        m
    }

    #[test]
    fn key_matrix_maps_row_col() {
        let mut m = empty_machine();
        // ENTER tag 13 = row 0, col 7 -> key_id = 7
        m.set_key(7, true);
        assert_eq!(m.hw.key_matrix[0], 0x80);
        m.set_key(7, false);
        assert_eq!(m.hw.key_matrix[0], 0);
        // Power key tag 135 = row 7, col 0 -> key_id = 56
        m.set_key(56, true);
        assert_eq!(m.hw.key_matrix[7], 0x01);
    }

    #[test]
    fn alu_add_sets_flags() {
        let mut m = empty_machine();
        let (has_result, res) = m.alu_op(0, 0x8000, 0x8000, true).unwrap();
        assert!(has_result);
        assert_eq!(res, 0);
        assert_ne!(m.cpu.regs[6] & 0x0040, 0, "carry set");
        assert_ne!(m.cpu.regs[6] & 0x0100, 0, "zero set");
    }

    #[test]
    fn branch_decode() {
        let mut m = empty_machine();
        // BRA (op=14), forward disp 6 -> from pc 0 to 6, 4 cycles
        let cycles = m.execute_branch(0xE006);
        assert_eq!(cycles, 4);
        assert_eq!(m.cpu.pc22(), 6);
    }

    #[test]
    fn lcd_grayscale_output() {
        let mut m = empty_machine();
        m.hw.ext_ram[0x8000] = 0x0000;
        m.hw.render_lcd();
        assert_eq!(m.hw.lcd_rgba.len(), LCD_RGBA_SIZE);
        // Pixel 1 from word 0x8000 low nibble = 0 -> gray 255
        assert_eq!(m.hw.lcd_rgba[4], 255);
    }

    #[test]
    fn snapshot_round_trip() {
        let mut m = empty_machine();
        m.cpu.regs[7] = 0x1234;
        m.hw.io_regs[0x00B2] = 0xABCD;
        let snap = Tc800Snapshot {
            cpu: m.cpu.clone(),
            hw_small: m.small_state(),
            total_cycles: m.total_cycles,
            nor_fingerprint: m.nor_fingerprint,
        };
        let blob = bincode::serialize(&snap).unwrap();
        assert!(blob.len() < 1024 * 1024, "fits libretro state buffer");
        let restored: Tc800Snapshot = bincode::deserialize(&blob).unwrap();
        assert_eq!(restored.cpu.regs[7], 0x1234);
        assert_eq!(restored.hw_small.io_regs[0x00B2], 0xABCD);
    }
}
