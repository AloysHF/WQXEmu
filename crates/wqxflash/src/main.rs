mod block;
mod gffs;
mod nand;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use tempfile::NamedTempFile;
use wqxemu_core::{MachineModel, RomFiles};

const BANK_SIZE: usize = 0x8000;

#[derive(Clone, Copy, ValueEnum)]
enum Model {
    Nc1020,
    Pc1000,
    Cc800,
    Nc2000,
    Nc3000,
}

impl From<Model> for MachineModel {
    fn from(model: Model) -> Self {
        match model {
            Model::Nc1020 => Self::Nc1020,
            Model::Pc1000 => Self::Pc1000,
            Model::Cc800 => Self::Cc800,
            Model::Nc2000 => Self::Nc2000,
            Model::Nc3000 => Self::Nc3000,
        }
    }
}

#[derive(Parser)]
#[command(about = "Import WQX applications into a copy of a flash image")]
struct Cli {
    #[arg(long, value_enum)]
    model: Model,
    #[arg(long, default_value = "system")]
    system_dir: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List installed applications and their storage locations.
    Ls,
    /// Install a native application in a new flash image.
    Inject {
        file: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// Replace this exact installed name.
        #[arg(long)]
        replace: Option<String>,
        /// New path outside the source system directory.
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let model = cli.model.into();
    let files = RomFiles::for_model(&cli.system_dir, model)?;
    let nor = files.nor.context("The selected model has no NOR image")?;
    let mut image = fs::read(&nor).with_context(|| format!("Read {}", nor.display()))?;
    let nand = files
        .nand
        .map(|path| fs::read(&path).with_context(|| format!("Read {}", path.display())))
        .transpose()?;
    let swapped = match cli.model {
        Model::Nc1020 => {
            if image.len() != 0x100000 {
                bail!("Expected a 1 MiB NC1020 NOR image");
            }
            true
        }
        Model::Cc800 | Model::Pc1000 => block::is_swapped(cli.model, &image)?,
        Model::Nc2000 | Model::Nc3000 => false,
    };
    if swapped {
        swap_bank_halves(&mut image);
    }

    match cli.command {
        Command::Ls => match cli.model {
            Model::Nc1020 => gffs::list(&image)?,
            Model::Cc800 | Model::Pc1000 => block::list(&image),
            Model::Nc2000 | Model::Nc3000 => {
                nand::list(cli.model, &image, &nand.context("Missing NAND image")?)?
            }
        },
        Command::Inject {
            file,
            name,
            replace,
            out,
        } => {
            let name = name
                .as_deref()
                .or_else(|| file.file_name()?.to_str())
                .context("Provide an ASCII application name with --name")?;
            let encoded = encode_name(name)?;
            let payload = fs::read(&file).with_context(|| format!("Read {}", file.display()))?;
            let mut output = match cli.model {
                Model::Nc1020 => {
                    gffs::inject(&mut image, &encoded, &payload, replace.as_deref())?;
                    image
                }
                Model::Cc800 | Model::Pc1000 => {
                    block::inject(
                        &mut image,
                        &encoded,
                        &payload,
                        replace.as_deref(),
                        cli.model,
                    )?;
                    image
                }
                Model::Nc2000 | Model::Nc3000 => {
                    let mut nand = nand.context("Missing NAND image")?;
                    nand::replace(
                        cli.model,
                        &image,
                        &mut nand,
                        &encoded,
                        &payload,
                        replace.as_deref(),
                    )?;
                    nand
                }
            };
            if swapped {
                swap_bank_halves(&mut output);
            }
            write_new_image(&cli.system_dir, &out, &output)?;
            println!("Installed {name} in {}", out.display());
        }
    }
    Ok(())
}

fn swap_bank_halves(image: &mut [u8]) {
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

fn write_new_image(system_dir: &Path, out: &Path, bytes: &[u8]) -> Result<()> {
    let parent = out
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent
        .canonicalize()
        .with_context(|| format!("Resolve output directory {}", parent.display()))?;
    let source = system_dir.canonicalize()?;
    if parent.starts_with(source) {
        bail!("Output must be outside the source system directory");
    }
    let destination = parent.join(out.file_name().context("Output needs a file name")?);
    let mut temp = NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(&destination)
        .map_err(|error| error.error)
        .with_context(|| format!("Write new image {}", destination.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_new_and_outside_the_source() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("system");
        fs::create_dir(&source).unwrap();
        assert!(write_new_image(&source, &source.join("new.fls"), b"image").is_err());
        let output = directory.path().join("new.fls");
        write_new_image(&source, &output, b"original").unwrap();
        assert!(write_new_image(&source, &output, b"replacement").is_err());
        assert_eq!(fs::read(output).unwrap(), b"original");
    }
}
