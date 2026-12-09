//! Checks that phrase sections (`PSSI`) are written back byte for byte:
//! each file's section is parsed, serialized again and compared with the
//! original bytes.
//!
//! `cargo run -p rofloxbox-formats --example pssi_roundtrip -- files.txt`
//! (one `.EXT` path per line), or with the paths as arguments.

use std::path::PathBuf;

use rofloxbox_formats::anlz::{AnlzFile, Section};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths: Vec<PathBuf> = match args.as_slice() {
        [list] if list.ends_with(".txt") => std::fs::read_to_string(list)
            .expect("reading the list")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(PathBuf::from)
            .collect(),
        _ => args.iter().map(PathBuf::from).collect(),
    };
    let (mut same, mut different, mut missing) = (0, 0, 0);
    for path in &paths {
        let Ok(data) = std::fs::read(path) else { continue };
        let Some(original) = raw_section(&data, b"PSSI") else {
            missing += 1;
            continue;
        };
        let written = match AnlzFile::from_bytes(&data) {
            Ok(file) => file.sections.iter().find_map(|s| match s {
                Section::SongStructure(_) => Some(s.to_bytes()),
                _ => None,
            }),
            Err(e) => {
                println!("{}: {e}", path.display());
                None
            }
        };
        if written.as_deref() == Some(original) {
            same += 1;
        } else {
            different += 1;
            println!("differs: {}", path.display());
            if let Some(written) = written {
                let at = original.iter().zip(&written).position(|(a, b)| a != b);
                println!(
                    "  lengths {} / {}, first difference at {:?}",
                    original.len(),
                    written.len(),
                    at.or(Some(original.len().min(written.len())))
                );
            }
        }
    }
    println!("{same} identical, {different} different, {missing} without PSSI");
    if different > 0 {
        std::process::exit(1);
    }
}

/// The bytes of the first section tagged `tag`, found by walking the
/// section headers (tag, header length, total length).
fn raw_section<'a>(data: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let be32 = |at: usize| -> Option<usize> {
        Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    let mut offset = be32(4)?;
    while offset + 12 <= data.len() {
        let total = be32(offset + 8)?;
        if total < 12 {
            return None;
        }
        let bytes = data.get(offset..offset + total)?;
        if &bytes[..4] == tag {
            return Some(bytes);
        }
        offset += total;
    }
    None
}
