use super::blender::zip::zip;
use anyhow::{Context, Result, bail};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

macro_rules! files {
    ($($n:literal),+ $(,)?) => { [$(($n, include_str!(concat!("../../../../../addons/vscode/skald/", $n)))),+] };
}
const FILES: [(&str, &str); 5] = files!["package.json", "extension.js", "complete.js", "find.js", "README.md"];
const KINDS: &str = include_str!("kinds.xml");
const MANIFEST: &str = include_str!("manifest.xml");
const EDITORS: [(&str, &str); 5] = [
    ("code", "VS Code"),
    ("code-insiders", "VS Code Insiders"),
    ("codium", "VSCodium"),
    ("cursor", "Cursor"),
    ("windsurf", "Windsurf"),
];

#[derive(clap::Args)]
pub struct Opts {
    #[arg(short, long, help = "Only write the extension into this file, for example skald.vsix")]
    out: Option<PathBuf>,
}

fn pack(exe: &Path) -> Vec<u8> {
    let version = env!("CARGO_PKG_VERSION");
    let text = |t: &str| t.replace("\r\n", "\n").replace("0.0.0", version).into_bytes();
    let mut all = vec![("[Content_Types].xml".into(), text(KINDS)), ("extension.vsixmanifest".into(), text(MANIFEST))];
    all.extend(FILES.iter().map(|(n, t)| (format!("extension/{n}"), text(t))));
    all.push(("extension/program.txt".into(), exe.to_string_lossy().into_owned().into_bytes()));
    zip(&all)
}
fn install(editor: &str, file: &Path) -> Option<bool> {
    let name = if cfg!(windows) { format!("{editor}.cmd") } else { editor.into() };
    let mut c = Command::new(name);
    c.arg("--install-extension").arg(file).arg("--force").stdin(Stdio::null()).stdout(Stdio::null());
    c.status().ok().map(|s| s.success())
}
pub fn run(o: &Opts) -> Result<()> {
    let z = pack(&std::env::current_exe()?);
    let write = |p: &Path| std::fs::write(p, &z).with_context(|| format!("{} cannot be written", p.display()));
    if let Some(p) = &o.out {
        write(p)?;
        println!(
            "{}: the extension for VS Code\nIn VS Code: Extensions > the three dots at the top > Install from VSIX.",
            std::path::absolute(p)?.display()
        );
        return Ok(());
    }
    let p = std::env::temp_dir().join(format!("skald-{}.vsix", std::process::id()));
    write(&p)?;
    let done: Vec<(&str, bool)> = EDITORS.iter().filter_map(|(e, name)| Some((*name, install(e, &p)?))).collect();
    std::fs::remove_file(&p).ok();
    let names = |ok: bool| done.iter().filter(|d| d.1 == ok).map(|d| d.0).collect::<Vec<_>>().join(", ");
    match (names(true), names(false)) {
        (yes, no) if yes.is_empty() && no.is_empty() => bail!(
            "VS Code was not found. Is it installed under another name? Then write the extension into a file with \
             'skald vscode --out skald.vsix' and choose it there: Extensions > the three dots > Install from VSIX"
        ),
        (yes, no) if yes.is_empty() => bail!(
            "{no} did not accept the extension. Write it into a file with 'skald vscode --out skald.vsix' and choose \
             it there: Extensions > the three dots > Install from VSIX"
        ),
        (yes, _) => println!(
            "{yes} can now debug scripts.\nOpen the folder of your game, click left of a line number in a script and \
             press F5. See skald docs debugging"
        ),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_forgotten() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../addons/vscode/skald");
        let all = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned());
        let mut all: Vec<String> = all.collect();
        let mut have: Vec<&str> = FILES.iter().map(|f| f.0).collect();
        all.sort();
        have.sort();
        assert_eq!(all, have);
        let z = pack(Path::new("C:/skald/skald.exe"));
        let has = |t: &str| z.windows(t.len()).any(|w| w == t.as_bytes());
        let version = env!("CARGO_PKG_VERSION");
        assert!(has(&format!("\"version\": \"{version}\"")) && has(&format!("Version=\"{version}\"")));
        assert!(has("extension/package.json") && has("C:/skald/skald.exe") && has("[Content_Types].xml"));
    }
    #[test]
    fn the_description_of_the_extension_can_be_read() {
        let v: serde_json::Value = serde_json::from_str(FILES[0].1).unwrap();
        let own = &v["contributes"]["debuggers"][0];
        assert_eq!((v["main"].as_str(), own["type"].as_str()), (Some("./extension.js"), Some("skald")));
        for k in ["name", "publisher"] {
            assert!(MANIFEST.contains(&format!("\"{}\"", v[k].as_str().unwrap())), "{k}");
        }
    }
}
