//! `skald blender`: die Erweiterung für Blender als Zip, fertig zum Hineinziehen. Ihre Dateien liegen in
//! `addons/blender/skald/` und sind eingebaut, damit sie immer zu diesem Programm passt.
mod zip;

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

macro_rules! files {
    ($($n:literal),+ $(,)?) => { [$(($n, include_str!(concat!("../../../../../addons/blender/skald/", $n)))),+] };
}
const FILES: [(&str, &str); 6] =
    files!["blender_manifest.toml", "__init__.py", "panel.py", "send.py", "settings.py", "where.py"];

#[derive(clap::Args)]
pub struct Opts {
    /// Where to write the add-on
    #[arg(short, long, default_value = "skald-blender.zip")]
    out: PathBuf,
}

/// `exe`: dieses Programm. Die Erweiterung ruft es auf, wenn niemand ein anderes wählt
fn pack(exe: &Path) -> Vec<u8> {
    let version = format!("version = \"{}\"", env!("CARGO_PKG_VERSION"));
    let mut all: Vec<(String, Vec<u8>)> = FILES
        .iter()
        .map(|(n, t)| (n.to_string(), t.replace("version = \"0.0.0\"", &version).replace("\r\n", "\n").into_bytes()))
        .collect();
    all.push(("program.txt".into(), exe.to_string_lossy().into_owned().into_bytes()));
    zip::zip(&all)
}
pub fn run(o: &Opts) -> Result<()> {
    let z = pack(&std::env::current_exe()?);
    std::fs::write(&o.out, z).with_context(|| format!("{} cannot be written", o.out.display()))?;
    println!(
        "{}: the add-on for Blender 4.2 and later\nDrag the file into the window of Blender, or: Edit > Preferences > \
         Get Extensions > the arrow at the top right > Install from Disk.\nThen press N in the 3D view and open the \
         tab Skald. See skald docs importing",
        std::path::absolute(&o.out)?.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_is_forgotten() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../addons/blender/skald");
        let own = |n: &str| n.ends_with(".py") || n.ends_with(".toml");
        let all = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned());
        let mut all: Vec<String> = all.filter(|n| own(n)).collect();
        let mut have: Vec<&str> = FILES.iter().map(|f| f.0).collect();
        all.sort();
        have.sort();
        assert_eq!(all, have);
        let z = pack(Path::new("C:/skald/skald.exe"));
        let has = |t: &str| z.windows(t.len()).any(|w| w == t.as_bytes());
        assert!(has(&format!("\nversion = \"{}\"", env!("CARGO_PKG_VERSION"))) && has("C:/skald/skald.exe"));
        assert!(has("schema_version = \"1.0.0\""));
    }
}
