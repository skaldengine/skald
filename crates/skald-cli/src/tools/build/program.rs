use super::system::System;
use anyhow::{Context, Result, bail, ensure};
use memchr::memmem::find;
use std::{
    env::consts::EXE_SUFFIX,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const SITE: &str = env!("CARGO_PKG_REPOSITORY");

pub fn player(root: &Path) -> Result<PathBuf> {
    let own = root.join("player").join(format!("skald-player{EXE_SUFFIX}"));
    if own.is_file() {
        return Ok(own);
    }
    ensure!(root.join("crates").is_dir(), "{} is missing. Unpack Skald again.", own.display());
    println!("Compiling the player from the sources of the engine …");
    compile(root, "skald", &["skald-cli", "--no-default-features"])
}
pub fn server(root: &Path, on: System, given: Option<&Path>) -> Result<PathBuf> {
    let own = root.join("player").join(on.server());
    let exe = match given {
        Some(p) => p.into(),
        None if own.is_file() => own,
        None if on == System::HERE && root.join("crates").is_dir() => {
            println!("Compiling the server from the sources of the engine …");
            return compile(root, "skald-server", &["skald-server"]);
        }
        None => bail!(
            "The server program for {on} is not here. Download {} from {SITE}/releases/tag/v{VERSION} into {}, \
             or name your own one with --program. See: skald docs your-own-server",
            on.server(),
            root.join("player").display()
        ),
    };
    let b = std::fs::read(&exe).with_context(|| format!("could not read {}", exe.display()))?;
    fits(&b, on).with_context(|| format!("{} cannot be used", exe.display()))?;
    Ok(exe)
}
fn fits(exe: &[u8], on: System) -> Result<()> {
    let is = System::of(exe).context("it is not a program for a server")?;
    ensure!(is == on, "it is for {is}, and this server is for {on}. Choose with --server, for example --server linux");
    let (before, after) = skald_server::MARK.split_once(VERSION).context("the mark has no version")?;
    let at = find(exe, before.as_bytes()).context("it is not skald-server")? + before.len();
    let rest = &exe[at..exe.len().min(at + 60)];
    let version = String::from_utf8_lossy(&rest[..find(rest, after.as_bytes()).unwrap_or(0)]);
    ensure!(
        version == VERSION,
        "it belongs to Skald {version}, and this is {VERSION}. Get the one from {SITE}/releases/tag/v{VERSION}"
    );
    Ok(())
}
fn compile(root: &Path, name: &str, what: &[&str]) -> Result<PathBuf> {
    let target = root.join("target/game");
    let home = std::env::home_dir().unwrap_or_default();
    let remap: Vec<_> = [(home.as_path(), "~"), (root, "skald")]
        .iter()
        .filter(|(p, _)| p.components().count() > 1)
        .map(|(p, n)| format!("--remap-path-prefix={}={n}", p.display()))
        .collect();
    let mut cargo = Command::new("cargo")
        .args(["build", "--profile", "dist", "--target-dir"])
        .arg(&target)
        .arg("-p")
        .args(what)
        .env("CARGO_ENCODED_RUSTFLAGS", remap.join("\x1f"))
        .current_dir(root)
        .stderr(Stdio::piped())
        .spawn()
        .context("The program has to be compiled, and cargo could not be started. Install Rust from rustup.rs")?;
    let mut said = vec![];
    for line in BufReader::new(cargo.stderr.take().context("cargo has no output")?).lines() {
        let line = line?;
        eprintln!("{line}");
        said.push(line);
    }
    ensure!(cargo.wait()?.success(), "The program could not be compiled: {}", reason(&said));
    Ok(target.join("dist").join(format!("{name}{EXE_SUFFIX}")))
}
fn reason(said: &[String]) -> String {
    let first = said.iter().position(|l| l.starts_with("error")).unwrap_or(said.len().saturating_sub(6));
    let some = said[first..].iter().map(|l| l.trim()).filter(|l| !l.is_empty()).take(6);
    let text = some.collect::<Vec<_>>().join(" ");
    if text.is_empty() { "cargo did not say why".into() } else { text }
}

#[test]
fn a_failed_build_says_what_the_compiler_said() {
    let said = |t: &str| reason(&t.lines().map(String::from).collect::<Vec<_>>());
    let text = "   Compiling a v0.1.0\nerror: linking with `cc` failed\n\n  = note: no space left on device\n";
    assert_eq!(said(text), "error: linking with `cc` failed = note: no space left on device");
    assert_eq!((said("a\nb"), said("")), ("a b".into(), "cargo did not say why".into()));
}
#[test]
fn only_the_right_program_becomes_a_server() {
    let linux: System = "linux".parse().unwrap();
    let mut b = vec![0; 64];
    b[..4].copy_from_slice(b"\x7fELF");
    b[18] = 62;
    let with = |t: &str| fits(&[&b[..], t.as_bytes(), b"\n..."].concat(), linux).map_err(|e| e.to_string());
    assert_eq!(with(skald_server::MARK), Ok(()));
    assert!(with("something else").unwrap_err().contains("not skald-server"));
    let old = skald_server::MARK.replace(VERSION, "0.0.7");
    assert!(with(&old).unwrap_err().contains("belongs to Skald 0.0.7"));
    let e = fits(&b, "linux-arm".parse().unwrap()).unwrap_err().to_string();
    assert!(e.contains("it is for Linux (x86_64)"), "{e}");
    assert!(fits(b"PK", linux).is_err());
}
