use super::Errors;
use skald_core::{assets::Assets, files};
use skald_video::{Film, KIND, OTHERS};
use std::path::{Path, PathBuf};

fn open(path: &Path) -> Result<(), String> {
    let film = Film::open(path).map_err(|e| format!("{e:#}"))?;
    let name = path.file_name().unwrap_or_default().display();
    film.picture(0, &mut vec![]).map_err(|e| format!("videos/{name}: {e:#}. Convert the original again"))
}
fn shown(text: &str) -> Vec<&str> {
    let code = text.lines().filter_map(|l| l.split("--").next());
    let calls = code.flat_map(|l| l.split("ui:video(").skip(1));
    calls.filter_map(|c| c.trim_start().strip_prefix('"')?.split_once('"')).map(|c| c.0).collect()
}
pub fn videos(a: &Assets, lua: &[PathBuf], err: &mut Errors) {
    let at = |name: &str| a.packs.path(&format!("videos/{name}.{KIND}")).map_err(|e| e.to_string());
    let mut all = a.list("videos", KIND);
    for f in files::list(a.game.join("videos")) {
        if f.extension().is_some_and(|x| OTHERS.iter().any(|k| x.eq_ignore_ascii_case(k))) {
            all.extend(f.file_stem().map(|n| n.to_string_lossy().into_owned()));
        }
    }
    err.extend(all.iter().filter_map(|n| at(n).and_then(|p| open(&p)).err()));
    for f in lua {
        let text = files::read_to_string(f).unwrap_or_default();
        let file = f.strip_prefix(&a.game).unwrap_or(f).display().to_string().replace('\\', "/");
        for n in shown(&text).into_iter().filter(|n| !all.iter().any(|a| a == n)) {
            err.extend(at(n).and_then(|p| open(&p)).err().map(|e| format!("{file}, ui:video(\"{n}\"): {e}")));
        }
    }
}

#[test]
fn names_of_films_are_found_in_scripts() {
    let text =
        "local f = ui:video(\"intro\", 0, 0, 1, 1)\n-- ui:video(\"old\")\nui:video(name, 0)\nui:video( \"end\" )";
    assert_eq!(shown(text), ["intro", "end"]);
}
