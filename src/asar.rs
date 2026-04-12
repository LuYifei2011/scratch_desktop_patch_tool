/// ASAR archive operations using the `asar` crate.
///
/// Provides extract/pack functions that delegate to `asar::AsarReader` and
/// `asar::AsarWriter`, correctly handling the Chromium Pickle header format.
use std::fs;
use std::io;
use std::path::Path;

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Read an asar archive and extract all files into `dest_dir`.
pub fn extract(asar_path: &Path, dest_dir: &Path) -> io::Result<()> {
    let data = fs::read(asar_path)?;
    let reader = asar::AsarReader::new(&data, None)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    fs::create_dir_all(dest_dir)?;

    // Extract directories first
    for (dir_path, _) in reader.directories() {
        if !dir_path.as_os_str().is_empty() {
            fs::create_dir_all(dest_dir.join(dir_path))?;
        }
    }

    // Extract files
    for (file_path, file) in reader.files() {
        let dest = dest_dir.join(file_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, file.data())?;
    }

    Ok(())
}

/// Pack the contents of `src_dir` into a new asar archive at `asar_path`.
pub fn pack(src_dir: &Path, asar_path: &Path) -> io::Result<()> {
    let mut writer = asar::AsarWriter::new();
    pack_dir(src_dir, src_dir, &mut writer)?;

    let out = fs::File::create(asar_path)?;
    writer
        .finalize(out)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    Ok(())
}

fn pack_dir(
    root: &Path,
    dir: &Path,
    writer: &mut asar::AsarWriter,
) -> io::Result<()> {
    let mut items: Vec<fs::DirEntry> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    // Sort for determinism
    items.sort_by_key(|e| e.file_name());

    for item in items {
        let path = item.path();
        let ft = item.file_type()?;
        if ft.is_dir() {
            pack_dir(root, &path, writer)?;
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
            let content = fs::read(&path)?;
            writer
                .write_file(rel, &content, false)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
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
        fs::write(
            src.path().join("sub").join("data.bin"),
            b"\x00\x01\x02\x03",
        )
        .unwrap();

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
    fn test_round_trip_binary_content() {
        // Test with binary content that would fail UTF-8 validation
        let src = TempDir::new().unwrap();
        let binary_data: Vec<u8> = (0..=255).collect();
        fs::write(src.path().join("binary.dat"), &binary_data).unwrap();

        let asar_path = src.path().join("test.asar");
        pack(src.path(), &asar_path).unwrap();

        let dest = TempDir::new().unwrap();
        extract(&asar_path, dest.path()).unwrap();

        let extracted = fs::read(dest.path().join("binary.dat")).unwrap();
        assert_eq!(extracted, binary_data);
    }
}
