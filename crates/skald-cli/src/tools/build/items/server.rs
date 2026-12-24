//! Dasselbe für einen Server ohne Bild und Ton. Er rechnet die ganze Welt, also braucht er alles, woran man sich stößt und
//! was etwas dauert. Was man nur sieht oder hört, bleibt weg, und dafür braucht der Bau auch keine Grafikkarte.
use super::{Items, cook_models, mesh};
use anyhow::{Context, Result};
use skald_asset::apart;
use skald_core::{
    assets::{Assets, Needs},
    files::Item,
    texts::silent,
    world::CharDesc,
};
use skald_sound::clip::KINDS;
use std::path::{Path, PathBuf};

impl Items {
    /// `bare`: Ordner für die gekürzten Dateien. Er muss bleiben, bis alles geschrieben ist
    pub fn for_server(game: &str, a: &mut Assets, bare: &Path) -> Result<Vec<Item>> {
        let need = a.needs(None)?;
        cook_models(a, &need)?;
        let mut i = Self::default();
        i.texts(game, a)?;
        i.sources(a)?;
        i.0.retain(|to, _| !to.ends_with(".vol"));
        i.nets(a)?;
        i.lands(a)?;
        CharDesc::cook_moves(a)?;
        i.motions(game, a);
        i.fonts(a);
        i.speech(game, a)?;
        i.solid(a, &need, bare)?;
        i.hush(a, bare)?;
        Ok(i.list())
    }
    /// Von jedem Modell nur, was ein Hindernis daraus macht
    fn solid(&mut self, a: &Assets, need: &Needs, bare: &Path) -> Result<()> {
        let all: Vec<&String> = need.models.iter().collect();
        for c in all.chunks(6) {
            let made: Vec<PathBuf> = apart(c, |m| {
                let to = place(bare, &mesh(m))?;
                a.cook.mesh(m)?.unseen(&to).with_context(|| format!("model '{m}'"))?;
                Ok(to)
            })?;
            for (m, from) in c.iter().zip(made) {
                self.add(from, mesh(m));
                self.beside(a, m);
            }
        }
        Ok(())
    }
    /// Skripte fragen, ob es ein Bild für eine Lampe gibt und wie lange eine Aufnahme dauert. Beides wissen auch Dateien,
    /// in denen sonst nichts steht
    fn hush(&mut self, a: &Assets, bare: &Path) -> Result<()> {
        let nothing = place(bare, "nothing")?;
        std::fs::write(&nothing, b"")?;
        for (to, from) in self.0.iter_mut().filter(|x| is_sound(x.0)) {
            let b = std::fs::read(&*from).with_context(|| format!("could not read {}", from.display()))?;
            *from = match silent(&b) {
                Some(s) => {
                    let f = place(bare, to)?;
                    std::fs::write(&f, s)?;
                    f
                }
                None => nothing.clone(),
            };
        }
        for s in a.lamp_pictures() {
            self.add(nothing.clone(), format!("cache/cooked/{s}.lamp.skt"));
        }
        Ok(())
    }
}
/// Eine Datei unter `bare`, ihr Ordner ist danach da
fn place(bare: &Path, name: &str) -> Result<PathBuf> {
    let p = bare.join(name);
    let dir = p.parent().context("no folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("The folder {} cannot be created", dir.display()))?;
    Ok(p)
}
fn is_sound(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, x)| KINDS.iter().any(|k| x.eq_ignore_ascii_case(k)))
}
