//! Fertige Shader zum Mitnehmen: kleine Dateien, fest eingebaut. `skald recipe hologram` druckt eine, `--save` legt sie
//! ins Spiel. Sie gehören nicht zum Labor: Dort müsste jede seiner Szenen sie mitübersetzen.
use anyhow::{Context, Result, ensure};
use skald_core::files::Workspace;

macro_rules! files { ($($n:literal),*) => { &[$(($n, include_str!(concat!("shaders/", $n, ".slang")))),*] } }
/// Name → Quelltext. Der Kopf jeder Datei sagt, was sie macht und wie man sie benutzt
const SHADERS: &[(&str, &str)] = files!(
    "bricks",
    "comic",
    "dissolve",
    "fireflies",
    "hatch",
    "heat",
    "hologram",
    "lava",
    "life",
    "outline",
    "portal",
    "retro",
    "rune",
    "shield",
    "snowcap",
    "toon",
    "toon_water",
    "underwater",
    "waves",
    "xray"
);

/// Erste Zeile ohne Zeichen für den Kommentar
fn about(t: &str) -> &str {
    t.lines().next().unwrap_or_default().trim_start_matches('/').trim()
}
/// Kommentar am Anfang
fn head(t: &str) -> impl Iterator<Item = &str> {
    t.lines().take_while(|l| l.starts_with("//"))
}
pub fn names() -> String {
    SHADERS.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")
}
pub fn list() -> String {
    let all: String = SHADERS.iter().map(|(n, t)| format!("{n:<14}{}\n", about(t))).collect();
    format!("Shaders to take along, one small file each:\n{all}")
}
/// Der Shader mit diesem Namen
pub fn text(name: &str) -> Option<String> {
    SHADERS.iter().find(|s| s.0 == name).map(show)
}
/// Einer, dessen Kopf dieses Wort nennt
pub fn mentions(word: &str) -> Option<String> {
    let w = word.to_lowercase();
    SHADERS.iter().find(|s| head(s.1).any(|l| l.to_lowercase().contains(&w))).map(show)
}
fn show((n, t): &(&str, &str)) -> String {
    format!(
        "# shaders/{n}.slang\n{t}\n## Take it along\nskald recipe {n} --save    writes it into shaders/ of your game. \
         How shaders work: skald docs first-shader, skald docs shaders\n"
    )
}
/// Ins Spiel legen. Was dort schon so heißt, bleibt
pub fn save(root: &Workspace, game: &str, name: &str) -> Result<String> {
    let t = SHADERS.iter().find(|s| s.0 == name);
    let t = t.with_context(|| format!("Only shaders can be saved. There is no shader '{name}': {}", names()))?.1;
    let to = root.game(game).join("shaders").join(format!("{name}.slang"));
    ensure!(!to.exists(), "{} exists already. Rename or delete it first.", to.display());
    std::fs::create_dir_all(to.parent().unwrap_or(&to))?;
    std::fs::write(&to, t).with_context(|| format!("{} cannot be written", to.display()))?;
    let head: String = head(t).map(|l| format!("{}\n", l.trim_start_matches('/'))).collect();
    Ok(format!("{} is there. How to use it:\n\n{head}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_render::{ComputeDesc, Hook, MaterialDesc, ScreenDesc, ShaderFile, Shelf, WaterDesc};

    fn shelf() -> Shelf {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools/recipe/shaders");
        let file = |n: &str| ShaderFile {
            name: n.into(),
            path: dir.join(format!("{n}.slang")),
            label: format!("shaders/{n}.slang"),
            text: None,
        };
        Shelf::load(&SHADERS.iter().map(|s| file(s.0)).collect::<Vec<_>>())
    }
    /// Eingerückte Zeilen im Kopf, die mit einer Tabelle beginnen
    fn tables(t: &str) -> Vec<String> {
        let mut out = vec![String::new()];
        for l in head(t) {
            match l.strip_prefix("//     ") {
                Some(l) => *out.last_mut().unwrap() += &format!("{l}\n"),
                None => out.push(String::new()),
            }
        }
        out.retain(|b| b.starts_with('['));
        out
    }
    #[test]
    fn their_heads_show_lines_that_work() {
        let shelf = shelf();
        assert_eq!(shelf.shaders.iter().filter(|s| s.parts().1.is_none()).count(), SHADERS.len());
        for (n, t) in SHADERS {
            let all = tables(t);
            assert!(!all.is_empty(), "{n} does not say how to use it");
            for (k, v) in all.iter().flat_map(|t| t.parse::<toml::Table>().unwrap()) {
                if k == "screen" {
                    let s: Vec<ScreenDesc> = v.try_into().unwrap();
                    ScreenDesc::check_all(&s).unwrap();
                    s.iter().for_each(|s| shelf.fits(s.at.hook(), &s.shader, &s.values).unwrap());
                } else if k == "compute" {
                    let s: Vec<ComputeDesc> = v.try_into().unwrap();
                    ComputeDesc::check_all(&s).unwrap();
                    s.iter().for_each(|s| s.fits(&shelf).unwrap());
                } else if k == "water" {
                    let w: Vec<WaterDesc> = v.try_into().unwrap();
                    w.iter().for_each(|w| shelf.fits(Hook::Water, &w.shader, &w.values).unwrap());
                } else {
                    let m: MaterialDesc = v.try_into().unwrap();
                    assert_eq!(m.shader.as_deref().and_then(|s| s.split(':').next()), Some(*n));
                    shelf.check(&[(k, m)]).unwrap();
                }
            }
        }
    }
    #[test]
    fn they_are_found_by_name_and_by_word() {
        assert!(text("shield").is_some() && text("dome").is_none());
        assert!(mentions("snow").unwrap().contains("snowcap.slang"));
        assert!(list().contains("xray"));
    }
    /// Nur, wo der Übersetzer für Shader liegt
    #[test]
    fn they_compile() {
        let dir = std::env::temp_dir().join(format!("skald-ready-{}", std::process::id()));
        let paths = crate::boot::shaders(&Workspace::shared(crate::boot::home().unwrap(), &dir));
        if paths.slangc.is_file() {
            let r = shelf().prove(&paths);
            std::fs::remove_dir_all(&dir).ok();
            r.unwrap();
        }
    }
}
