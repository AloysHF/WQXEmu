// Hardware machine abstraction for WQXEmu.
//
// All supported Wenquxing models share the same 6502 CPU, 160x80 LCD and
// SPR4096 NOR Flash controller, but differ in memory banking, IO register
// semantics and ROM file layout (NC1020/PC1000 use ROM + NOR, NC2000 adds
// NAND). The `Machine` trait abstracts those differences so the frontend
// and the generic `Emulator` shell stay model-agnostic.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use crate::cpu::Cpu;
use crate::lcd::Lcd;
use crate::save::SaveState;

/// Supported hardware models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineModel {
    /// NC1020 (SPDC1024 SoC, ROM + NOR Flash)
    Nc1020,
    /// PC1000 (different bank layout and IO semantics)
    Pc1000,
    /// CC800 (older SPDC1016 SoC, half-swapped ROM/NOR dumps)
    Cc800,
    /// CC880 (placeholder: device shell and notice screen only)
    Cc880,
    /// NC2000 (ROM is replaced by NAND Flash)
    Nc2000,
    /// NC2600C (NC2000-family hardware with its own flash marker and NAND layout)
    Nc2600c,
    /// NC3000 (10.24 MHz variant, 1MB NOR + two-plane NAND)
    Nc3000,
    /// TC1000 (NC3000-family hardware with the 纯音王 firmware)
    Tc1000,
    /// TC1000S (TC1000 hardware variant)
    Tc1000s,
    /// TC808 (NC3000-family hardware variant)
    Tc808,
    /// TC800 (16-bit processor, 16-gray LCD, NOR + NAND + page12 Flash)
    Tc800,
    /// TC806 (placeholder: device shell and notice screen only)
    Tc806,
    /// CC100 (placeholder: device shell and notice screen only)
    Cc100,
    /// CC180 (placeholder: device shell and notice screen only)
    Cc180,
    /// CC300 (placeholder: device shell and notice screen only)
    Cc300,
    /// CC360 (placeholder: device shell and notice screen only)
    Cc360,
    /// NC360 (placeholder: device shell and notice screen only)
    Nc360,
    /// PC1000A (placeholder: device shell and notice screen only)
    Pc1000a,
    /// PC110 (placeholder: device shell and notice screen only)
    Pc110,
    /// PC120 (placeholder: device shell and notice screen only)
    Pc120,
    /// PC200 (placeholder: device shell and notice screen only)
    Pc200,
    /// PC220 (placeholder: device shell and notice screen only)
    Pc220,
    /// PC260 (placeholder: device shell and notice screen only)
    Pc260,
    /// PC270 (placeholder: device shell and notice screen only)
    Pc270,
    /// PC500 (placeholder: device shell and notice screen only)
    Pc500,
    /// PC530 (5 MiB ROM, 112x48 LCD)
    Pc530,
    /// PC560 (placeholder: device shell and notice screen only)
    Pc560,
    /// PC700 (placeholder: device shell and notice screen only)
    Pc700,
    /// GP150 (CC800 backend, partial firmware support)
    Gp150,
    /// GP160 with a 16 MiB image and a 160x160 display.
    Gp160,
    /// PC505 (placeholder: device shell and notice screen only)
    Pc505,
    /// PC506 (CC800 backend, partial firmware support)
    Pc506,
    /// PC1010 (NC2000 backend, partial firmware support)
    Pc1010,
    /// PC1300 (NC2000 backend, partial firmware support)
    Pc1300,
    /// PC2300 (NC2000 backend, partial firmware support)
    Pc2300,
}

impl MachineModel {
    /// Stable model name used by frontends and CLI.
    pub fn name(self) -> &'static str {
        match self {
            MachineModel::Nc1020 => "nc1020",
            MachineModel::Pc1000 => "pc1000",
            MachineModel::Cc800 => "cc800",
            MachineModel::Cc880 => "cc880",
            MachineModel::Nc2000 => "nc2000",
            MachineModel::Nc2600c => "nc2600c",
            MachineModel::Nc3000 => "nc3000",
            MachineModel::Tc1000 => "tc1000",
            MachineModel::Tc1000s => "tc1000s",
            MachineModel::Tc808 => "tc808",
            MachineModel::Tc800 => "tc800",
            MachineModel::Tc806 => "tc806",
            MachineModel::Cc100 => "cc100",
            MachineModel::Cc180 => "cc180",
            MachineModel::Cc300 => "cc300",
            MachineModel::Cc360 => "cc360",
            MachineModel::Nc360 => "nc360",
            MachineModel::Pc1000a => "pc1000a",
            MachineModel::Pc110 => "pc110",
            MachineModel::Pc120 => "pc120",
            MachineModel::Pc200 => "pc200",
            MachineModel::Pc220 => "pc220",
            MachineModel::Pc260 => "pc260",
            MachineModel::Pc270 => "pc270",
            MachineModel::Pc500 => "pc500",
            MachineModel::Pc530 => "pc530",
            MachineModel::Pc560 => "pc560",
            MachineModel::Pc700 => "pc700",
            MachineModel::Gp150 => "gp150",
            MachineModel::Gp160 => "gp160",
            MachineModel::Pc505 => "pc505",
            MachineModel::Pc506 => "pc506",
            MachineModel::Pc1010 => "pc1010",
            MachineModel::Pc1300 => "pc1300",
            MachineModel::Pc2300 => "pc2300",
        }
    }

    /// Parse a model name. Ids are matched byte-for-byte; the same names are
    /// used for firmware folders, core options and command-line arguments.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "nc1020" => Some(MachineModel::Nc1020),
            "pc1000" => Some(MachineModel::Pc1000),
            "cc800" => Some(MachineModel::Cc800),
            "cc880" => Some(MachineModel::Cc880),
            "nc2000" => Some(MachineModel::Nc2000),
            "nc2600c" => Some(MachineModel::Nc2600c),
            "nc3000" => Some(MachineModel::Nc3000),
            "tc1000" => Some(MachineModel::Tc1000),
            "tc1000s" => Some(MachineModel::Tc1000s),
            "tc808" => Some(MachineModel::Tc808),
            "tc800" => Some(MachineModel::Tc800),
            "tc806" => Some(MachineModel::Tc806),
            "cc100" => Some(MachineModel::Cc100),
            "cc180" => Some(MachineModel::Cc180),
            "cc300" => Some(MachineModel::Cc300),
            "cc360" => Some(MachineModel::Cc360),
            "nc360" => Some(MachineModel::Nc360),
            "pc1000a" => Some(MachineModel::Pc1000a),
            "pc110" => Some(MachineModel::Pc110),
            "pc120" => Some(MachineModel::Pc120),
            "pc200" => Some(MachineModel::Pc200),
            "pc220" => Some(MachineModel::Pc220),
            "pc260" => Some(MachineModel::Pc260),
            "pc270" => Some(MachineModel::Pc270),
            "pc500" => Some(MachineModel::Pc500),
            "pc530" => Some(MachineModel::Pc530),
            "pc560" => Some(MachineModel::Pc560),
            "pc700" => Some(MachineModel::Pc700),
            "gp150" => Some(MachineModel::Gp150),
            "gp160" => Some(MachineModel::Gp160),
            "pc505" => Some(MachineModel::Pc505),
            "pc506" => Some(MachineModel::Pc506),
            "pc1010" => Some(MachineModel::Pc1010),
            "pc1300" => Some(MachineModel::Pc1300),
            "pc2300" => Some(MachineModel::Pc2300),
            _ => None,
        }
    }

    /// Whether this model is a device-shell preview: it boots to the
    /// drawn shell and needs no firmware, while the LCD reports that the
    /// model is not supported yet.
    pub fn is_preview(self) -> bool {
        matches!(
            self,
            MachineModel::Tc806
                | MachineModel::Cc100
                | MachineModel::Cc880
                | MachineModel::Cc180
                | MachineModel::Cc300
                | MachineModel::Cc360
                | MachineModel::Nc360
                | MachineModel::Pc1000a
                | MachineModel::Pc110
                | MachineModel::Pc120
                | MachineModel::Pc200
                | MachineModel::Pc220
                | MachineModel::Pc260
                | MachineModel::Pc270
                | MachineModel::Pc500
                | MachineModel::Pc560
                | MachineModel::Pc700
                | MachineModel::Pc505
        )
    }

    /// Whether this model belongs to the NC2000 hardware family (shared
    /// memory map, IO register model, keypad matrix and NAND controller).
    pub fn is_nc2000_family(self) -> bool {
        matches!(self, MachineModel::Nc2000 | MachineModel::Nc2600c)
    }

    /// Whether this model belongs to the NC3000 hardware family (shared
    /// memory map, IO register model and NAND controller).
    pub fn is_nc3000_family(self) -> bool {
        matches!(
            self,
            MachineModel::Nc3000
                | MachineModel::Tc1000
                | MachineModel::Tc1000s
                | MachineModel::Tc808
        )
    }

    /// Folder name below the system directory that holds this model's dumps.
    pub fn firmware_dir_name(self) -> &'static str {
        self.name()
    }

    /// Name of the system ROM dump for this model. The NC1020 and CC800 dumps
    /// keep their historical dump names.
    fn rom_file_name(self) -> Option<&'static str> {
        match self {
            MachineModel::Nc1020 => Some("obj_lu.bin"),
            MachineModel::Pc1000 => Some("pc1000.rom"),
            MachineModel::Cc800 => Some("obj.bin"),
            MachineModel::Pc530
            | MachineModel::Gp150
            | MachineModel::Gp160
            | MachineModel::Pc506 => Some("obj"),
            MachineModel::Nc2000
            | MachineModel::Nc2600c
            | MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc880
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360
            | MachineModel::Pc1000a
            | MachineModel::Pc110
            | MachineModel::Pc120
            | MachineModel::Pc200
            | MachineModel::Pc220
            | MachineModel::Pc260
            | MachineModel::Pc270
            | MachineModel::Pc500
            | MachineModel::Pc560
            | MachineModel::Pc700
            | MachineModel::Pc505
            | MachineModel::Pc1010
            | MachineModel::Pc1300
            | MachineModel::Pc2300 => None,
        }
    }

    /// Name of the NOR Flash dump for this model. NC1020 and CC800 dumps use
    /// the historical `.fls` extension.
    fn nor_file_name(self) -> String {
        match self {
            MachineModel::Nc1020 => "nc1020.fls".to_owned(),
            MachineModel::Pc1000 => "pc1000.nor".to_owned(),
            MachineModel::Cc800 => "cc800.fls".to_owned(),
            MachineModel::Pc530
            | MachineModel::Gp150
            | MachineModel::Gp160
            | MachineModel::Pc506 => {
                unreachable!("This model has no NOR image")
            }
            MachineModel::Nc2000 | MachineModel::Nc2600c | MachineModel::Nc3000 => {
                format!("{}.nor", self.name())
            }
            MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808
            | MachineModel::Tc800
            | MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc880
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360
            | MachineModel::Pc1000a
            | MachineModel::Pc110
            | MachineModel::Pc120
            | MachineModel::Pc200
            | MachineModel::Pc220
            | MachineModel::Pc260
            | MachineModel::Pc270
            | MachineModel::Pc500
            | MachineModel::Pc560
            | MachineModel::Pc700
            | MachineModel::Pc505
            | MachineModel::Pc1010
            | MachineModel::Pc1300
            | MachineModel::Pc2300 => format!("{}.nor", self.name()),
        }
    }
}

/// ROM / Flash files for a machine.
///
/// Every frontend reads the same fixed layout below its system directory:
///
/// ```text
/// <system>/
/// └── wqxemu/
///     ├── nc1020/{obj_lu.bin, nc1020.fls}
///     ├── cc800/{obj.bin, cc800.fls}
///     ├── pc1000/{pc1000.rom, pc1000.nor}
///     ├── nc2000/{nc2000.nor, nc2000.nand, nc2000.nand0}
///     ├── nc2600c/{nc2600c.nor, nc2600c.nand[, nc2600c.nand0]}
///     ├── nc3000/{nc3000.nor, nc3000.nand[, nc3000.nand0]}
///     ├── tc1000/{tc1000.nor, tc1000.nand[, tc1000.nand0]}
///     ├── tc1000s/{tc1000s.nor, tc1000s.nand[, tc1000s.nand0]}
///     ├── tc808/{tc808.nor, tc808.nand[, tc808.nand0]}
///     ├── pc530/obj (or sys_obj.dat)
///     └── tc800/{tc800.nor, tc800.nand[, tc800.page12]}
/// ```
///
/// The NC1020 and CC800 system ROMs keep their historical dump names.
#[derive(Clone, Debug, Default)]
pub struct RomFiles {
    pub rom: Option<PathBuf>,
    pub nor: Option<PathBuf>,
    pub nand: Option<PathBuf>,
    pub nand0: Option<PathBuf>,
    /// Secondary 128KB NOR/page12 Flash used by the TC800.
    pub page12: Option<PathBuf>,
}

/// Root folder below the system directory that holds every model.
pub const FIRMWARE_ROOT: &str = "wqxemu";

/// Return the entry of `dir` whose name equals `name` exactly.
///
/// Directory entries are compared instead of opening `dir/name` directly
/// because Windows would match names that differ only in case.
pub fn exact_child(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().to_str() == Some(name))
        .map(|entry| entry.path())
}

/// Firmware directory of `model`, if it exists.
pub fn firmware_directory(system_dir: &Path, model: MachineModel) -> Option<PathBuf> {
    exact_child(system_dir, FIRMWARE_ROOT)
        .filter(|path| path.is_dir())
        .and_then(|root| exact_child(&root, model.firmware_dir_name()))
        .filter(|path| path.is_dir())
}

impl RomFiles {
    /// Build from loose file paths (any may be `None`).
    pub fn new(
        rom: Option<PathBuf>,
        nor: Option<PathBuf>,
        nand: Option<PathBuf>,
        nand0: Option<PathBuf>,
    ) -> Self {
        Self {
            rom,
            nor,
            nand,
            nand0,
            page12: None,
        }
    }

    /// Resolve the fixed firmware set for `model`.
    ///
    /// Only the files the model uses are read, by their exact names. Every
    /// missing required file is listed in the returned error.
    pub fn for_model(system_dir: &Path, model: MachineModel) -> Result<Self> {
        if model.is_preview() {
            // Preview models are placeholders: they boot straight to the
            // device shell and do not need firmware dumps yet.
            return Ok(Self::default());
        }
        let dir = firmware_directory(system_dir, model).ok_or_else(|| {
            anyhow::anyhow!(
                "Firmware directory not found: {}/wqxemu/{}",
                system_dir.display(),
                model.firmware_dir_name()
            )
        })?;

        let name = model.name();
        let mut missing = Vec::new();
        let mut slot = |file_name: &str, required: bool| -> Option<PathBuf> {
            match exact_child(&dir, file_name).filter(|path| path.is_file()) {
                Some(path) => Some(path),
                None => {
                    if required {
                        missing.push(file_name.to_owned());
                    }
                    None
                }
            }
        };

        let mut files = Self::default();
        match model {
            MachineModel::Tc1000s | MachineModel::Tc808
                if exact_child(&dir, &model.nor_file_name()).is_none()
                    && exact_child(&dir, &format!("{name}.nand")).is_none()
                    && exact_child(&dir, &format!("{name}.nand0")).is_none() =>
            {
                // Keep the desktop image pair separate from hardware dumps.
                files.nor = slot("obj.bin", true);
                files.nand = slot("nd.bin", true);
            }
            MachineModel::Nc1020 | MachineModel::Pc1000 | MachineModel::Cc800 => {
                if let Some(rom_name) = model.rom_file_name() {
                    files.rom = slot(rom_name, true);
                }
                files.nor = slot(&model.nor_file_name(), true);
            }
            MachineModel::Gp150 | MachineModel::Gp160 | MachineModel::Pc506 => {
                files.rom = slot("obj", true)
            }
            MachineModel::Pc530 => {
                files.rom = slot("obj", false).or_else(|| slot("sys_obj.dat", false));
                if files.rom.is_none() {
                    missing.push("obj or sys_obj.dat".to_owned());
                }
            }
            MachineModel::Pc1300 | MachineModel::Pc2300 => {
                files.nor = slot("obj.bin", true);
                files.nand = slot("nd.bin", true);
            }
            MachineModel::Pc1010 => {
                // PC1010 firmware is a half-page-swapped NOR plus two NAND
                // image parts: nd.bin holds the first blocks and nd.fls
                // continues from logical page 0x6E80.
                files.nor = slot("obj.bin", true);
                files.nand = slot("nd.bin", true);
                files.nand0 = slot("nd.fls", true);
            }
            MachineModel::Nc2000 => {
                files.nor = slot(&model.nor_file_name(), true);
                files.nand = slot(&format!("{name}.nand"), true);
                files.nand0 = slot(&format!("{name}.nand0"), true);
            }
            MachineModel::Nc2600c
            | MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808 => {
                files.nor = slot(&model.nor_file_name(), true);
                files.nand = slot(&format!("{name}.nand"), true);
                files.nand0 = slot(&format!("{name}.nand0"), false);
            }
            MachineModel::Tc800 => {
                files.nor = slot(&model.nor_file_name(), true);
                files.nand = slot(&format!("{name}.nand"), true);
                files.page12 = slot(&format!("{name}.page12"), false);
            }
            MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc880
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360
            | MachineModel::Pc1000a
            | MachineModel::Pc110
            | MachineModel::Pc120
            | MachineModel::Pc200
            | MachineModel::Pc220
            | MachineModel::Pc260
            | MachineModel::Pc270
            | MachineModel::Pc500
            | MachineModel::Pc560
            | MachineModel::Pc700
            | MachineModel::Pc505 => {
                unreachable!("preview models return before firmware lookup")
            }
        }

        if !missing.is_empty() {
            anyhow::bail!(
                "{} firmware is incomplete in {}: missing {}",
                name,
                dir.display(),
                missing.join(", ")
            );
        }
        Ok(files)
    }

    /// Verify that the file set matches `model`'s firmware layout: every
    /// required slot is present and every slot the model does not use is
    /// empty.
    pub fn validate_for_model(&self, model: MachineModel) -> Result<()> {
        let require = |path: &Option<PathBuf>, what: &str| -> Result<()> {
            if path.is_none() {
                anyhow::bail!("{} requires a {} dump", model.name(), what);
            }
            Ok(())
        };
        let reject = |path: &Option<PathBuf>, what: &str| -> Result<()> {
            if let Some(path) = path {
                anyhow::bail!(
                    "{} does not use a {} dump: {}",
                    model.name(),
                    what,
                    path.display()
                );
            }
            Ok(())
        };

        match model {
            MachineModel::Nc1020 | MachineModel::Pc1000 | MachineModel::Cc800 => {
                require(&self.rom, "system ROM")?;
                require(&self.nor, "NOR Flash")?;
                reject(&self.nand, "NAND Flash")?;
                reject(&self.nand0, "NAND0")?;
                reject(&self.page12, "page12 Flash")?;
            }
            MachineModel::Gp150
            | MachineModel::Gp160
            | MachineModel::Pc506
            | MachineModel::Pc530 => {
                require(&self.rom, "system ROM")?;
                reject(&self.nor, "NOR Flash")?;
                reject(&self.nand, "NAND Flash")?;
                reject(&self.nand0, "NAND0")?;
                reject(&self.page12, "page12 Flash")?;
            }
            MachineModel::Nc2000 => {
                reject(&self.rom, "system ROM")?;
                require(&self.nor, "NOR Flash")?;
                require(&self.nand, "NAND Flash")?;
                require(&self.nand0, "NAND0")?;
                reject(&self.page12, "page12 Flash")?;
            }
            MachineModel::Nc2600c
            | MachineModel::Nc3000
            | MachineModel::Tc1000
            | MachineModel::Tc1000s
            | MachineModel::Tc808 => {
                reject(&self.rom, "system ROM")?;
                require(&self.nor, "NOR Flash")?;
                require(&self.nand, "NAND Flash")?;
                reject(&self.page12, "page12 Flash")?;
            }
            MachineModel::Pc1010 => {
                reject(&self.rom, "system ROM")?;
                require(&self.nor, "NOR Flash")?;
                require(&self.nand, "NAND Flash")?;
                require(&self.nand0, "NAND extension Flash")?;
                reject(&self.page12, "page12 Flash")?;
            }
            MachineModel::Pc1300 | MachineModel::Pc2300 | MachineModel::Tc800 => {
                reject(&self.rom, "system ROM")?;
                require(&self.nor, "NOR Flash")?;
                require(&self.nand, "NAND Flash")?;
                reject(&self.nand0, "NAND0")?;
            }
            MachineModel::Tc806
            | MachineModel::Cc100
            | MachineModel::Cc880
            | MachineModel::Cc180
            | MachineModel::Cc300
            | MachineModel::Cc360
            | MachineModel::Nc360
            | MachineModel::Pc1000a
            | MachineModel::Pc110
            | MachineModel::Pc120
            | MachineModel::Pc200
            | MachineModel::Pc220
            | MachineModel::Pc260
            | MachineModel::Pc270
            | MachineModel::Pc500
            | MachineModel::Pc560
            | MachineModel::Pc700
            | MachineModel::Pc505 => {
                reject(&self.rom, "system ROM")?;
                reject(&self.nor, "NOR Flash")?;
                reject(&self.nand, "NAND Flash")?;
                reject(&self.nand0, "NAND0")?;
                reject(&self.page12, "page12 Flash")?;
            }
        }

        Ok(())
    }

    /// Calculate a stable identity for the complete source firmware set.
    pub fn fingerprint(&self) -> Result<u64> {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut buffer = [0u8; 64 * 1024];
        for (slot, path) in [&self.rom, &self.nor, &self.nand, &self.nand0, &self.page12]
            .into_iter()
            .enumerate()
        {
            hash = fnv1a(hash, &[slot as u8, u8::from(path.is_some())]);
            let Some(path) = path else {
                continue;
            };
            let file = std::fs::File::open(path)?;
            hash = fnv1a(hash, &file.metadata()?.len().to_le_bytes());
            let mut reader = BufReader::new(file);
            loop {
                let count = reader.read(&mut buffer)?;
                if count == 0 {
                    break;
                }
                hash = fnv1a(hash, &buffer[..count]);
            }
        }
        Ok(hash)
    }
}

pub(crate) fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// A single hardware model implementation.
///
/// The machine owns every hardware component whose behavior differs
/// between models (memory map, IO registers, ROM/Flash storage, keyboard,
/// timers, audio) and exposes a uniform interface to the generic
/// `Emulator` shell, which owns the shared CPU and the frame loop.
pub trait Machine: Send {
    /// Which model this machine implements.
    fn model(&self) -> MachineModel;

    /// Reset the machine to its initial power-on state.
    fn reset(&mut self);

    /// Load system ROM / Flash files.
    fn load_rom(&mut self, files: &RomFiles) -> Result<()>;

    /// Applications already installed in the device's writable Flash.
    fn installed_applications(&self) -> Result<Vec<String>>;

    /// Install an application in the device's writable Flash.
    fn install_application(
        &mut self,
        name: &str,
        payload: &[u8],
        replace: Option<&str>,
    ) -> Result<()>;

    /// Set a keyboard key state (pressed or released).
    fn set_key(&mut self, key_id: u8, pressed: bool);

    /// Whether the device is currently in sleep mode.
    fn is_sleeping(&self) -> bool;

    /// Execute one CPU instruction. Returns the number of cycles consumed.
    fn step(&mut self, cpu: &mut Cpu) -> u64;

    /// CPU cycles executed for one host video frame.
    fn cycles_per_frame(&self) -> u64 {
        crate::lcd::CYCLES_PER_FRAME
    }

    /// Host video refresh rate for this machine.
    fn frame_rate(&self) -> u32 {
        crate::lcd::FRAME_RATE
    }

    /// Execute one video frame.
    fn run_frame(&mut self, cpu: &mut Cpu) {
        let target_cycles = self.cycles_per_frame();
        let mut cycles_this_frame = 0u64;
        while cycles_this_frame < target_cycles {
            cycles_this_frame += self.step(cpu);
        }
        self.end_of_frame(cpu);
    }

    /// Called once per frame after the CPU has run. Machines update their
    /// LCD framebuffer and handle wake-up here.
    fn end_of_frame(&mut self, cpu: &mut Cpu);

    /// Read a memory/IO address for debugging (no side effects).
    fn peek(&self, addr: u16) -> u8;

    /// Read a little-endian 16-bit word for debugging.
    fn peek_u16(&self, addr: u16) -> u16;

    /// Access the LCD controller.
    fn lcd(&self) -> &Lcd;

    /// Mutable access to the LCD controller.
    fn lcd_mut(&mut self) -> &mut Lcd;

    /// Drain pending audio samples.
    fn drain_audio(&mut self, out: &mut Vec<i16>);

    /// Load a NOR Flash dump from disk (models without NOR can leave the
    /// default implementation).
    fn load_nor(&mut self, _path: &Path) -> Result<()> {
        anyhow::bail!("NOR Flash loading is not supported for this model")
    }

    /// Persist NOR Flash contents to disk.
    fn save_nor(&self, _path: &Path) -> Result<()> {
        anyhow::bail!("NOR Flash saving is not supported for this model")
    }

    /// Enable/disable speed-up mode.
    fn set_speed_up(&mut self, _speed_up: bool) {}

    /// Capture a save state.
    fn save_state(&self, cpu: &Cpu) -> SaveState;

    /// Restore a save state.
    fn load_state(&mut self, cpu: &mut Cpu, state: &SaveState);

    /// Serialize the complete model-specific state for persistent sessions.
    fn save_persistent_state(&self) -> Result<Vec<u8>>;

    /// Restore model-specific state from a persistent session.
    fn load_persistent_state(&mut self, data: &[u8]) -> Result<()>;

    /// Re-apply a pending standby wake after a frontend releases all keys.
    ///
    /// Frontends clear the key matrix after loading a session or save state
    /// to avoid stuck keys; a standby wake key must be pressed again so the
    /// firmware sees the wake press during boot.
    fn rearm_standby_wake_if_needed(&mut self) {}

    /// Identify immutable firmware that is intentionally omitted from sessions.
    fn persistent_state_identity(&self) -> u64 {
        0
    }
}

/// Shared hardware component types that machines embed.
///
/// Re-exported so machine implementations can construct them without
/// depending on the internal module paths.
pub use crate::audio::Audio as SharedAudio;
pub use crate::flash::Flash as SharedFlash;
pub use crate::input::Input as SharedInput;
pub use crate::timer::Timer as SharedTimer;

#[cfg(test)]
mod tests {
    use super::{MachineModel, RomFiles};
    use std::path::PathBuf;

    #[test]
    fn firmware_fingerprint_depends_on_slot_and_content() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("first.bin");
        let renamed = directory.path().join("renamed.bin");
        let different = directory.path().join("different.bin");
        std::fs::write(&first, b"firmware").unwrap();
        std::fs::write(&renamed, b"firmware").unwrap();
        std::fs::write(&different, b"different").unwrap();

        let rom = RomFiles::new(Some(first), None, None, None)
            .fingerprint()
            .unwrap();
        let same_rom = RomFiles::new(Some(renamed.clone()), None, None, None)
            .fingerprint()
            .unwrap();
        let nor = RomFiles::new(None, Some(renamed), None, None)
            .fingerprint()
            .unwrap();
        let other_rom = RomFiles::new(Some(different), None, None, None)
            .fingerprint()
            .unwrap();

        assert_eq!(rom, same_rom);
        assert_ne!(rom, nor);
        assert_ne!(rom, other_rom);
    }

    #[test]
    fn desktop_tc_models_select_a_complete_pair_without_mixing_images() {
        for model in [MachineModel::Tc1000s, MachineModel::Tc808] {
            let root = tempfile::tempdir().unwrap();
            let dir = root.path().join("wqxemu").join(model.name());
            std::fs::create_dir_all(&dir).unwrap();
            let resolve = || RomFiles::for_model(root.path(), model);
            std::fs::write(dir.join("obj.bin"), []).unwrap();
            assert!(resolve().is_err());
            std::fs::write(dir.join("nd.bin"), []).unwrap();
            let pair = resolve().unwrap();
            assert_eq!(pair.nor, Some(dir.join("obj.bin")));
            assert_eq!(pair.nand, Some(dir.join("nd.bin")));
            std::fs::write(dir.join(model.nor_file_name()), []).unwrap();
            assert!(resolve().is_err());
            std::fs::write(dir.join(format!("{}.nand", model.name())), []).unwrap();
            assert_eq!(
                resolve().unwrap().nand,
                Some(dir.join(format!("{}.nand", model.name())))
            );
        }
    }

    #[test]
    fn for_model_reads_the_fixed_names() {
        let root = tempfile::tempdir().unwrap();
        let nc1020 = root.path().join("wqxemu").join("nc1020");
        std::fs::create_dir_all(&nc1020).unwrap();
        std::fs::write(nc1020.join("obj_lu.bin"), b"rom").unwrap();
        std::fs::write(nc1020.join("nc1020.fls"), b"nor").unwrap();
        std::fs::write(nc1020.join("notes.txt"), b"ignored").unwrap();

        let files = RomFiles::for_model(root.path(), MachineModel::Nc1020).unwrap();
        assert_eq!(files.rom, Some(nc1020.join("obj_lu.bin")));
        assert_eq!(files.nor, Some(nc1020.join("nc1020.fls")));
        assert!(files.nand.is_none());
        assert!(files.nand0.is_none());

        let nc2000 = root.path().join("wqxemu").join("nc2000");
        std::fs::create_dir_all(&nc2000).unwrap();
        for name in ["nc2000.nor", "nc2000.nand", "nc2000.nand0"] {
            std::fs::write(nc2000.join(name), b"flash").unwrap();
        }

        let files = RomFiles::for_model(root.path(), MachineModel::Nc2000).unwrap();
        assert!(files.rom.is_none());
        assert!(files.nor.is_some());
        assert!(files.nand.is_some());
        assert!(files.nand0.is_some());

        let nc3000 = root.path().join("wqxemu").join("nc3000");
        std::fs::create_dir_all(&nc3000).unwrap();
        std::fs::write(nc3000.join("nc3000.nor"), b"nor").unwrap();
        std::fs::write(nc3000.join("nc3000.nand"), b"nand").unwrap();
        let files = RomFiles::for_model(root.path(), MachineModel::Nc3000).unwrap();
        assert!(files.nand0.is_none(), "nc3000.nand0 is optional");

        for model in [
            MachineModel::Nc2600c,
            MachineModel::Tc1000,
            MachineModel::Tc1000s,
            MachineModel::Tc808,
        ] {
            let dir = root.path().join("wqxemu").join(model.name());
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(format!("{}.nor", model.name())), b"nor").unwrap();
            std::fs::write(dir.join(format!("{}.nand", model.name())), b"nand").unwrap();
            let files = RomFiles::for_model(root.path(), model).unwrap();
            assert!(files.nor.is_some());
            assert!(files.nand.is_some());
            assert!(files.nand0.is_none());
            assert!(files.page12.is_none());
        }

        let tc800 = root.path().join("wqxemu").join("tc800");
        std::fs::create_dir_all(&tc800).unwrap();
        std::fs::write(tc800.join("tc800.nor"), b"nor").unwrap();
        std::fs::write(tc800.join("tc800.nand"), b"nand").unwrap();
        std::fs::write(tc800.join("tc800.page12"), b"p12").unwrap();
        let files = RomFiles::for_model(root.path(), MachineModel::Tc800).unwrap();
        assert!(files.nor.is_some());
        assert!(files.nand.is_some());
        assert!(files.page12.is_some());
        assert!(files.nand0.is_none());
    }

    #[test]
    fn for_model_rejects_missing_and_misnamed_files() {
        let root = tempfile::tempdir().unwrap();
        let nc1020 = root.path().join("wqxemu").join("nc1020");
        std::fs::create_dir_all(&nc1020).unwrap();
        std::fs::write(nc1020.join("OBJ_LU.BIN"), b"rom").unwrap();
        std::fs::write(nc1020.join("nc1020.fls"), b"nor").unwrap();

        let error = RomFiles::for_model(root.path(), MachineModel::Nc1020).unwrap_err();
        assert!(error.to_string().contains("obj_lu.bin"), "{error}");

        let empty = tempfile::tempdir().unwrap();
        let error = RomFiles::for_model(empty.path(), MachineModel::Nc1020).unwrap_err();
        assert!(
            error.to_string().contains("Firmware directory not found"),
            "{error}"
        );
    }

    #[test]
    fn pc1010_is_a_firmware_model_with_three_required_files() {
        assert!(!MachineModel::Pc1010.is_preview());
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("wqxemu").join("pc1010");
        std::fs::create_dir_all(&dir).unwrap();
        let missing = RomFiles::for_model(root.path(), MachineModel::Pc1010).unwrap_err();
        assert!(missing.to_string().contains("obj.bin"), "{missing}");
        for name in ["obj.bin", "nd.bin", "nd.fls"] {
            std::fs::write(dir.join(name), b"flash").unwrap();
        }
        let files = RomFiles::for_model(root.path(), MachineModel::Pc1010).unwrap();
        assert!(files.rom.is_none());
        assert_eq!(files.nor, Some(dir.join("obj.bin")));
        assert_eq!(files.nand, Some(dir.join("nd.bin")));
        assert_eq!(files.nand0, Some(dir.join("nd.fls")));
        files.validate_for_model(MachineModel::Pc1010).unwrap();

        let missing_ext = RomFiles::new(None, files.nor.clone(), files.nand.clone(), None);
        assert!(missing_ext
            .validate_for_model(MachineModel::Pc1010)
            .is_err());
    }

    #[test]
    fn firmware_sets_are_validated_for_the_selected_model() {
        let rom_and_nor = RomFiles::new(
            Some(PathBuf::from("system.bin")),
            Some(PathBuf::from("flash.nor")),
            None,
            None,
        );
        assert!(rom_and_nor.validate_for_model(MachineModel::Nc1020).is_ok());
        assert!(rom_and_nor.validate_for_model(MachineModel::Pc1000).is_ok());
        assert!(rom_and_nor.validate_for_model(MachineModel::Cc800).is_ok());

        let nc2000 = RomFiles::new(
            None,
            Some(PathBuf::from("flash.nor")),
            Some(PathBuf::from("flash.nand")),
            Some(PathBuf::from("flash.nand0")),
        );
        assert!(nc2000.validate_for_model(MachineModel::Nc2000).is_ok());
        assert!(nc2000.validate_for_model(MachineModel::Nc3000).is_ok());

        let missing_nand0 = RomFiles::new(
            None,
            Some(PathBuf::from("flash.nor")),
            Some(PathBuf::from("flash.nand")),
            None,
        );
        assert!(missing_nand0
            .validate_for_model(MachineModel::Nc2000)
            .is_err());
        assert!(missing_nand0
            .validate_for_model(MachineModel::Nc3000)
            .is_ok());

        let unexpected_rom = RomFiles::new(
            Some(PathBuf::from("system.bin")),
            Some(PathBuf::from("flash.nor")),
            Some(PathBuf::from("flash.nand")),
            None,
        );
        assert!(unexpected_rom
            .validate_for_model(MachineModel::Nc3000)
            .is_err());

        for model in [
            MachineModel::Tc1000,
            MachineModel::Tc1000s,
            MachineModel::Tc808,
        ] {
            assert!(nc2000.validate_for_model(model).is_ok());
            assert!(missing_nand0.validate_for_model(model).is_ok());
        }
        assert!(nc2000.validate_for_model(MachineModel::Nc2600c).is_ok());
        assert!(missing_nand0
            .validate_for_model(MachineModel::Nc2600c)
            .is_ok());
        let tc800 = RomFiles::new(
            None,
            Some(PathBuf::from("tc800.nor")),
            Some(PathBuf::from("tc800.nand")),
            None,
        );
        let mut tc800_with_p12 = tc800.clone();
        tc800_with_p12.page12 = Some(PathBuf::from("tc800.page12"));
        assert!(tc800.validate_for_model(MachineModel::Tc800).is_ok());
        assert!(tc800_with_p12
            .validate_for_model(MachineModel::Tc800)
            .is_ok());
        assert!(nc2000.validate_for_model(MachineModel::Tc800).is_err());
        assert!(tc800_with_p12
            .validate_for_model(MachineModel::Nc3000)
            .is_err());
    }
}
