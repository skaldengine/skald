//! Alle Dateien, die ein fertiges Spiel braucht: woher sie kommen und wie sie dort heißen.
mod server;

use anyhow::Result;
use skald_asset::apart;
use skald_core::files::Workspace;
use skald_core::{
    assets::{Assets, Needs},
    files::{Item, list, walk},
    scene::SceneDesc,
    script::Game,
    world::CharDesc,
};
use skald_render::Renderer;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Name im Spiel → Datei auf der Platte. Sortiert, damit derselbe Stand immer dieselben Pakete ergibt
#[derive(Default)]
pub struct Items(BTreeMap<String, PathBuf>);

impl Items {
    /// Alles aufbereiten, was noch nicht im Cache liegt, und auflisten, was das Spiel wirklich benutzt.
    pub fn collect(root: &Workspace, game: &str, a: &Assets, r: &mut Renderer) -> Result<Vec<Item>> {
        let mut need = a.needs(None)?;
        cook_models(a, &need)?;
        // Erst die fertigen Modelle sagen, welche Materialien sie tragen
        need.sets = a.shipped_sets(&need)?;
        cook_art(a, &need)?;
        a.upload_tables(r)?;
        let mut i = Self::default();
        i.texts(game, a)?;
        i.shaders(root, r)?;
        i.art(a, &need)?;
        i.sources(a)?;
        i.nets(a)?;
        i.lands(a)?;
        i.sounds(a)?;
        CharDesc::cook_moves(a)?;
        i.motions(game, a);
        i.fonts(a);
        i.speech(game, a)?;
        Ok(i.list())
    }
    fn list(self) -> Vec<Item> {
        self.0.into_iter().map(|(path, from)| Item { path, from }).collect()
    }
    fn add(&mut self, from: PathBuf, to: String) {
        self.0.insert(to, from);
    }
    /// Alles aus einem Ordner, unter denselben Namen
    fn all(&mut self, files: Vec<PathBuf>, dir: &str) {
        for f in files {
            let to = format!("{dir}/{}", f.file_name().unwrap().to_string_lossy());
            self.add(f, to);
        }
    }
    /// Szenen, Skripte und Werte des Spiels
    fn texts(&mut self, game: &str, a: &Assets) -> Result<()> {
        let out = |f: &Path| a.left_out.iter().any(|s| of_scene(&a.game, s, f));
        for f in shipped(&a.game).into_iter().filter(|f| !out(f)) {
            let to = format!("games/{game}/{}", f.strip_prefix(&a.game)?.to_string_lossy().replace('\\', "/"));
            self.add(f, to);
        }
        // Benutzte Pakete liegen im fertigen Spiel immer beim Spiel. Ihre Beispiele bleiben draußen
        for p in a.packs.list.iter() {
            for f in shipped(&p.dir).into_iter().filter(|f| !f.starts_with(p.dir.join("scenes"))) {
                let rel = f.strip_prefix(&p.dir)?.to_string_lossy().replace('\\', "/");
                self.add(f, format!("games/{game}/packages/{}/{rel}", p.info.name));
            }
        }
        Ok(())
    }
    /// Quelltexte und fertig übersetzte Shader
    fn shaders(&mut self, root: &Workspace, r: &Renderer) -> Result<()> {
        // Der Editor bleibt draußen
        let own = |v: Vec<PathBuf>| v.into_iter().filter(|p| !editor(p)).collect();
        self.all(own(list(root.engine("shaders"))), "shaders");
        self.all(own(r.pipelines.files()?), "cache/shaders");
        Ok(())
    }
    /// Bruchstücke, Dicken und Stoff, die neben einem Modell liegen
    fn beside(&mut self, a: &Assets, model: &str) {
        for (f, to) in a.cook.beside_mesh(model) {
            self.add(f, format!("cache/cooked/{to}"));
        }
    }
    /// Aufbereitete Modelle, Himmel und Texturen
    fn art(&mut self, a: &Assets, need: &Needs) -> Result<()> {
        let ck = &a.cook;
        for m in &need.models {
            self.add(ck.mesh_files(m).1, mesh(m));
            self.beside(a, m);
        }
        for s in a.skies()? {
            self.add(ck.sky_files(&s).1, sky(&s));
        }
        for s in a.lamp_pictures() {
            self.add(ck.lamp_files(&s).1, format!("cache/cooked/{s}.lamp.skt"));
        }
        for s in &need.sets {
            for (f, to) in ck.set_files(s).1.into_iter().zip(set(s)) {
                self.add(f, to);
            }
        }
        self.all(["font.skt", "blue.skt"].map(|f| ck.cooked.join(f)).into(), "cache/cooked");
        Ok(())
    }
    /// Schrift, Höhenkarten und, wenn es im Spiel brennt, das Feuer liegen unverändert bei
    fn sources(&mut self, a: &Assets) -> Result<()> {
        let own = a.list("scenes", "toml").into_iter().filter_map(|s| SceneDesc::head(a, &s).ok()?.height);
        let all = ["font.json", a.info.height.as_str()].map(String::from);
        let fire = a.burns().then(|| "fire.vol".to_string());
        let smoke = a.volumes()?.into_iter().map(|v| format!("volumes/{v}.vol"));
        for f in all.into_iter().chain(fire).chain(own).chain(smoke) {
            let p = a.cook.source(&f);
            // Ohne Höhenkarte ist der Name leer und zeigt auf den Ordner
            if p.is_file() {
                self.add(p, source(&f));
            }
        }
        Ok(())
    }
    /// Wegenetze der Szenen mit `[nav]`. Fehlt eines, entsteht es beim Aufbau der Welt
    fn nets(&mut self, a: &Assets) -> Result<()> {
        for s in a.list("scenes", "toml") {
            if SceneDesc::load(a, &s)?.nav.is_none() {
                continue;
            }
            drop(Game::world(a, &s)?);
            let [f, _] = a.cook.nav_files(&s);
            self.add(f, format!("cache/cooked/nav_{s}.nav"));
        }
        Ok(())
    }
    /// Gerechnete Raster der Landschaften und Bilder echter Höhen
    fn lands(&mut self, a: &Assets) -> Result<()> {
        let used = a.list("scenes", "toml").into_iter().filter_map(|s| SceneDesc::head(a, &s).ok()?.land);
        for n in used {
            let c = a.land(&n)?;
            for f in c.land.files() {
                let [own, cooked] = a.cook.land_dirs().map(|d| d.join(&f));
                self.add(if own.is_file() { own } else { cooked }, format!("cache/cooked/{f}"));
            }
        }
        Ok(())
    }
    /// Bibliotheken aufgenommener Bewegungen und fertige Suchtabellen
    fn motions(&mut self, game: &str, a: &Assets) {
        for n in a.libs.names() {
            if let Some(f) = a.libs.file(&n) {
                self.add(f, format!("games/{game}/motions/{n}.skmo"));
            }
        }
        self.all(list(&a.libs.cooked), &format!("cache/cooked/{game}/moves"));
    }
    /// Nur Schriften, die `ui.toml` nennt
    fn fonts(&mut self, a: &Assets) {
        for f in a.kit.desc.font.values().flat_map(|d| d.files.iter().chain(d.language.values().flatten())) {
            let p = a.cook.source(&format!("fonts/{f}"));
            if p.is_file() {
                self.add(p, source(&format!("fonts/{f}")));
            }
        }
    }
    /// Klänge aus dem Spiel, seinen Paketen und cache/art
    fn sounds(&mut self, a: &Assets) -> Result<()> {
        for (from, name) in super::sound::cook(a)? {
            // Derselbe Klang liegt manchmal in zwei Formaten im Ordner, einer genügt
            let stem = format!("cache/cooked/sounds/{}.", name.rsplit_once('.').map_or(&*name, |n| n.0));
            self.0.retain(|to, _| !to.starts_with(&stem));
            self.add(from, format!("cache/cooked/sounds/{name}"));
        }
        Ok(())
    }
    /// Sprachaufnahmen und ihre Lippen
    fn speech(&mut self, game: &str, a: &Assets) -> Result<()> {
        a.speech()?;
        for t in a.takes()? {
            let lips = a.cook.lips_file(&t);
            if t.line.is_some() {
                // Der Klang selbst liegt schon bei den Texten
                self.add(lips, format!("cache/cooked/{game}/speech/{}.lips", t.name));
            } else {
                self.all(vec![lips, t.sound], "cache/cooked/speech");
            }
        }
        Ok(())
    }
}

/// `scenes/<s>.toml` und was in `scenes/<s>/` liegt. Ihr Skript bleibt, eine andere Szene darf es benutzen
fn of_scene(game: &Path, s: &str, f: &Path) -> bool {
    let d = game.join("scenes");
    *f == d.join(format!("{s}.toml")) || f.starts_with(d.join(s))
}
fn editor(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("editor_"))
}

// Wo Aufbereitetes im fertigen Spiel liegt
pub fn mesh(n: &str) -> String {
    format!("cache/cooked/{n}.skm")
}
pub fn sky(n: &str) -> String {
    format!("cache/cooked/{n}.sky.skt")
}
pub fn set(n: &str) -> [String; 3] {
    [0, 1, 2].map(|i| format!("cache/cooked/{n}.{i}.skt"))
}
pub fn source(n: &str) -> String {
    format!("cache/cooked/{}", n.replace('\\', "/"))
}

/// Aufbereiten, was im Cache fehlt oder veraltet ist, auch wenn der Dev-Modus noch nie lief
fn cook_models(a: &Assets, need: &Needs) -> Result<()> {
    // Immer nur wenige zugleich im Speicher
    for c in need.models.iter().collect::<Vec<_>>().chunks(6) {
        apart(c, |m| match a.cook.mesh_info(m)?.bones.is_empty() {
            true => Ok(()),
            false => a.cook.girth(m).map(drop),
        })?;
    }
    Ok(())
}
/// Dasselbe für Texturen, Bilder der Lampen und Himmel
fn cook_art(a: &Assets, need: &Needs) -> Result<()> {
    for c in need.sets.iter().collect::<Vec<_>>().chunks(4) {
        apart(c, |s| a.cook.set(s).map(drop))?;
    }
    a.lamp_pictures().iter().try_for_each(|s| a.cook.lamp(s).map(drop))?;
    a.skies()?.iter().try_for_each(|s| a.cook.sky(s).map(drop))
}
/// Texte, die das fertige Spiel braucht, dazu Bilder der Anzeige und Sprachaufnahmen, samt Unterordnern: alles außer
/// Testspielern, Vergleichsbildern und dem Zettel von `skald import`. `pictures.toml` geht mit, daraus macht `--report` seine Bilder.
fn shipped(game: &Path) -> Vec<PathBuf> {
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
