//! Von einer Meldung zur Stelle, die sie meint: `scripts/boss.luau:12`.
use crate::{console, editor::Cx, find};

/// Datei, Zeile und was dahinter steht
pub fn split(t: &str) -> Option<(String, u32, &str)> {
    let at = console::place(t)?;
    let rest = &t[t.find(&at)? + at.len()..];
    let (file, line) = at.rsplit_once(':').and_then(|(f, n)| Some((f, n.parse().ok()?)))?;
    Some((file.replace('\\', "/"), line, rest.trim_start_matches([':', ' '])))
}
/// So heißt die Datei im Ordner des Spiels, auch wenn sie mit ganzem Weg dasteht
pub fn own(game: &std::path::Path, file: &str) -> String {
    let file = file.replace('\\', "/");
    let dir = game.to_string_lossy().replace('\\', "/");
    let inside = file.strip_prefix(&dir).and_then(|f| f.strip_prefix('/'));
    inside.unwrap_or(&file).trim_start_matches("./").to_string()
}
/// Dorthin, wo sich diese Stelle bearbeiten lässt: ins Skript, zum Ding der offenen Szene, in den Bereich der Datei.
/// Alles andere öffnet das Programm des Benutzers
pub fn go(cx: &mut Cx, at: &str) {
    let split = at.rsplit_once(':').and_then(|(f, n)| Some((f, n.parse::<u32>().ok()?)));
    let (file, line) = split.map_or((at, None), |(f, n)| (f, Some(n)));
    let file = own(cx.ed.docs.p.game(), file);
    if cx.ed.open_script(&file, line) || cx.ed.open_shader(&file, line) {
        return;
    }
    if let Some(n) = line.filter(|_| find::scene(&file) == Some(cx.ed.docs.scene.as_str())) {
        return find::pick(cx, &file, n);
    }
    if !cx.ed.show_file(&file) {
        cx.ed.open_file(at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messages_are_taken_apart() {
        let (f, n, t) = split("scripts/boss.luau:12: attempt to index nil").unwrap();
        assert_eq!((f.as_str(), n, t), ("scripts/boss.luau", 12, "attempt to index nil"));
        assert!(split("scripts/boss.luau is missing").is_none());
    }
    #[test]
    fn a_whole_path_is_a_file_of_the_game() {
        let g = std::path::Path::new("C:\\games\\mill");
        assert_eq!(own(g, "C:\\games\\mill\\scripts\\a.luau"), "scripts/a.luau");
        assert_eq!(own(g, "C:/games/mill2/a.luau"), "C:/games/mill2/a.luau");
        assert_eq!(own(g, "scripts/a.luau"), "scripts/a.luau");
    }
}
