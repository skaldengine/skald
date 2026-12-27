mod atlas;
mod desc;
mod draw;
mod face;
mod flow;
mod frame;
mod layout;
mod loading;
pub mod markup;
mod outline;
mod plain;
mod shape;
mod svg;

pub use desc::{BoxDesc, Color, KitDesc, Style, StyleDesc};
pub use frame::{Frames, Panel, Stands};
pub use layout::{Flow, Layout};
pub use loading::{Back, LOADING, LoadingDesc, Place};
pub use markup::plain as without_markup;

use crate::{Folder, files, ui::Font};
use anyhow::{Context, Result, bail, ensure};
use atlas::Atlas;
use face::{Slot, Slots};
use glam::Vec2;
use skald_render::Sheet;
use std::{
    collections::{BTreeMap, HashMap},
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Mutex, RwLock},
};

const KEEP: usize = 3000;

pub struct Kit {
    pub desc: KitDesc,
    faces: Vec<Arc<Slot>>,
    families: BTreeMap<String, Family>,
    pub pictures: BTreeMap<String, Arc<Sheet>>,
    old: Font,
    lang: RwLock<String>,
    keys: RwLock<BTreeMap<String, String>>,
    pub stamp: String,
    atlas: Arc<Mutex<Atlas>>,
    texts: Mutex<HashMap<u64, Arc<Layout>>>,
}
#[derive(Clone, Default)]
struct Family {
    faces: Vec<u16>,
    lang: BTreeMap<String, Vec<u16>>,
}

impl Kit {
    pub fn bare(old: Font) -> Self {
        Self {
            desc: KitDesc::default().on_standard(),
            faces: vec![],
            families: BTreeMap::new(),
            pictures: BTreeMap::new(),
            old,
            lang: RwLock::new(String::new()),
            keys: Default::default(),
            stamp: String::new(),
            atlas: Default::default(),
            texts: Default::default(),
        }
    }
    pub fn apart(&self) -> Self {
        Self {
            desc: self.desc.clone(),
            faces: self.faces.clone(),
            families: self.families.clone(),
            pictures: self.pictures.clone(),
            stamp: self.stamp.clone(),
            atlas: self.atlas.clone(),
            ..Self::bare(self.old.clone())
        }
    }
    pub fn load(a: &Folder, old: Font) -> Result<Self> {
        let k = Self::load_with(a, old, |_, _| true)?;
        let known = |p: &&String| !k.pictures.contains_key(*p);
        for (n, b) in &k.desc.boxes {
            if let Some(p) = b.back.as_ref().filter(known) {
                bail!("ui.toml: [box.{n}] back: the folder ui/ has no picture '{p}'");
            }
        }
        let l = &k.desc.loading;
        if let Some(Back::Picture(p)) = &l.back
            && known(&p)
        {
            bail!("ui.toml: [loading] back: the folder ui/ has no picture '{p}'");
        }
        ensure!(
            l.icon.is_empty() || k.desc.icon.contains_key(&l.icon),
            "ui.toml: [loading] icon: there is no [icon] '{}'",
            l.icon
        );
        Ok(k)
    }
    pub fn for_loading(a: &Folder, old: Font) -> Result<Self> {
        Self::load_with(a, old, |d, n| matches!(&d.loading.back, Some(Back::Picture(p)) if p == n))
    }
    fn load_with(a: &Folder, old: Font, wanted: impl Fn(&KitDesc, &str) -> bool) -> Result<Self> {
        let desc: KitDesc = if files::exists(a.game.join("ui.toml")) { a.toml("ui.toml")? } else { Default::default() };
        ensure!(
            (0.0..=0.12).contains(&desc.text_outline),
            "ui.toml: text_outline is {}, but it is a share of the size of the letters: use 0 to 0.12",
            desc.text_outline
        );
        let mut k = Self { desc: desc.on_standard(), ..Self::bare(old) };
        k.load_fonts(a)?;
        for (n, i) in &k.desc.icon {
            let (d, size) = i.path();
            let o = svg::outline(d, size, 24.0).with_context(|| format!("ui.toml: icon '{n}'"))?;
            let near = |p: Vec2| p.cmpgt(Vec2::splat(-24.0)).all() && p.cmplt(Vec2::splat(48.0)).all();
            ensure!(
                o.points().all(near),
                "ui.toml: icon '{n}' reaches far outside its square of {size} × {size}. Name the size it was drawn in: \
                 {{ d = \"…\", size = 512 }}"
            );
        }
        let all = a.list("ui", "png").into_iter().chain(a.list("ui", "jpg"));
        for n in all.filter(|n| wanted(&k.desc, n)).collect::<Vec<_>>() {
            let p = ["png", "jpg"].map(|x| a.packs.path(&format!("ui/{n}.{x}")));
            let p = p.into_iter().collect::<std::io::Result<Vec<_>>>()?;
            let p = p.iter().find(|p| files::exists(p)).context("no picture")?;
            let (size, px) = skald_asset::picture(&files::read(p)?).with_context(|| p.display().to_string())?;
            k.pictures.insert(n, Arc::new(Sheet::picture(size, px)));
        }
        Ok(k)
    }
    pub fn stamp(a: &Folder) -> String {
        let mut all = vec![a.game.join("ui.toml")];
        all.extend([a.game.join("fonts"), a.game.join("ui"), a.art.join("fonts")].iter().flat_map(files::list));
        let of = |p: &std::path::PathBuf| {
            let m = std::fs::metadata(p).ok()?;
            Some(format!("{}:{}:{:?}", p.display(), m.len(), m.modified().ok()?))
        };
        all.iter().map(|p| of(p).unwrap_or_default()).collect::<Vec<_>>().join("|")
    }
    fn load_fonts(&mut self, a: &Folder) -> Result<()> {
        let mut all = Slots::default();
        for (name, d) in &self.desc.font {
            let mut f = Family { faces: all.add(a, d, &d.files, None)?, ..Default::default() };
            if let Some(first) = f.faces.first().map(|i| all.list[*i as usize].clone()) {
                for (lang, l) in &d.language {
                    let mut own = all.add(a, d, l, Some(&first))?;
                    own.extend(f.faces.iter().copied());
                    f.lang.insert(lang.clone(), own);
                }
            }
            self.families.insert(name.clone(), f);
        }
        self.faces = all.list;
        let known = |n: &Option<String>| n.as_ref().is_none_or(|n| n == "text" || self.families.contains_key(n));
        for (n, s) in &self.desc.style {
            ensure!(known(&s.font), "ui.toml: style '{n}' uses an unknown font '{}'", s.font.as_deref().unwrap_or(""));
        }
        Ok(())
    }
    pub fn built_in(&self) -> &Font {
        &self.old
    }
    pub fn has_fonts(&self) -> bool {
        !self.faces.is_empty()
    }
    pub fn language(&self) -> String {
        self.lang.read().unwrap().clone()
    }
    pub fn set_language(&self, code: &str) {
        *self.lang.write().unwrap() = code.into();
        self.texts.lock().unwrap().clear();
    }
    pub fn begins(&self, code: &str) -> bool {
        self.atlas.lock().unwrap().warm.insert(code.into())
    }
    pub fn is_rtl(&self) -> bool {
        let l = self.lang.read().unwrap();
        ["ar", "he", "fa", "ur", "xr"].contains(&l.split('-').next().unwrap_or(""))
    }
    fn tongue(&self) -> Option<harfrust::Language> {
        harfrust::Language::new(self.lang.read().unwrap().as_bytes())
    }
    fn family(&self, name: &str) -> &[u16] {
        let l = self.lang.read().unwrap();
        let of = |n: &str| self.families.get(n).map(|f| &f.lang.get(&*l).unwrap_or(&f.faces)[..]);
        of(name).filter(|f| !f.is_empty()).or_else(|| of("text")).unwrap_or_default()
    }

    pub fn style(&self, name: &str) -> Result<Style> {
        let of = |n: &str| self.desc.style.get(n);
        let base = Style::default().with(of("body").unwrap_or(&StyleDesc::default()));
        if name.is_empty() || name == "body" {
            return Ok(base);
        }
        let have = || self.desc.style.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
        of(name).map(|s| base.with(s)).with_context(|| format!("ui.toml has no style '{name}'. Available: {}", have()))
    }
    fn nested(&self, base: &Style, names: &[String]) -> Style {
        names.iter().filter_map(|n| self.desc.style.get(n)).fold(base.clone(), |s, d| s.with(d))
    }
    pub fn key_label(&self, action: &str) -> String {
        let own = self.keys.read().unwrap().get(action).cloned();
        own.or_else(|| self.desc.key.get(action).cloned()).unwrap_or_else(|| action.to_uppercase())
    }
    pub fn name_keys(&self, all: BTreeMap<String, String>) {
        let mut k = self.keys.write().unwrap();
        if *k != all {
            *k = all;
            self.texts.lock().unwrap().clear();
        }
    }
    fn icon(&self, name: &str) -> Option<u32> {
        self.desc.icon.keys().position(|k| k == name).map(|i| i as u32)
    }

    pub fn layout(&self, rich: &str, style: &Style, flow: Flow) -> Arc<Layout> {
        let mut h = DefaultHasher::new();
        (rich, &style.font, style.upper, flow).hash(&mut h);
        let numbers = [style.size, style.spacing, style.line, style.shadow, style.outline, style.bold];
        numbers.iter().chain(&style.color).chain(&style.outline_color).for_each(|v| v.to_bits().hash(&mut h));
        let key = h.finish();
        if let Some(l) = self.texts.lock().unwrap().get(&key) {
            return l.clone();
        }
        let l = Arc::new(self.set(rich, style, flow));
        let mut t = self.texts.lock().unwrap();
        if t.len() >= KEEP {
            t.clear();
        }
        t.insert(key, l.clone());
        l
    }
    pub fn missing(&self, t: &str) -> Vec<char> {
        let faces = self.family("text");
        let skip = |c: &char| c.is_whitespace() || c.is_control() || ('\u{200b}'..='\u{200f}').contains(c);
        let has = |c: char| faces.iter().any(|f| self.faces[*f as usize].has(c).is_some());
        let mut out: Vec<char> = t.chars().filter(|c| !skip(c) && !faces.is_empty() && !has(*c)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
    pub fn warm(&self, texts: &[String]) {
        if !self.has_fonts() {
            return;
        }
        let mut fonts: Vec<_> = self.desc.style.keys().filter_map(|n| self.style(n).ok()).collect();
        fonts.push(Style::default());
        fonts.sort_by(|a, b| a.font.cmp(&b.font));
        fonts.dedup_by(|a, b| a.font == b.font);
        for t in texts {
            for s in &fonts {
                let l = self.set(t, s, Flow::default());
                let todo = self.atlas.lock().unwrap().missing(l.letters());
                if todo.is_empty() {
                    continue;
                }
                let made = self.draw_ahead(&todo);
                let mut atlas = self.atlas.lock().unwrap();
                if !atlas.has_room() || !atlas.set(self, made) {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
