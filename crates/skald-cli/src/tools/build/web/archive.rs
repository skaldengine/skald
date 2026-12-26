use super::{BTreeMap, Context, Path, PathBuf, Result, cannot};
use std::{fs::File, io::Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const PACKED: [&str; 6] = [".skp", ".bin", ".png", ".jpg", ".jpeg", ".webp"];

pub fn write(to: &Path, files: &BTreeMap<String, PathBuf>) -> Result<()> {
    let half = to.with_extension("zip.half");
    let mut z = ZipWriter::new(File::create(&half).with_context(|| cannot(&half))?);
    for (name, from) in files {
        let small = PACKED.iter().any(|e| name.ends_with(e));
        let way = if small { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        z.start_file(name.as_str(), SimpleFileOptions::default().compression_method(way).unix_permissions(0o644))?;
        z.write_all(&std::fs::read(from).with_context(|| format!("could not read {}", from.display()))?)?;
    }
    z.finish()?.flush()?;
    std::fs::rename(&half, to).with_context(|| cannot(to))
}
