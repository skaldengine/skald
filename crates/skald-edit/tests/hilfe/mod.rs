//! Ein kleines Spiel auf der Platte, für die Tests nebenan.
#![allow(dead_code)]
use skald_core::{assets::Assets, scene::SceneDesc};
use std::path::PathBuf;

pub struct Place(pub PathBuf);
impl Place {
    pub fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("skald_edit_{name}"));
        std::fs::remove_dir_all(&root).ok();
        let p = Self(root);
        p.write("game.toml", "title = \"t\"\nstart = \"s\"\nheight = \"\"\n");
        let font = p.0.join("cache/cooked/font.json");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(font, r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
        files.iter().for_each(|(f, t)| p.write(f, t));
        p
    }
    pub fn game(&self) -> PathBuf {
        self.0.join("games/t")
    }
    pub fn write(&self, f: &str, t: &str) {
        let p = self.game().join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    pub fn read(&self, f: &str) -> String {
        std::fs::read_to_string(self.game().join(f)).unwrap()
    }
    pub fn assets(&self) -> Assets {
        Assets::open(&skald_core::files::Workspace::flat(&self.0), "t").unwrap()
    }
}
/// Jedes Ding der geladenen Szene als Text, sortiert: gleich, wenn dieselbe Welt entsteht
pub fn world(a: &Assets, scene: &str) -> Vec<String> {
    let s = SceneDesc::load(a, scene).unwrap();
    let mut v = vec![];
    for e in &s.entity {
        let e = skald_core::scene::EntityDesc { origin: None, ..e.clone() };
        v.push(format!("{e:?}"));
    }
    for p in &s.place {
        for r in &p.rows {
            let mut e = skald_core::scene::EntityDesc { origin: None, ..p.base.clone() };
            (e.model, e.pos, e.rot) = (p.models[r.model as usize].clone(), r.pos, r.rot);
            let one = r.scale.x == r.scale.y && r.scale.x == r.scale.z;
            use skald_core::scene::Scale::*;
            e.scale = if one { One(r.scale.x) } else { Each(r.scale.into()) };
            (e.snow, e.glow) = (r.snow, r.glow);
            v.push(format!("{e:?}"));
        }
    }
    v.extend(s.light.iter().map(|l| format!("{l:?}")));
    v.extend(s.scatter.iter().map(|l| format!("{l:?}")));
    v.extend(s.water.iter().map(|l| format!("{l:?}")));
    v.extend(s.mist.iter().map(|l| format!("{l:?}")));
    v.sort();
    v
}
