use anyhow::{bail, Context, Result};

use super::{display_name, Format, Model};

const DATA_SIZE: usize = 512;
const PAGE_SIZE: usize = 528;
const PAGES_PER_BLOCK: usize = 32;
const BLOCK_SIZE: usize = DATA_SIZE * PAGES_PER_BLOCK;
const RAW_BLOCK_SIZE: usize = PAGE_SIZE * PAGES_PER_BLOCK;
const RECORD_SIZE: usize = 32;
const ENTRY_SIZE: usize = 16;
const CHECK_BYTES: std::ops::Range<usize> = 518..523;
const APP_DIR: &[u8] = b"\xd3\xa6\xd3\xc3\xb3\xcc\xd0\xf2";
const LAVA_DIR: &[u8] = b"LAVA";

struct Entry<'a> {
    offset: usize,
    slot: u16,
    name: &'a [u8],
}

struct Layout<'a> {
    journal: &'a [u8],
    directory: usize,
}

fn word(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn active_records(journal: &[u8]) -> impl Iterator<Item = &[u8; RECORD_SIZE]> {
    journal
        .as_chunks::<RECORD_SIZE>()
        .0
        .iter()
        .filter(|entry| entry[4] == 0xc0 && entry[11..14] == [0xff; 3])
}

fn record(journal: &[u8], slot: u16) -> Result<&[u8; RECORD_SIZE]> {
    let mut records = active_records(journal).filter(|entry| word(&entry[..], 0) == slot);
    let record = records
        .next()
        .with_context(|| format!("Missing active allocation for file {slot}"))?;
    if records.next().is_some() {
        bail!("Multiple active NAND allocation records for file {slot}");
    }
    Ok(record)
}

fn block_offset(nand: &[u8], block: u16) -> Result<usize> {
    // The main image starts after the two NAND boot blocks.
    let block = usize::from(block)
        .checked_sub(2)
        .context("NAND allocation references the boot area")?;
    let offset = block * RAW_BLOCK_SIZE;
    if offset + RAW_BLOCK_SIZE > nand.len() {
        bail!("NAND allocation extends past the image");
    }
    Ok(offset)
}

fn file_size(record: &[u8]) -> usize {
    usize::from(word(record, 14)) * BLOCK_SIZE + usize::from(word(record, 16))
}

fn listed_blocks(record: &[u8], count: usize) -> impl Iterator<Item = u16> + '_ {
    (18..30)
        .step_by(2)
        .take(count)
        .map(|offset| word(record, offset))
}

fn page_entries(nand: &[u8], offset: usize) -> impl Iterator<Item = Entry<'_>> {
    nand[offset..offset + DATA_SIZE]
        .as_chunks::<ENTRY_SIZE>()
        .0
        .iter()
        .enumerate()
        .filter_map(move |(position, bytes)| {
            let slot = word(bytes, 0);
            let end = bytes[2..]
                .iter()
                .position(|&byte| byte == 0)
                .map_or(ENTRY_SIZE, |end| end + 2);
            (slot != 0 && slot != 0xffff && end > 2).then_some(Entry {
                offset: offset + position * ENTRY_SIZE,
                slot,
                name: &bytes[2..end],
            })
        })
}

fn directory_entries(nand: &[u8], offset: usize) -> Result<Vec<Entry<'_>>> {
    let mut entries = Vec::new();
    for start in (offset..offset + RAW_BLOCK_SIZE).step_by(PAGE_SIZE) {
        let page = &nand[start..start + PAGE_SIZE];
        if page.iter().all(|&byte| byte == 0xff) {
            continue;
        }
        validate_page(page)?;
        entries.extend(page_entries(nand, start));
    }
    Ok(entries)
}

fn layout<'a>(
    model: Model,
    nor: &'a [u8],
    nand: &[u8],
    directory_name: &[u8],
) -> Result<Option<Layout<'a>>> {
    let pages = nand.len() / PAGE_SIZE;
    let (nor_len, signature, supported_pages) = match model {
        Model::Nc2000 => (0x80000, 0x79, pages == 65536),
        // NC2600C keeps the NC2000 allocation signature; its 32MB dump
        // stores 65,472 main pages alongside a separate 64-page NAND0.
        Model::Nc2600c => (0x80000, 0x79, matches!(pages, 65472 | 65536)),
        Model::Nc3000 => (0x100000, 0x7a, matches!(pages, 131008 | 131072)),
        // TC1000 family: the allocation header carries its own signature byte
        // (0x7B on TC1000) and the NAND may be the 32MB or 64MB variant.
        Model::Tc1000 | Model::Tc1000s | Model::Tc808 => (
            0x100000,
            0x7b,
            matches!(pages, 65472 | 65536 | 131008 | 131072),
        ),
        _ => bail!("This model has no supported NAND layout"),
    };
    if nor.len() != nor_len
        || !nand.len().is_multiple_of(PAGE_SIZE)
        || !supported_pages
        || !nand.starts_with(&[1, 0, 0xba, 0x80, 0xc0, signature])
    {
        bail!("Unrecognized NOR/NAND image layout for this model");
    }
    let journal = &nor[nor_len - 0x20000..];
    let root = record(journal, 0)?;
    if root[2..4] != [0xf7, 0xbf] {
        bail!("Unrecognized root directory record");
    }
    let offset = block_offset(nand, word(root, 18))?;
    if !nand[offset..].starts_with(b"\0\0..\0") {
        bail!("Unrecognized NAND root directory page");
    }
    let mut entries =
        page_entries(nand, offset).filter(|entry| entry.name.eq_ignore_ascii_case(directory_name));
    validate_page(&nand[offset..offset + PAGE_SIZE])?;
    let Some(directory) = entries.next() else {
        return Ok(None);
    };
    if entries.next().is_some() {
        bail!("Multiple application directories in the root page");
    }
    let directory_record = record(journal, directory.slot)?;
    if directory_record[2..4] != [0xff, 0xff]
        || word(directory_record, 14) != 1
        || word(directory_record, 16) != 0
    {
        bail!("Unsupported NAND application directory allocation");
    }
    let directory = block_offset(nand, word(directory_record, 18))?;
    Ok(Some(Layout { journal, directory }))
}

// The TC808 desktop NAND has a factory index in its first main block.
// The last page holds the root, and the preceding pages store one-based
// allocation slots. This index is independent of the writable NOR journal.
fn tc808_factory_apps(nand: &[u8]) -> Result<Vec<String>> {
    let root = RAW_BLOCK_SIZE - PAGE_SIZE;
    validate_page(&nand[root..RAW_BLOCK_SIZE])?;
    let mut dirs = page_entries(nand, root).filter(|entry| entry.name == APP_DIR);
    let slot = dirs
        .next()
        .context("No TC808 factory application directory")?
        .slot;
    if dirs.next().is_some() {
        bail!("Duplicate TC808 application directory");
    }
    let index = (usize::from(slot) - 1) * RECORD_SIZE;
    let page_offset = index / DATA_SIZE * PAGE_SIZE;
    if page_offset >= root {
        bail!("Invalid TC808 factory allocation slot");
    }
    let page = &nand[page_offset..page_offset + PAGE_SIZE];
    validate_page(page)?;
    let allocation = &page[index % DATA_SIZE..][..RECORD_SIZE];
    if word(allocation, 0) != slot
        || allocation[2..6] != [0xff, 0xe0, 0xc0, 0x7b]
        || word(allocation, 14) != 1
        || word(allocation, 16) != 0
    {
        bail!("Invalid TC808 factory directory record");
    }
    let directory = block_offset(nand, word(allocation, 18))?;
    if directory == 0 || !nand[directory..].starts_with(b"\0\0..\0") {
        bail!("Invalid TC808 factory directory block");
    }
    Ok(directory_entries(nand, directory)?
        .into_iter()
        .filter(|e| e.name.ends_with(b".bin"))
        .map(|e| display_name(e.name))
        .collect())
}

fn has_tc808_factory_index(model: Model, nor: &[u8], nand: &[u8]) -> bool {
    model == Model::Tc808
        && nor.len() == 0x100000
        && nor[0xe0000..].iter().all(|&b| b == 0xff)
        && nand.len() >= RAW_BLOCK_SIZE
        && nand.starts_with(&[1, 0, 0xba, 0x80, 0xc0, 0x7b])
        && nand[RAW_BLOCK_SIZE - PAGE_SIZE..].starts_with(b"\0\0..\0")
        && nand[RAW_BLOCK_SIZE - 3..RAW_BLOCK_SIZE] == [0x31, 0xc2, 0xff]
}

pub fn list(model: Model, nor: &[u8], nand: &[u8]) -> Result<Vec<String>> {
    if has_tc808_factory_index(model, nor, nand) {
        return tc808_factory_apps(nand);
    }
    let native = layout(model, nor, nand, APP_DIR)?
        .context("No application directory in the NAND root page")?;
    let mut names: Vec<_> = directory_entries(nand, native.directory)?
        .into_iter()
        .filter(|entry| entry.name.ends_with(b".bin"))
        .map(|entry| display_name(entry.name))
        .collect();
    if model.is_nc3000_family() {
        if let Some(lava) = layout(model, nor, nand, LAVA_DIR)? {
            names.extend(
                directory_entries(nand, lava.directory)?
                    .into_iter()
                    .filter(|entry| entry.name.ends_with(b".lav"))
                    .map(|entry| display_name(entry.name)),
            );
        }
    }
    Ok(names)
}

fn native_program(bytes: &[u8]) -> bool {
    matches!(
        bytes.get(..3),
        Some([0xaa, 0xa5, 0x5a] | [0xae, 0xee, 0xea])
    ) && bytes.len() >= 16
        && bytes[7] == 0x4c
}

fn spare(data: &[u8]) -> [u8; 5] {
    let mut row = 0;
    let mut data_xor = 0;
    for (index, &byte) in data.iter().enumerate() {
        data_xor ^= byte;
        if byte.count_ones() & 1 != 0 {
            row ^= index;
        }
    }

    let parity = (data_xor.count_ones() & 1) as u8;
    let inverse = if parity == 0 { row } else { row ^ 0x1ff };
    let mut column = (inverse >> 8) as u8 | ((row >> 8) as u8) << 4;
    for (index, mask) in [0xaa, 0xcc, 0xf0].into_iter().enumerate() {
        let high = ((data_xor & mask).count_ones() & 1) as u8;
        column |= high << (index + 5) | (high ^ parity) << (index + 1);
    }
    [row as u8, inverse as u8, column, 0xaa, data_xor]
}

fn validate_page(page: &[u8]) -> Result<()> {
    if page[CHECK_BYTES] != spare(&page[..DATA_SIZE]) {
        bail!("Invalid NAND page ECC or checksum in the source image");
    }
    Ok(())
}

fn write_spare(page: &mut [u8]) {
    let check = spare(&page[..DATA_SIZE]);
    page[CHECK_BYTES].copy_from_slice(&check);
}

pub fn replace(
    model: Model,
    nor: &[u8],
    nand: &mut [u8],
    name: &[u8; 16],
    payload: &[u8],
    target: Option<&str>,
) -> Result<()> {
    if has_tc808_factory_index(model, nor, nand) {
        bail!("TC808 factory application index is read-only");
    }
    let mut name = display_name(name);
    let is_lava = Format::from_name(&name) == Format::Lav;
    let (folder, extension) = if is_lava {
        (LAVA_DIR, ".lav")
    } else {
        (APP_DIR, ".bin")
    };
    let is_program = |bytes: &[u8]| {
        if is_lava {
            bytes.len() > 16 && bytes.starts_with(b"LAV\x12")
        } else {
            native_program(bytes)
        }
    };
    let target = target.with_context(|| {
        format!("NAND import requires --replace with an installed {extension} name")
    })?;
    if !is_program(payload) {
        bail!("Expected a decoded {extension} program with its native header");
    }
    let length = name.len();
    name.replace_range(length - 4.., extension);

    let layout = layout(model, nor, nand, folder)?
        .with_context(|| format!("No {extension} directory in the NAND root page"))?;
    let entries = directory_entries(nand, layout.directory)?;
    let mut matches = entries.iter().filter(|entry| {
        entry.name.ends_with(extension.as_bytes()) && display_name(entry.name) == target
    });
    let entry = matches
        .next()
        .with_context(|| format!("No application named {target}"))?;
    if matches.next().is_some() {
        bail!("More than one application matches {target}");
    }
    if entries
        .iter()
        .any(|other| entry.offset != other.offset && other.slot == entry.slot)
    {
        bail!("The target allocation has multiple directory entries");
    }
    if entries.iter().any(|other| {
        entry.offset != other.offset && other.name.eq_ignore_ascii_case(name.as_bytes())
    }) {
        bail!("Application {name} already exists");
    }
    let record = record(layout.journal, entry.slot)?;
    let allocated = file_size(record);
    let count = allocated.div_ceil(BLOCK_SIZE);
    let file_kind = &record[2..4];
    let supported_kind = if is_lava {
        matches!(file_kind, [0xcf, 0xdf] | [0xef, 0xef])
    } else {
        matches!(file_kind, [0xef, 0xef] | [0xef, 0xdf])
    };
    if !supported_kind || allocated == 0 || usize::from(word(record, 16)) >= BLOCK_SIZE || count > 6
    {
        bail!("The target must be an application with at most six directly listed NAND blocks");
    }
    if payload.len() > allocated {
        bail!("Application exceeds the target's {allocated}-byte file size");
    }
    let mut offsets = Vec::with_capacity(count);
    for block in listed_blocks(record, count) {
        let offset = block_offset(nand, block)?;
        if offset == layout.directory || offsets.contains(&offset) {
            bail!("The target lists overlapping NAND blocks");
        }
        if active_records(layout.journal).any(|other| {
            word(&other[..], 0) != entry.slot
                && listed_blocks(
                    &other[..],
                    file_size(&other[..]).div_ceil(BLOCK_SIZE).max(1),
                )
                .any(|other| other == block)
        }) {
            bail!("The target NAND block is shared by another active record");
        }
        offsets.push(offset);
    }
    if !is_program(&nand[offsets[0]..]) {
        bail!("The target block does not contain a decoded {extension} program");
    }
    let entry_offset = entry.offset;
    let directory_page = entry_offset / PAGE_SIZE * PAGE_SIZE;
    for index in 0..allocated.div_ceil(DATA_SIZE) {
        let start = offsets[index / PAGES_PER_BLOCK] + index % PAGES_PER_BLOCK * PAGE_SIZE;
        validate_page(&nand[start..start + PAGE_SIZE])?;
    }

    for base in (0..allocated).step_by(DATA_SIZE) {
        let start = offsets[base / BLOCK_SIZE] + base % BLOCK_SIZE / DATA_SIZE * PAGE_SIZE;
        let page = &mut nand[start..start + PAGE_SIZE];
        let used = (allocated - base).min(DATA_SIZE);
        page[..used].fill(0xff);
        let remaining = payload.len().saturating_sub(base).min(used);
        if remaining != 0 {
            page[..remaining].copy_from_slice(&payload[base..base + remaining]);
        }
        write_spare(page);
    }
    let field = &mut nand[entry_offset + 2..entry_offset + ENTRY_SIZE];
    field.fill(0xff);
    field[..length].copy_from_slice(name.as_bytes());
    field[length] = 0;
    write_spare(&mut nand[directory_page..directory_page + PAGE_SIZE]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tc808_factory_index_is_checked_and_read_only() {
        let nor = vec![0xff; 0x100000];
        let mut nand = vec![0xff; RAW_BLOCK_SIZE * 2];
        nand[..6].copy_from_slice(&[1, 0, 0xba, 0x80, 0xc0, 0x7b]);
        let root = RAW_BLOCK_SIZE - PAGE_SIZE;
        nand[root..root + 5].copy_from_slice(b"\0\0..\0");
        nand[root + 16..root + 27].copy_from_slice(b"\x11\0\xd3\xa6\xd3\xc3\xb3\xcc\xd0\xf2\0");
        nand[RAW_BLOCK_SIZE - 3..RAW_BLOCK_SIZE].copy_from_slice(&[0x31, 0xc2, 0xff]);
        write_spare(&mut nand[root..RAW_BLOCK_SIZE]);
        let rec = &mut nand[PAGE_SIZE..2 * PAGE_SIZE];
        rec[..6].copy_from_slice(&[17, 0, 0xff, 0xe0, 0xc0, 0x7b]);
        rec[14..20].copy_from_slice(&[1, 0, 0, 0, 3, 0]);
        write_spare(rec);
        let dir = &mut nand[RAW_BLOCK_SIZE..][..PAGE_SIZE];
        dir[..5].copy_from_slice(b"\0\0..\0");
        dir[16..27].copy_from_slice(b"\x12\0TEST.bin\0");
        write_spare(dir);
        assert_eq!(list(Model::Tc808, &nor, &nand).unwrap(), ["TEST.bin"]);
        assert!(list(Model::Tc1000, &nor, &nand).is_err());
        let before = nand.clone();
        assert!(replace(Model::Tc808, &nor, &mut nand, &[0; 16], &[], None)
            .unwrap_err()
            .to_string()
            .contains("read-only"));
        assert_eq!(before, nand);
        nand[PAGE_SIZE + 18] ^= 1;
        assert!(list(Model::Tc808, &nor, &nand).is_err());
    }

    #[test]
    fn regenerates_row_and_column_ecc_and_the_page_xor() {
        let mut page = [0u8; DATA_SIZE];
        assert_eq!(spare(&page), [0, 0, 0, 0xaa, 0]);
        page[0x101] = 0b0010_0000;
        assert_eq!(spare(&page), [1, 0xfe, 0xb4, 0xaa, 0x20]);
    }

    fn allocation(
        slot: u16,
        kind: [u8; 2],
        full: u16,
        tail: u16,
        blocks: &[u16],
    ) -> [u8; RECORD_SIZE] {
        let mut record = [0xff; RECORD_SIZE];
        record[..2].copy_from_slice(&slot.to_le_bytes());
        record[2..4].copy_from_slice(&kind);
        record[4] = 0xc0;
        record[14..16].copy_from_slice(&full.to_le_bytes());
        record[16..18].copy_from_slice(&tail.to_le_bytes());
        for (field, block) in record[18..30].as_chunks_mut::<2>().0.iter_mut().zip(blocks) {
            *field = block.to_le_bytes();
        }
        record
    }

    #[test]
    fn replaces_a_lava_file_in_its_own_directory() {
        let mut nor = vec![0xff; 0x100000];
        let records = nor[0xe0000..].as_chunks_mut::<RECORD_SIZE>().0;
        records[0] = allocation(0, [0xf7, 0xbf], 0xffff, 0xffff, &[3]);
        records[1] = allocation(1, [0xff, 0xff], 1, 0, &[4]);
        records[2] = allocation(2, [0xff, 0xff], 1, 0, &[5]);
        records[3] = allocation(3, [0xcf, 0xdf], 0, 24, &[6]);
        let mut nand = vec![0xff; 131008 * PAGE_SIZE];
        nand[..6].copy_from_slice(&[1, 0, 0xba, 0x80, 0xc0, 0x7a]);
        let root = block_offset(&nand, 3).unwrap();
        nand[root..root + 5].copy_from_slice(b"\0\0..\0");
        nand[root + 16..root + 27].copy_from_slice(b"\x01\x00\xd3\xa6\xd3\xc3\xb3\xcc\xd0\xf2\0");
        nand[root + 32..root + 39].copy_from_slice(b"\x02\x00LAVA\0");
        write_spare(&mut nand[root..root + PAGE_SIZE]);
        let app = block_offset(&nand, 4).unwrap();
        nand[app..app + 10].copy_from_slice(b"\x07\0SYS.bin\0");
        write_spare(&mut nand[app..app + PAGE_SIZE]);
        let lava = block_offset(&nand, 5).unwrap();
        nand[lava..lava + 10].copy_from_slice(b"\x03\0OLD.lav\0");
        write_spare(&mut nand[lava..lava + PAGE_SIZE]);
        let data = block_offset(&nand, 6).unwrap();
        nand[data..data + 4].copy_from_slice(b"LAV\x12");
        write_spare(&mut nand[data..data + PAGE_SIZE]);
        let mut payload = [0; 17];
        payload[..4].copy_from_slice(b"LAV\x12");
        payload[16] = 0x40;
        let name = crate::application::encode_name("NEW.LAV").unwrap();

        assert!(replace(
            Model::Nc3000,
            &nor,
            &mut nand,
            &name,
            &payload,
            Some("SYS.bin")
        )
        .is_err());
        replace(
            Model::Nc3000,
            &nor,
            &mut nand,
            &name,
            &payload,
            Some("OLD.lav"),
        )
        .unwrap();
        assert_eq!(
            list(Model::Nc3000, &nor, &nand).unwrap(),
            ["SYS.bin", "NEW.lav"]
        );
        assert_eq!(&nand[app..app + 10], b"\x07\0SYS.bin\0");
        assert_eq!(&nand[data..data + payload.len()], &payload);
        validate_page(&nand[lava..lava + PAGE_SIZE]).unwrap();
        validate_page(&nand[data..data + PAGE_SIZE]).unwrap();
    }

    #[test]
    fn replaces_a_second_page_entry_with_discontiguous_blocks() {
        let mut nor = vec![0xff; 0x80000];
        let records = nor[0x60000..].as_chunks_mut::<RECORD_SIZE>().0;
        records[0] = allocation(0, [0xf7, 0xbf], 0xffff, 0xffff, &[3]);
        records[1] = allocation(1, [0xff, 0xff], 1, 0, &[4]);
        records[2] = allocation(2, [0xef, 0xef], 1, 2, &[5, 7]);
        let mut nand = vec![0xff; 65536 * PAGE_SIZE];
        nand[..6].copy_from_slice(&[1, 0, 0xba, 0x80, 0xc0, 0x79]);
        let root = block_offset(&nand, 3).unwrap();
        nand[root..root + 5].copy_from_slice(b"\0\0..\0");
        nand[root + 16..root + 27].copy_from_slice(b"\x01\x00\xd3\xa6\xd3\xc3\xb3\xcc\xd0\xf2\0");
        write_spare(&mut nand[root..root + PAGE_SIZE]);
        let dir = block_offset(&nand, 4).unwrap() + PAGE_SIZE;
        nand[dir..dir + 10].copy_from_slice(b"\x02\0OLD.bin\0");
        write_spare(&mut nand[dir..dir + PAGE_SIZE]);
        let first = block_offset(&nand, 5).unwrap();
        let gap = block_offset(&nand, 6).unwrap();
        let last = block_offset(&nand, 7).unwrap();
        let mut payload = vec![0; BLOCK_SIZE + 1];
        payload[..8].copy_from_slice(&[0xae, 0xee, 0xea, 0, 0, 0, 0, 0x4c]);
        payload[BLOCK_SIZE] = 0x5a;
        nand[first..first + 8].copy_from_slice(&payload[..8]);
        for page in nand[first..gap].as_chunks_mut::<PAGE_SIZE>().0 {
            write_spare(page);
        }
        nand[last + 2] = 0x9a;
        write_spare(&mut nand[last..last + PAGE_SIZE]);
        let name = super::super::encode_name("NEW.BIN").unwrap();

        let entry = &mut nand[dir + 2];
        *entry ^= 1;
        assert!(replace(
            Model::Nc2000,
            &nor,
            &mut nand,
            &name,
            &payload,
            Some("OLD.bin")
        )
        .is_err());
        assert_eq!(
            &nand[first..first + 16],
            &[0xae, 0xee, 0xea, 0, 0, 0, 0, 0x4c, 255, 255, 255, 255, 255, 255, 255, 255]
        );
        nand[dir + 2] ^= 1;
        replace(
            Model::Nc2000,
            &nor,
            &mut nand,
            &name,
            &payload,
            Some("OLD.bin"),
        )
        .unwrap();

        assert_eq!(&nand[dir + 2..dir + 10], b"NEW.bin\0");
        assert!(nand[gap..last].iter().all(|&byte| byte == 0xff));
        assert_eq!(&nand[last..last + 3], &[0x5a, 0xff, 0x9a]);
        validate_page(&nand[dir..dir + PAGE_SIZE]).unwrap();
        validate_page(&nand[last..last + PAGE_SIZE]).unwrap();
    }
}
