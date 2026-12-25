//! `skald new`: ein kleines, sofort spielbares Spiel einer Art. Was darin steht, kommt aus `skald-start`.
use anyhow::Result;
use serde_json::{Value, json};
use skald_start::{KINDS, NewGame};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// `home`: Ordner der Engine. `at`: Ordner, in dem der Befehl steht
pub fn create(home: &Path, at: &Path, name: &str, kind: &str) -> Result<()> {
    let kind = skald_start::kind(kind)?;
    let new = NewGame::at(at, name)?;
    println!("Creating {} ({}) …", new.dir.display(), kind.name);
    new.create(kind)?;
    let exe = std::env::current_exe()?;
    let long = full(&exe, std::env::var_os("PATH").as_deref(), std::env::var_os("MSYSTEM").is_some());
    println!("Done: {}\n{}", kind.about, new.next_steps(&kind.scene, long.as_deref().unwrap_or("skald")));
    if let Some(call) = long {
        println!("{}", path_note(&exe, &call));
    }
    // Im Repository der Engine kommt das Spiel nach games/, das ist so gewollt
    if new.dir.starts_with(home) && !home.join(".git").exists() {
        println!(
            "The game is inside the folder of the engine. Move it to a folder of your own before you replace Skald."
        );
    }
    Ok(())
}
pub fn kinds() -> Value {
    let one = |k: &skald_start::Kind| json!({"name": k.name, "title": k.title, "about": k.about});
    json!({"default": skald_start::DEFAULT, "kinds": KINDS.iter().map(one).collect::<Vec<_>>()})
}
/// Alle Arten, für `skald new --help`
pub fn list() -> String {
    KINDS.iter().map(|k| format!("  {:12} {}\n", k.name, k.about)).collect()
}

/// Wer Skald nur ausgepackt hat, kann nicht `skald` schreiben. `None`: Der Suchpfad führt zu diesem Programm, sonst sein
/// ganzer Pfad, der auch in einem anderen Ordner gilt. `bash`: Git Bash unter Windows, sie liest `\` anders
fn full(exe: &Path, path: Option<&OsStr>, bash: bool) -> Option<String> {
    let name = format!("skald{}", std::env::consts::EXE_SUFFIX);
    let mut all = path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).map(|d| d.join(&name));
    let real = |p: &Path| p.canonicalize().ok();
    if all.find(|f| f.is_file()).is_some_and(|f| real(&f).is_some() && real(&f) == real(exe)) {
        return None;
    }
    let mut t = exe.display().to_string();
    if bash {
        t = t.replace('\\', "/");
    }
    let plain = t.chars().all(|c| c.is_alphanumeric() || r"\/:._-".contains(c));
    Some(if plain { t } else { format!("\"{t}\"") })
}
/// Warum da ein ganzer Pfad steht, und wie man ihn loswird
fn path_note(exe: &Path, call: &str) -> String {
    let dir = exe.parent().map_or(PathBuf::new(), Into::into);
    let how = if cfg!(windows) { " (Start menu: Edit environment variables for your account)" } else { "" };
    let quoted = if cfg!(windows) && call.starts_with('"') {
        format!("\nIn PowerShell, a path in quotes needs & in front of it: & {call} play")
    } else {
        String::new()
    };
    format!(
        "To write only skald instead of the whole path, add {} to your PATH{how} and open a new terminal.{quoted}",
        dir.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::{anim::Rig, assets::Assets, files::Workspace};

    /// Jede Art lässt sich anlegen und ihre Dateien lesen, und die Figur hat das Skelett, das die Engine will
    #[test]
    fn every_kind_can_be_created() {
        // Mit Leerzeichen und Umlaut, wie bei vielen zu Hause
        let at = std::env::temp_dir().join(format!("skald Größe {}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        // Die Schrift gehört zur Engine, nicht zum Spiel
        let home = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        for k in KINDS.iter() {
            create(home, &at, k.name, k.name).unwrap();
            let dir = at.join(k.name);
            let (root, name) = Workspace::of(home, &dir);
            Assets::open(&root, &name).unwrap_or_else(|e| panic!("{}: {e:#}", k.name));
            assert!(dir.join("AGENTS.md").is_file());
            let puppet = dir.join("models/wanderer.skraw");
            if puppet.exists() {
                let m = skald_asset::RawMesh::load(&puppet).unwrap().cook(&[], &[]).unwrap();
                Rig::new(&m.info.bones).unwrap();
            }
        }
        assert!(create(home, &at, "empty", "empty").is_err());
        std::fs::remove_dir_all(at).ok();
    }
    #[test]
    fn the_list_of_kinds_is_json() {
        let list = kinds();
        let all = list["kinds"].as_array().unwrap();
        assert!(all.len() == KINDS.len() && all.iter().any(|k| k["name"] == list["default"]));
        assert!(all.iter().flat_map(|k| ["name", "title", "about"].map(|key| &k[key])).all(|v| v.is_string()));
    }
    #[test]
    fn the_next_step_works_without_a_search_path() {
        let d = std::env::temp_dir().join(format!("skald-call-{}", std::process::id()));
        std::fs::create_dir_all(d.join("my tools")).unwrap();
        let name = format!("skald{}", std::env::consts::EXE_SUFFIX);
        let (exe, other) = (d.join("my tools").join(&name), d.join(&name));
        std::fs::write(&exe, "").unwrap();
        let on = |dirs: &[&Path]| std::env::join_paths(dirs).unwrap();
        let long = Some(format!("\"{}\"", exe.display()));
        assert_eq!(full(&exe, None, false), long);
        assert_eq!(full(&exe, Some(&on(&[&d])), false), long);
        assert_eq!(full(&exe, Some(&on(&[&d, exe.parent().unwrap()])), false), None);
        // Ein anderes Skald kommt im Suchpfad zuerst
        std::fs::write(&other, "").unwrap();
        assert_eq!(full(&exe, Some(&on(&[&d, exe.parent().unwrap()])), false), long);
        assert_eq!(full(Path::new(r"C:\skald\skald.exe"), None, true).as_deref(), Some("C:/skald/skald.exe"));
        std::fs::remove_dir_all(d).ok();
    }
}
