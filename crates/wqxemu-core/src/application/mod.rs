mod block;
mod gffs;
mod nand;

use anyhow::{bail, Context, Result};
use std::io::Read;
use std::path::Path;

use crate::machine::fnv1a;
use crate::memory::BANK_SIZE;
use crate::MachineModel as Model;

/// The maximum supported size of an application, including its header.
pub const MAX_SIZE: usize = 12 * BANK_SIZE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
    Bin,
    Bas,
    Lav,
}

impl Format {
    pub fn from_extension(ext: &str) -> Option<Self> {
        if ext.eq_ignore_ascii_case("bin") {
            Some(Self::Bin)
        } else if ext.eq_ignore_ascii_case("bas") {
            Some(Self::Bas)
        } else if ext.eq_ignore_ascii_case("lav") {
            Some(Self::Lav)
        } else {
            None
        }
    }

    fn from_name(name: &str) -> Self {
        name.rsplit_once('.')
            .and_then(|(_, ext)| Self::from_extension(ext))
            .unwrap_or(Self::Bin)
    }
}

/// Read an application without allocating space for oversized content.
pub fn read_program(path: &Path) -> Result<Vec<u8>> {
    let mut payload = Vec::new();
    std::fs::File::open(path)
        .with_context(|| format!("Open {}", path.display()))?
        .take((MAX_SIZE + 1) as u64)
        .read_to_end(&mut payload)?;
    if payload.len() > MAX_SIZE {
        bail!("Application is too large");
    }
    Ok(payload)
}

/// Identify a program and its device filename for content-specific sessions.
pub fn fingerprint(name: &str, payload: &[u8]) -> u64 {
    let hash = fnv1a(0xcbf2_9ce4_8422_2325, name.as_bytes());
    fnv1a(fnv1a(hash, &[0]), payload)
}

/// Check that a name can be stored in the selected model's directory.
pub fn validate_name(model: Model, name: &str) -> Result<()> {
    encode_name(name)?;
    let format = Format::from_name(name);
    match format {
        Format::Bas if model != Model::Nc1020 => bail!("GVBASIC BAS import requires NC1020"),
        Format::Lav if model != Model::Nc3000 => bail!("LAV import requires NC3000"),
        _ => {}
    }
    if matches!(
        model,
        Model::Nc2000
            | Model::Nc2600c
            | Model::Nc3000
            | Model::Tc1000
            | Model::Tc1000s
            | Model::Tc808
    ) {
        let extension = if format == Format::Lav {
            ".lav"
        } else {
            ".bin"
        };
        if name.len() > 13 || !name.to_ascii_lowercase().ends_with(extension) {
            bail!("Use a {extension} device filename of at most 13 ASCII characters");
        }
    }
    Ok(())
}

pub(crate) fn list(model: Model, nor: &[u8], nand: Option<&[u8]>) -> Result<Vec<String>> {
    match model {
        Model::Nc1020 => gffs::list(nor),
        Model::Cc800 | Model::Pc1000 => {
            block::validate(nor)?;
            Ok(block::list(nor))
        }
        Model::Nc2000 | Model::Nc2600c => {
            nand::list(model, nor, nand.context("Missing NAND image")?)
        }
        Model::Nc3000 | Model::Tc1000 | Model::Tc1000s | Model::Tc808 => {
            nand::list(model, nor, nand.context("Missing NAND image")?)
        }
        Model::Tc800
        | Model::Tc806
        | Model::Cc100
        | Model::Cc180
        | Model::Cc300
        | Model::Cc360
        | Model::Nc360
        | Model::Pc1000a
        | Model::Pc110
        | Model::Pc120
        | Model::Pc200
        | Model::Pc220
        | Model::Pc260
        | Model::Pc270
        | Model::Pc500
        | Model::Pc530
        | Model::Pc560
        | Model::Pc700
        | Model::Gp150
        | Model::Gp160
        | Model::Pc505
        | Model::Pc506
        | Model::Pc1010
        | Model::Pc1300
        | Model::Pc2300
        | Model::Cc880 => Ok(Vec::new()),
    }
}

pub(crate) fn install(
    model: Model,
    nor: &mut [u8],
    nand: Option<&mut [u8]>,
    name: &str,
    payload: &[u8],
    replace: Option<&str>,
) -> Result<()> {
    validate_name(model, name)?;
    let format = Format::from_name(name);
    let name = encode_name(name)?;
    if payload.len() > MAX_SIZE {
        bail!("Application is too large");
    }
    match model {
        Model::Nc1020 => gffs::inject(nor, &name, payload, replace, format),
        Model::Cc800 | Model::Pc1000 => block::inject(nor, &name, payload, replace, model),
        Model::Nc2000 | Model::Nc2600c => nand::replace(
            model,
            nor,
            nand.context("Missing NAND image")?,
            &name,
            payload,
            replace,
        ),
        Model::Nc3000 | Model::Tc1000 | Model::Tc1000s | Model::Tc808 => nand::replace(
            model,
            nor,
            nand.context("Missing NAND image")?,
            &name,
            payload,
            replace,
        ),
        Model::Pc530 => bail!("PC530 application installation is not supported"),
        Model::Tc800 => bail!("TC800 application installation is not supported"),
        Model::Tc806
        | Model::Cc100
        | Model::Cc180
        | Model::Cc300
        | Model::Cc360
        | Model::Nc360
        | Model::Pc1000a
        | Model::Pc110
        | Model::Pc120
        | Model::Pc200
        | Model::Pc220
        | Model::Pc260
        | Model::Pc270
        | Model::Pc500
        | Model::Pc560
        | Model::Pc700
        | Model::Gp150
        | Model::Gp160
        | Model::Pc505
        | Model::Pc506
        | Model::Pc1010
        | Model::Pc1300
        | Model::Pc2300
        | Model::Cc880 => {
            bail!("{} is not supported yet", model.name().to_uppercase())
        }
    }
}

pub(crate) fn swap_bank_halves(image: &mut [u8]) {
    for bank in image.as_chunks_mut::<BANK_SIZE>().0 {
        bank.rotate_left(BANK_SIZE / 2);
    }
}

fn encode_name(name: &str) -> Result<[u8; 16]> {
    if name.is_empty()
        || name.len() > 16
        || name.trim() != name
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"\\/:*?\"<>|".contains(&byte) || byte == b' ')
    {
        bail!("Application name must be 1 to 16 ASCII characters with no path separators or surrounding spaces");
    }
    let mut encoded = [b' '; 16];
    encoded[..name.len()].copy_from_slice(name.as_bytes());
    Ok(encoded)
}

fn display_name(bytes: &[u8]) -> String {
    let trimmed = bytes
        .iter()
        .rposition(|byte| !matches!(byte, b' ' | 0))
        .map_or(&[][..], |last| &bytes[..=last]);
    let mut name = String::new();
    for &byte in trimmed {
        if byte.is_ascii_graphic() || byte == b' ' {
            name.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            write!(&mut name, "\\x{byte:02X}").expect("writing to a string");
        }
    }
    name
}
