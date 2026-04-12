/// Pure-Rust implementation of the Electron ASAR archive format.
///
/// The ASAR format header structure (little-endian):
///   [4 bytes: uint32 = 4]           — Chromium Pickle outer size indicator
///   [4 bytes: uint32 = pickle_size] — size of the JSON pickle buffer
///   [4 bytes: uint32 = json_len]    — length of the JSON string  ─╮
///   [json_len bytes: UTF-8 JSON]                                   ├ pickle_size bytes
///   [0–3 bytes: padding to 4-byte alignment]                      ─╯
///   [file data ...]
///
/// File data begins at byte offset: 8 + pickle_size
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// JSON header types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    File(FileEntry),
    Dir(DirEntry),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub size: u64,
    pub offset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executable: Option<bool>,
    // Strip integrity info when repacking so we don't carry stale hashes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrity: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirEntry {
    pub files: BTreeMap<String, Entry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsarHeader {
    pub files: BTreeMap<String, Entry>,
}

// ---------------------------------------------------------------------------
// Pickle helpers
// ---------------------------------------------------------------------------

/// Read the 4-byte LE uint32 at `offset`.
fn read_u32_le(data: &[u8], offset: usize) -> io::Result<u32> {
    if offset + 4 > data.len() {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "not enough bytes for u32"));
    }
    Ok(u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()))
}

fn write_u32_le(buf: &mut Vec<u8>, value: u32) {
    buf.extend_from_slice(&value.to_le_bytes());
}

/// Round `n` up to the nearest multiple of 4.
fn align4(n: usize) -> usize {
    (n + 3) & !3
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Read an asar archive and extract all files into `dest_dir`.
pub fn extract(asar_path: &Path, dest_dir: &Path) -> io::Result<()> {
    let data = fs::read(asar_path)?;

    // Parse the 8-byte prefix
    let _outer = read_u32_le(&data, 0)?; // always 4
    let pickle_size = read_u32_le(&data, 4)? as usize;

    // The pickle starts at offset 8
    let json_len = read_u32_le(&data, 8)? as usize;
    if 8 + 4 + json_len > data.len() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "json_len exceeds file size"));
    }
    let json_bytes = &data[12..12 + json_len];
    let json_str = std::str::from_utf8(json_bytes)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let header: AsarHeader = serde_json::from_str(json_str)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // File data starts after the 8-byte prefix + pickle
    let data_offset = 8 + pickle_size;

    fs::create_dir_all(dest_dir)?;
    extract_dir(&data, data_offset, dest_dir, &header.files)?;
    Ok(())
}

fn extract_dir(
    data: &[u8],
    data_offset: usize,
    dir: &Path,
    entries: &BTreeMap<String, Entry>,
) -> io::Result<()> {
    for (name, entry) in entries {
        let path = dir.join(name);
        match entry {
            Entry::File(f) => {
                let offset: usize = f.offset.parse().map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "invalid file offset")
                })?;
                let start = data_offset + offset;
                let end = start + f.size as usize;
                if end > data.len() {
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "file data out of range"));
                }
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&path, &data[start..end])?;
            }
            Entry::Dir(d) => {
                fs::create_dir_all(&path)?;
                extract_dir(data, data_offset, &path, &d.files)?;
            }
        }
    }
    Ok(())
}

/// Pack the contents of `src_dir` into a new asar archive at `asar_path`.
pub fn pack(src_dir: &Path, asar_path: &Path) -> io::Result<()> {
    // Collect all files and their content
    let mut file_data: Vec<u8> = Vec::new();
    let mut header = AsarHeader {
        files: BTreeMap::new(),
    };

    pack_dir(src_dir, src_dir, &mut header.files, &mut file_data)?;

    // Serialise the header JSON
    let json = serde_json::to_string(&header)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let json_bytes = json.as_bytes();
    let json_len = json_bytes.len();

    // Build the pickle buffer:
    //   [4 bytes: json_len (LE uint32)]
    //   [json_len bytes: JSON]
    //   [padding bytes]
    let aligned_len = align4(json_len);
    let pickle_size = 4 + aligned_len; // length-prefix + aligned JSON

    let mut pickle_buf: Vec<u8> = Vec::with_capacity(pickle_size);
    write_u32_le(&mut pickle_buf, json_len as u32);
    pickle_buf.extend_from_slice(json_bytes);
    // Pad to aligned_len
    pickle_buf.resize(4 + aligned_len, 0);

    // Write the final asar file
    let mut out = fs::File::create(asar_path)?;
    // 8-byte prefix
    write_u32_le_to_file(&mut out, 4)?;                   // outer size indicator
    write_u32_le_to_file(&mut out, pickle_size as u32)?;   // pickle size
    // Pickle buffer
    out.write_all(&pickle_buf)?;
    // File data
    out.write_all(&file_data)?;
    Ok(())
}

fn write_u32_le_to_file<W: Write>(w: &mut W, value: u32) -> io::Result<()> {
    w.write_all(&value.to_le_bytes())
}

fn pack_dir(
    root: &Path,
    dir: &Path,
    entries: &mut BTreeMap<String, Entry>,
    file_data: &mut Vec<u8>,
) -> io::Result<()> {
    let mut items: Vec<fs::DirEntry> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    // Sort for determinism
    items.sort_by_key(|e| e.file_name());

    for item in items {
        let name = item.file_name().to_string_lossy().into_owned();
        let path = item.path();
        let ft = item.file_type()?;
        if ft.is_dir() {
            let mut sub_entries = BTreeMap::new();
            pack_dir(root, &path, &mut sub_entries, file_data)?;
            entries.insert(name, Entry::Dir(DirEntry { files: sub_entries }));
        } else if ft.is_file() {
            let content = fs::read(&path)?;
            let offset = file_data.len();
            let size = content.len() as u64;
            file_data.extend_from_slice(&content);
            entries.insert(
                name,
                Entry::File(FileEntry {
                    size,
                    offset: offset.to_string(),
                    executable: None,
                    integrity: None,
                }),
            );
        }
        // Symlinks are skipped for simplicity
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_round_trip_simple() {
        let src = TempDir::new().unwrap();
        fs::write(src.path().join("hello.txt"), b"Hello, world!").unwrap();
        fs::create_dir(src.path().join("sub")).unwrap();
        fs::write(src.path().join("sub").join("data.bin"), b"\x00\x01\x02\x03").unwrap();

        let asar_path = src.path().join("test.asar");
        pack(src.path(), &asar_path).unwrap();
        assert!(asar_path.exists());

        let dest = TempDir::new().unwrap();
        extract(&asar_path, dest.path()).unwrap();

        let hello = fs::read(dest.path().join("hello.txt")).unwrap();
        assert_eq!(hello, b"Hello, world!");
        let data = fs::read(dest.path().join("sub").join("data.bin")).unwrap();
        assert_eq!(data, b"\x00\x01\x02\x03");
    }

    #[test]
    fn test_align4() {
        assert_eq!(align4(0), 0);
        assert_eq!(align4(1), 4);
        assert_eq!(align4(3), 4);
        assert_eq!(align4(4), 4);
        assert_eq!(align4(5), 8);
        assert_eq!(align4(7), 8);
        assert_eq!(align4(8), 8);
        assert_eq!(align4(100), 100);
        assert_eq!(align4(101), 104);
    }
}
