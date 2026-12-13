use anyhow::{bail, Context, Result};

use super::{display_name, Format};

const CLUSTER_SIZE: usize = 0x1000;
const CLUSTERS: usize = 128;
const ENTRY_SIZE: usize = 32;
const TABLE_OFFSET: usize = 16;
const CLUSTER_MARKER: u8 = 0x5e;
const APPLICATION_DIRECTORY: usize = 0x22000;
const BANK_CLUSTERS: usize = 8;

struct Entry {
    offset: usize,
    name: String,
    length: usize,
    group: u8,
    first: u8,
}

struct Layout {
    table: usize,
    entries: Vec<Entry>,
    free_entry: Option<usize>,
}

fn record(image: &[u8], table: usize, cluster: usize) -> &[u8] {
    let offset = table + cluster * 4;
    &image[offset..offset + 4]
}

fn read_layout(image: &[u8]) -> Result<Layout> {
    let mut headers = image[..CLUSTERS * CLUSTER_SIZE]
        .as_chunks::<CLUSTER_SIZE>()
        .0
        .iter()
        .enumerate()
        .filter(|(index, cluster)| {
            cluster.starts_with(b"WQXFlashSX")
                && record(&cluster[..], TABLE_OFFSET, *index) == [0xff, 0x5f, 0xff, 3]
        });
    let (table_cluster, _) = headers
        .next()
        .context("No supported NC1020 allocation table")?;
    if headers.next().is_some() {
        bail!("Multiple NC1020 allocation tables");
    }
    let table = table_cluster * CLUSTER_SIZE + TABLE_OFFSET;
    if record(image, table, APPLICATION_DIRECTORY / CLUSTER_SIZE) != [3, CLUSTER_MARKER, 0, 0xc2] {
        bail!("Unrecognized NC1020 application directory");
    }

    let mut entries = Vec::new();
    let mut free_entry = None;
    for offset in (APPLICATION_DIRECTORY + ENTRY_SIZE..APPLICATION_DIRECTORY + CLUSTER_SIZE)
        .step_by(ENTRY_SIZE)
    {
        let bytes = &image[offset..offset + ENTRY_SIZE];
        match bytes[0] {
            0 if bytes[1] == 0 => {
                free_entry.get_or_insert(offset);
            }
            0xff if bytes == [0xff; ENTRY_SIZE] => {
                free_entry.get_or_insert(offset);
            }
            0xc8 => entries.push(Entry {
                offset,
                name: display_name(&bytes[2..18]),
                length: usize::from(u16::from_le_bytes([bytes[24], bytes[25]])),
                first: bytes[26],
                group: bytes[27],
            }),
            _ => {}
        }
    }
    Ok(Layout {
        table,
        entries,
        free_entry,
    })
}

pub fn list(image: &[u8]) -> Result<Vec<String>> {
    Ok(read_layout(image)?
        .entries
        .into_iter()
        .map(|entry| entry.name)
        .collect())
}

fn program_alignment(payload: &[u8]) -> Result<usize> {
    match (payload.get(..3), payload.get(7), payload.len()) {
        (Some([0xaa, 0xa5, 0x5a]), Some(0x4c), 16..=0x2000) => Ok(1),
        (Some([0xae, 0xee, 0xea]), Some(0x4c), 0x2001..=0x8000) => Ok(BANK_CLUSTERS),
        _ => bail!("Expected a decoded NC1020 BIN with its native header (up to 32 KiB)"),
    }
}

fn replaceable_clusters(image: &[u8], layout: &Layout, entry: &Entry) -> Result<Vec<usize>> {
    let mut clusters = Vec::new();
    if entry.first != 0
        || entry.length == 0
        || layout
            .entries
            .iter()
            .any(|other| other.offset != entry.offset && other.group == entry.group)
    {
        bail!(
            "Cannot prove that {} owns its entire allocation group",
            entry.name
        );
    }
    for cluster in 0..CLUSTERS {
        let row = record(image, layout.table, cluster);
        if row[0] == entry.group && row[1] == CLUSTER_MARKER {
            if row[3] != 0xc2 {
                bail!(
                    "Allocation group for {} includes a system cluster",
                    entry.name
                );
            }
            clusters.push((row[2], cluster));
        }
    }
    clusters.sort_unstable();
    if clusters.len() != entry.length.div_ceil(CLUSTER_SIZE)
        || clusters
            .iter()
            .enumerate()
            .any(|(index, &(number, _))| usize::from(number) != index)
    {
        bail!(
            "Allocation group for {} does not match its directory entry",
            entry.name
        );
    }
    Ok(clusters.into_iter().map(|(_, cluster)| cluster).collect())
}

pub fn inject(
    image: &mut [u8],
    name: &[u8; 16],
    payload: &[u8],
    replace: Option<&str>,
    format: Format,
) -> Result<()> {
    let (alignment, flags) = if format == Format::Bas {
        if !(8..=0x2000).contains(&payload.len())
            || !payload.starts_with(&[0])
            || !payload.ends_with(&[0, 0, 0])
            || payload[1..3] == [0, 0]
        {
            bail!("Expected a tokenized GVBASIC program of at most 8 KiB");
        }
        (1, 0xff)
    } else {
        (program_alignment(payload)?, 0xdf)
    };
    let layout = read_layout(image)?;
    let display = display_name(name);
    let old = replace
        .map(|target| {
            let mut matches = layout
                .entries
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
    if layout.entries.iter().any(|entry| {
        entry.name.eq_ignore_ascii_case(&display)
            && old.is_none_or(|old| old.offset != entry.offset)
    }) {
        bail!("Application {display} already exists; specify --replace");
    }

    let (group, entry, reusable) = match old {
        Some(entry) => (
            entry.group,
            entry.offset,
            replaceable_clusters(image, &layout, entry)?,
        ),
        None => {
            let entry = layout
                .free_entry
                .context("No free NC1020 application entry")?;
            let mut used_groups = [false; 256];
            for cluster in 0..CLUSTERS {
                let row = record(image, layout.table, cluster);
                if row[1] == CLUSTER_MARKER {
                    used_groups[usize::from(row[0])] = true;
                }
            }
            for entry in &layout.entries {
                used_groups[usize::from(entry.group)] = true;
            }
            let group = (1..0xff)
                .find(|&group| !used_groups[usize::from(group)])
                .context("No free NC1020 allocation group")?;
            (group, entry, Vec::new())
        }
    };

    let count = payload.len().div_ceil(CLUSTER_SIZE);
    let available = |cluster: usize| {
        reusable.contains(&cluster)
            || (record(image, layout.table, cluster) == [0xff; 4]
                && image[cluster * CLUSTER_SIZE..(cluster + 1) * CLUSTER_SIZE]
                    .iter()
                    .all(|&byte| byte == 0xff))
    };
    let start = (0..=CLUSTERS - count)
        .step_by(alignment)
        .find(|&start| (start..start + count).all(available))
        .context("No free NC1020 clusters with the required alignment")?;

    for cluster in reusable {
        let offset = layout.table + cluster * 4;
        image[offset..offset + 4].fill(0xff);
        image[cluster * CLUSTER_SIZE..(cluster + 1) * CLUSTER_SIZE].fill(0xff);
    }
    for cluster in 0..count {
        let offset = layout.table + (start + cluster) * 4;
        image[offset..offset + 4].copy_from_slice(&[group, CLUSTER_MARKER, cluster as u8, 0xc2]);
    }
    let data = start * CLUSTER_SIZE;
    image[data..data + payload.len()].copy_from_slice(payload);

    let entry = &mut image[entry..entry + ENTRY_SIZE];
    entry.copy_from_slice(&[
        0xc8, flags, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x79, 0, 0, 0xff, 0xff, 0xff,
        0, 0, 0, group, 0, 0xff, 0xff, 0xff,
    ]);
    entry[2..18].copy_from_slice(name);
    entry[24..26].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::encode_name;
    use super::*;

    fn image() -> Vec<u8> {
        let mut image = vec![0xff; CLUSTER_SIZE * CLUSTERS];
        let header = 0x23000;
        image[header..header + 10].copy_from_slice(b"WQXFlashSX");
        let table = header + TABLE_OFFSET;
        image[table + 34 * 4..table + 35 * 4].copy_from_slice(&[3, CLUSTER_MARKER, 0, 0xc2]);
        image[table + 35 * 4..table + 36 * 4].copy_from_slice(&[0xff, 0x5f, 0xff, 3]);
        image
    }

    fn native(length: usize, byte: u8) -> Vec<u8> {
        let mut payload = vec![byte; length];
        let magic = if length <= 0x2000 {
            [0xaa, 0xa5, 0x5a]
        } else {
            [0xae, 0xee, 0xea]
        };
        payload[..3].copy_from_slice(&magic);
        payload[7] = 0x4c;
        payload
    }

    #[test]
    fn growing_an_application_preserves_its_neighbor() {
        let mut nor = image();
        let first = encode_name("FIRST.BIN").unwrap();
        let second = encode_name("NEXT.BIN").unwrap();
        let payload = native(CLUSTER_SIZE, 0xb1);
        inject(
            &mut nor,
            &first,
            &native(CLUSTER_SIZE, 0xa1),
            None,
            Format::Bin,
        )
        .unwrap();
        inject(&mut nor, &second, &payload, None, Format::Bin).unwrap();
        inject(
            &mut nor,
            &first,
            &native(CLUSTER_SIZE * 2, 0xa2),
            Some("FIRST.BIN"),
            Format::Bin,
        )
        .unwrap();

        let layout = read_layout(&nor).unwrap();
        assert_ne!(layout.entries[0].group, layout.entries[1].group);
        assert_eq!(&nor[CLUSTER_SIZE..2 * CLUSTER_SIZE], payload);
    }

    #[test]
    fn large_application_starts_at_a_bank_boundary() {
        let mut nor = image();
        nor[0] = 0;
        let name = encode_name("ALIGNED.BIN").unwrap();
        let payload = native(3 * CLUSTER_SIZE, 0x42);
        inject(&mut nor, &name, &payload, None, Format::Bin).unwrap();
        assert_eq!(&nor[8 * CLUSTER_SIZE..11 * CLUSTER_SIZE], payload);
    }

    #[test]
    fn stores_tokenized_basic_as_a_normal_application_file() {
        let mut nor = image();
        let name = encode_name("CHECK.BAS").unwrap();
        let program = [0, 7, 0x20, 10, 0, 0x80, 0, 0, 0];
        assert!(inject(&mut nor, &name, b"10 END\n", None, Format::Bas).is_err());
        assert!(list(&nor).unwrap().is_empty());
        inject(&mut nor, &name, &program, None, Format::Bas).unwrap();
        assert_eq!(list(&nor).unwrap(), ["CHECK.BAS"]);
        let entry = APPLICATION_DIRECTORY + ENTRY_SIZE;
        assert_eq!(&nor[entry..entry + 2], &[0xc8, 0xff]);
        assert_eq!(&nor[..program.len()], &program);
    }
}
