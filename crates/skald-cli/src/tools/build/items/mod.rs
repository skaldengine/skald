mod server;
#[cfg(test)]
mod tests;
mod web;

use super::texts::{of_scene, shipped};
use anyhow::Result;
use skald_asset::apart;
use skald_core::files::Workspace;
use skald_core::{
    assets::{Assets, Needs},
    files::{Item, list},
    scene::SceneDesc,
    script::Game,
    world::CharDesc,
};
use skald_packages::is_hidden;
use skald_render::Renderer;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Items(BTreeMap<String, PathBuf>);

impl Items {
    pub fn collect(root: &Workspace, game: &str, a: &mut Assets, r: &mut Renderer) -> Result<Vec<Item>> {
        let mut need = a.needs(None)?;
        cook_models(a, &need)?;
        need.sets = a.shipped_sets(&need)?;
        cook_art(a, &need)?;
        a.upload_tables(r)?;
        let mut i = Self::default();
        i.texts(game, a)?;
        i.shaders(root, a, r)?;
        i.art(a, &need)?;
        i.sources(a)?;
        i.nets(a)?;
        i.lands(a)?;
        i.outlooks(a)?;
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
    pub(super) fn add(&mut self, from: PathBuf, to: String) {
        self.0.insert(to, from);
    }
    fn all(&mut self, files: Vec<PathBuf>, dir: &str) {
        for f in files {
            let to = format!("{dir}/{}", f.file_name().unwrap().to_string_lossy());
            self.add(f, to);
        }
    }
    fn texts(&mut self, game: &str, a: &Assets) -> Result<()> {
        let out = |f: &Path| a.left_out.iter().any(|s| of_scene(&a.game, s, f));
        for f in shipped(&a.game).into_iter().filter(|f| !out(f)) {
            let to = format!("games/{game}/{}", f.strip_prefix(&a.game)?.to_string_lossy().replace('\\', "/"));
            self.add(f, to);
        }
        for p in a.packs.list.iter() {
            let stays = ["scenes", "example", "check.luau", "folders.toml"].map(|n| p.dir.join(n));
            let hidden = |f: &Path| f.strip_prefix(&p.dir).is_ok_and(is_hidden);
            let all = shipped(&p.dir).into_iter();
            for f in all.filter(|f| !stays.iter().any(|s| f.starts_with(s)) && !hidden(f)) {
                let rel = f.strip_prefix(&p.dir)?.to_string_lossy().replace('\\', "/");
                self.add(f, format!("games/{game}/packages/{}/{rel}", p.info.name));
            }
        }
        Ok(())
    }
    fn shaders(&mut self, root: &Workspace, a: &Assets, r: &mut Renderer) -> Result<()> {
        for s in a.solid_scenes() {
            r.enlist_worn(&a.worn_by(&s, &[])?)?;
        }
        let own = |v: Vec<PathBuf>| v.into_iter().filter(|p| !editor(p)).collect();
        self.all(own(list(root.engine("shaders"))), "shaders");
        self.all(own(r.shader_files()?), "cache/shaders");
        Ok(())
    }
    pub(super) fn beside(&mut self, a: &Assets, model: &str) {
        for (f, to) in a.cook.beside_mesh(model) {
            self.add(f, format!("cache/cooked/{to}"));
        }
    }
    fn art(&mut self, a: &Assets, need: &Needs) -> Result<()> {
        let ck = &a.cook;
        self.models(a, need);
        for s in a.skies()? {
            self.add(ck.sky_files(&s).1, sky(&s));
        }
        for s in a.lamp_pictures() {
            self.add(ck.lamp_files(&s).1, format!("cache/cooked/{s}.lamp.skt"));
        }
        self.sets(a, need);
        self.all(["font.skt", "blue.skt"].map(|f| ck.cooked.join(f)).into(), "cache/cooked");
        Ok(())
    }
    fn sources(&mut self, a: &Assets) -> Result<()> {
        let own = a.list("scenes", "toml").into_iter().filter_map(|s| SceneDesc::head(a, &s).ok()?.height);
        let all = ["font.json", a.info.height.as_str()].map(String::from);
        let fire = a.burns().then(|| "fire.vol".to_string());
        let smoke = a.volumes()?.into_iter().map(|v| format!("volumes/{v}.vol"));
        for f in all.into_iter().chain(fire).chain(own).chain(smoke) {
            let p = a.cook.source(&f);
            if p.is_file() {
                self.add(p, source(&f));
            }
        }
        Ok(())
    }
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
    fn motions(&mut self, game: &str, a: &Assets) {
        for n in a.libs.names() {
            if let Some(f) = a.libs.file(&n) {
                self.add(f, format!("games/{game}/motions/{n}.skmo"));
            }
        }
        self.all(list(&a.libs.cooked), &format!("cache/cooked/{game}/moves"));
    }
    fn fonts(&mut self, a: &Assets) {
        for f in a.kit.desc.font.values().flat_map(|d| d.files.iter().chain(d.language.values().flatten())) {
            let p = a.cook.source(&format!("fonts/{f}"));
            if p.is_file() {
                self.add(p, source(&format!("fonts/{f}")));
            }
        }
    }
    fn sounds(&mut self, a: &Assets) -> Result<()> {
        for (from, name) in super::sound::cook(a)? {
            let stem = format!("cache/cooked/sounds/{}.", name.rsplit_once('.').map_or(&*name, |n| n.0));
            self.0.retain(|to, _| !to.starts_with(&stem));
            self.add(from, format!("cache/cooked/sounds/{name}"));
        }
        Ok(())
    }
    fn speech(&mut self, game: &str, a: &Assets) -> Result<()> {
        a.speech()?;
        for t in a.takes()? {
            let lips = a.cook.lips_file(&t);
            if t.line.is_some() {
                self.add(lips, format!("cache/cooked/{game}/speech/{}.lips", t.name));
            } else {
                self.all(vec![lips, t.sound], "cache/cooked/speech");
            }
        }
        Ok(())
    }
}

fn editor(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("editor_"))
}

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

fn cook_models(a: &mut Assets, need: &Needs) -> Result<()> {
    for c in need.models.iter().collect::<Vec<_>>().chunks(6) {
        apart(c, |m| match a.cook.mesh(m)?.info.bones.is_empty() {
            true => Ok(()),
            false => a.cook.girth(m).map(drop),
        })?;
    }
    a.load_infos(&need.models)
}
fn cook_art(a: &Assets, need: &Needs) -> Result<()> {
    for c in need.sets.iter().collect::<Vec<_>>().chunks(4) {
        apart(c, |s| a.cook.set(s).map(drop))?;
    }
    a.lamp_pictures().iter().try_for_each(|s| a.cook.lamp(s).map(drop))?;
    a.skies()?.iter().try_for_each(|s| a.cook.sky(s).map(drop))
}
