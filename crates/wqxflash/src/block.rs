use std::ops::Range;

use anyhow::{bail, Context, Result};

use crate::{display_name, swap_bank_halves, Model, BANK_SIZE};

const FIRST_BANK: usize = 2;
const LAST_BANK: usize = 13;
const HEADER_SIZE: usize = 24;
const NOR_SIZE: usize = 16 * BANK_SIZE;
const INFO_SIGNATURE: [u8; 7] = [0x2A, 0xBD, 0xF0, 0xD4, 0xB6, 0xBC, 0xFB];

struct Entry {
    name: String,
    banks: Range<usize>,
}

pub fn is_swapped(model: Model, image: &[u8]) -> Result<bool> {
    if image.len() != NOR_SIZE {
        bail!("Expected a 512 KiB NOR image");
    }
    let logical = image.starts_with(&INFO_SIGNATURE);
    let swapped = image[BANK_SIZE / 2..].starts_with(&INFO_SIGNATURE);
    match (model, logical, swapped) {
        (_, false, true) => Ok(true),
        (Model::Pc1000, true, false) => Ok(false),
        _ => bail!("Unrecognized NOR image layout for this model"),
    }
}

pub fn list(image: &[u8]) {
    for entry in entries(image) {
        println!("bank {:2}  {}", entry.banks.start, entry.name);
    }
}

fn block_header(bank: &[u8]) -> bool {
    bank.starts_with(&[0x40, 0])
}

fn erased(bank: &[u8]) -> bool {
    bank.iter().all(|&byte| byte == 0xff)
}

fn bank(image: &[u8], index: usize) -> &[u8] {
    &image[index * BANK_SIZE..(index + 1) * BANK_SIZE]
}

fn entries(image: &[u8]) -> Vec<Entry> {
    let mut files = Vec::new();
    let mut index = FIRST_BANK;
    while index <= LAST_BANK {
        let header = bank(image, index);
        if !block_header(header) {
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end <= LAST_BANK {
            let next = bank(image, end);
            if block_header(next) || erased(next) {
                break;
            }
            end += 1;
        }
        files.push(Entry {
            name: display_name(&header[2..18]),
            banks: index..end,
        });
        index = end;
    }
    files
}

fn native_program(bytes: &[u8]) -> bool {
    matches!(
        bytes.get(..6),
        Some([0x4c, _, 0x40..=0xbf, 0xa5, 0xaa, 0x55])
    )
}

fn application_image(name: &[u8; 16], payload: &[u8]) -> Result<Vec<u8>> {
    let mut image = if native_program(payload) {
        let count = (HEADER_SIZE + payload.len()).div_ceil(BANK_SIZE);
        if count > LAST_BANK - FIRST_BANK + 1 {
            bail!("Application is too large for the file area");
        }
        let mut wrapped = vec![0xff; count * BANK_SIZE];
        wrapped[..HEADER_SIZE].fill(0);
        wrapped[0] = 0x40;
        wrapped[HEADER_SIZE..HEADER_SIZE + payload.len()].copy_from_slice(payload);
        wrapped
    } else if !payload.is_empty()
        && payload.len() <= (LAST_BANK - FIRST_BANK + 1) * BANK_SIZE
        && payload.len().is_multiple_of(BANK_SIZE)
    {
        let mut formatted = payload.to_vec();
        if formatted[BANK_SIZE / 2..].starts_with(&[0x40, 0])
            && native_program(&formatted[BANK_SIZE / 2 + HEADER_SIZE..])
        {
            swap_bank_halves(&mut formatted);
        }
        if !block_header(&formatted) || !native_program(&formatted[HEADER_SIZE..]) {
            bail!("Expected a native PC1000/CC800 BIN application or a formatted NOR bank image");
        }
        formatted
    } else {
        bail!("Expected a native PC1000/CC800 BIN application or a formatted NOR bank image");
    };
    for continuation in image.as_chunks::<BANK_SIZE>().0.iter().skip(1) {
        if erased(continuation) || block_header(continuation) {
            bail!("Ambiguous continuation bank in the application image");
        }
    }
    image[2..18].copy_from_slice(name);
    Ok(image)
}

pub fn inject(
    image: &mut [u8],
    name: &[u8; 16],
    payload: &[u8],
    replace: Option<&str>,
    model: Model,
) -> Result<()> {
    let application = application_image(name, payload)?;
    let count = application.len() / BANK_SIZE;
    let entries = entries(image);
    let name = display_name(name);

    let old = replace
        .map(|target| {
            let mut matches = entries
                .iter()
                .filter(|entry| entry.name.eq_ignore_ascii_case(target));
            let entry = matches
                .next()
                .with_context(|| format!("No application named {target}"))?;
            if matches.next().is_some() {
                bail!("More than one application matches {target}");
            }
            Ok(entry)
        })
        .transpose()?;
    if entries.iter().any(|entry| {
        entry.name.eq_ignore_ascii_case(&name) && old.is_none_or(|old| old.banks != entry.banks)
    }) {
        bail!("Application {name} already exists; specify --replace");
    }

    let usable =
        |index| old.is_some_and(|entry| entry.banks.contains(&index)) || erased(bank(image, index));
    let last_start = LAST_BANK + 1 - count;
    let start = old
        .map(|entry| entry.banks.start)
        .filter(|&start| start <= last_start && (start..start + count).all(usable))
        .or_else(|| (FIRST_BANK..=last_start).find(|&start| (start..start + count).all(usable)))
        .context("No contiguous free banks for this application")?;

    // The tested CC800 firmware lists the first five file entries by bank.
    if matches!(model, Model::Cc800)
        && entries
            .iter()
            .filter(|entry| {
                entry.banks.start < start && old.is_none_or(|old| old.banks != entry.banks)
            })
            .count()
            >= 5
    {
        bail!("Application would fall outside the CC800 application list; replace a visible entry");
    }

    if let Some(entry) = old {
        let range = entry.banks.start * BANK_SIZE..entry.banks.end * BANK_SIZE;
        image[range].fill(0xff);
    }
    image[start * BANK_SIZE..(start + count) * BANK_SIZE].copy_from_slice(&application);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_name;

    const PROGRAM: [u8; 7] = [0x4c, 0x1e, 0x40, 0xa5, 0xaa, 0x55, 0x60];

    #[test]
    fn injection_keeps_unknown_banks_and_requires_exact_replacement() {
        let mut nor = vec![0xff; NOR_SIZE];
        nor[FIRST_BANK * BANK_SIZE] = 0x7e;
        let old = encode_name("OLD.BIN").unwrap();
        inject(&mut nor, &old, &PROGRAM, None, Model::Pc1000).unwrap();
        assert_eq!(nor[FIRST_BANK * BANK_SIZE], 0x7e);
        assert_eq!(entries(&nor)[0].banks, 3..4);

        let before = nor.clone();
        assert!(inject(&mut nor, &old, &PROGRAM, Some("MISSING"), Model::Pc1000).is_err());
        assert!(inject(&mut nor, &old, &PROGRAM, None, Model::Pc1000).is_err());
        assert_eq!(nor, before);
    }

    #[test]
    fn half_swapped_application_is_not_wrapped_twice() {
        let name = encode_name("GAME.BIN").unwrap();
        let expected = application_image(&name, &PROGRAM).unwrap();
        let mut swapped = expected.clone();
        swap_bank_halves(&mut swapped);
        assert_eq!(application_image(&name, &swapped).unwrap(), expected);
    }
}
