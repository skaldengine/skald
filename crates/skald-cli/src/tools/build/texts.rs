//! Welche Texte aus dem Ordner eines Spiels ins fertige Spiel kommen.
use skald_core::files::{Workspace, walk};
use std::path::{Path, PathBuf};

/// Texte, die das fertige Spiel braucht, dazu Bilder der Anzeige und Sprachaufnahmen, samt Unterordnern: alles außer
/// Testspielern, Vergleichsbildern und dem Zettel von `skald import`. `pictures.toml` geht mit, daraus macht `--report` seine Bilder.
pub fn shipped(game: &Path) -> Vec<PathBuf> {
    let mut v = walk(game);
    v.retain(|p| Workspace::is_source(game, p));
    let pictures = ["ui", "sprites", "tiles", "maps"].map(|d| game.join(d));
    let voice = game.join("voice");
    let lands = game.join("lands");
    let kind = |p: &Path| p.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
    v.retain(|p| match kind(p).as_str() {
        "toml" | "luau" | "talk" | "cube" | "slang" => true,
        "tmj" | "tsj" | "tj" | "ldtk" | "ldtkl" => !p.components().any(|c| c.as_os_str() == "backups"),
        "png" | "jpg" | "json" | "txt" | "aseprite" | "ase" => {
            pictures.iter().chain([&lands]).any(|d| p.starts_with(d))
        }
        "ogg" | "wav" => p.starts_with(&voice),
        // Echte Höhen. Ihre Prüfsumme gehört zum Namen des Rasters
        "r16" | "r32" | "hgt" | "asc" => p.starts_with(&lands),
        _ => false,
    });
    v.retain(|p| !["bots", "pictures", "packages", "imports.toml"].iter().any(|n| p.starts_with(game.join(n))));
    v
}

/// `scenes/<s>.toml` und was in `scenes/<s>/` liegt. Ihr Skript bleibt, eine andere Szene darf es benutzen
pub fn of_scene(game: &Path, s: &str, f: &Path) -> bool {
    let d = game.join("scenes");
    *f == d.join(format!("{s}.toml")) || f.starts_with(d.join(s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn a_scene_is_its_file_and_its_folder() {
        let g = Path::new("g");
        let is = |f: &str| of_scene(g, "probe", &g.join(f));
        assert!(is("scenes/probe.toml") && is("scenes/probe/rocks.toml"));
        assert!(!is("scenes/probe2.toml") && !is("scenes/start/probe.toml") && !is("scripts/probe.luau"));
    }
    #[test]
    fn ships_subfolders_but_no_bots() {
        let g = std::env::temp_dir().join("skald_shipped_test");
        std::fs::remove_dir_all(&g).ok();
        for f in [
            "game.toml",
            "pictures.toml",
            "imports.toml",
            "scripts/a.luau",
            "scripts/ui/hud.luau",
            "dialoge/dorf/x.toml",
            "dialogue/camp.talk",
            "ui/map.png",
            "ui/map.psd",
            "lands/alps.hgt",
            "lands/N46E010.HGT",
            "voice/en/camp/a.ogg",
            "bots/b.luau",
            "pictures/p.png",
            "models/m.skraw",
            "packages/lamps/scripts/x.luau",
            "cache/settings-g.toml",
            "dist/G/games/g/game.toml",
        ] {
            std::fs::create_dir_all(g.join(f).parent().unwrap()).unwrap();
            std::fs::write(g.join(f), "").unwrap();
        }
        let have: BTreeSet<_> =
            shipped(&g).iter().map(|p| p.strip_prefix(&g).unwrap().to_string_lossy().replace('\\', "/")).collect();
        let want = "game.toml pictures.toml scripts/a.luau scripts/ui/hud.luau dialoge/dorf/x.toml dialogue/camp.talk \
                    lands/alps.hgt lands/N46E010.HGT \
                    ui/map.png voice/en/camp/a.ogg";
        assert_eq!(have, want.split_whitespace().map(String::from).collect());
    }
}
