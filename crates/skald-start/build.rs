//! Sammelt die Arten von Spielen: Jeder Ordner in `games/` mit einer `kind.toml` ist eine. Wer eine neue Art anlegt,
//! muss sie nirgends eintragen.
use std::{env, fmt::Write, fs, io, path::Path};

fn files(dir: &Path, at: &str, out: &mut Vec<String>) -> io::Result<()> {
    for f in fs::read_dir(dir)? {
        let f = f?;
        let name = format!("{at}{}", f.file_name().to_string_lossy());
        if f.file_type()?.is_dir() {
            files(&f.path(), &format!("{name}/"), out)?;
        } else {
            out.push(name);
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("games");
    let mut kinds: Vec<_> = fs::read_dir(&root)?.collect::<Result<_, _>>()?;
    kinds.sort_by_key(|k| k.file_name());
    let mut code = String::from("&[");
    for k in kinds.iter().map(|k| k.path()).filter(|k| k.join("kind.toml").exists()) {
        let mut all = vec![];
        files(&k, "", &mut all)?;
        all.sort();
        let text = |f: &str| format!("include_str!({:?})", k.join(f));
        write!(code, "({:?}, {}, &[", k.file_name().unwrap(), text("kind.toml")).unwrap();
        for f in all.iter().filter(|f| *f != "kind.toml") {
            write!(code, "({f:?}, {}),", text(f)).unwrap();
        }
        code += "]),";
    }
    code += "]";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("kinds.rs"), code)?;
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=games");
    Ok(())
}
