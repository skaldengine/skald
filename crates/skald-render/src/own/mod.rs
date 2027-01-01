mod choice;
mod given;
mod kept;
mod look;
mod note;
mod on;
mod parse;
mod part;
mod picture;
mod prove;
mod step;
mod stock;
mod table;
#[cfg(test)]
mod tests;
mod text;
mod variant;

pub(crate) use choice::bit;
pub use choice::{Dressed, Worn};
pub(crate) use given::laid;
pub use given::{Given, Laid, Shade};
pub use look::{Hook, OwnLook};
pub use on::On;
pub use parse::{Does, Kind, OwnValue};
pub(crate) use picture::row_name;
pub use picture::{PictureDesc, PictureFormat, PictureSize, check_pictures};
pub(crate) use step::Grids;
pub use step::{CellAnswer, CellAnswers, ComputeDesc, MOST_ASKED, ScreenAt, ScreenDesc, ScreenView};
pub use stock::Stock;
pub(crate) use stock::{OwnMat, Owned};
pub(crate) use table::{Rows, Seen, Table, flags};
pub(crate) use text::{LAND_STEPS, STEPS, blows};

use anyhow::{Result, anyhow, ensure};
use parse::{Head, bare, read};
use skald_gpu::{OWN, Own, vk};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderFile {
    pub name: String,
    pub path: PathBuf,
    pub label: String,
    pub text: Option<Arc<str>>,
    pub on: On,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OwnShader {
    pub name: String,
    pub label: String,
    pub values: Vec<OwnValue>,
    pub does: Does,
    pub(crate) on: On,
    text: String,
    switches: Vec<(String, String)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelf {
    pub shaders: Vec<OwnShader>,
    files: BTreeMap<String, PathBuf>,
    sources: BTreeMap<String, (String, String)>,
    faults: BTreeMap<String, String>,
}

pub(crate) const EFFECT: [(&str, vk::ShaderStageFlags); 2] =
    [("vs", vk::ShaderStageFlags::VERTEX), ("fs", vk::ShaderStageFlags::FRAGMENT)];
pub(crate) fn is_effect(text: &str) -> bool {
    text.contains("void effect(")
}

impl OwnShader {
    fn read(f: &ShaderFile, text: &str) -> Result<Vec<Self>> {
        let clean = bare(text);
        let all = variant::all(&clean)?;
        ensure!(
            all.len() == 1 || !is_effect(text),
            "a shader for 2D has no variants. Remove `#pragma variant` and write a `bool` value"
        );
        let (words, mut out) = (variant::words(&all), vec![]);
        for v in &all {
            let text = variant::settle(text, &clean, v, &words)?;
            let Head { does, values } = read(&text).map_err(|e| match &v.name {
                Some(n) => anyhow!("{e:#} (in the variant '{n}')"),
                None => e,
            })?;
            if !does.any() {
                continue;
            }
            let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let fine = f.name.chars().all(plain);
            ensure!(fine, "rename the file, the name of a shader may only have letters, digits and _");
            let name = v.name.as_ref().map_or_else(|| f.name.clone(), |n| format!("{}:{n}", f.name));
            out.push(Self { name, label: f.label.clone(), values, does, on: f.on, text, switches: v.switches.clone() });
        }
        ensure!(
            all.len() == 1 || !out.is_empty(),
            "it names variants but has none of the functions the engine calls, `skald docs shaders` lists them"
        );
        Ok(out)
    }
    pub fn parts(&self) -> (&str, Option<&str>) {
        self.name.split_once(':').map_or((self.name.as_str(), None), |(f, v)| (f, Some(v)))
    }
    fn is_worn(&self) -> bool {
        self.does.things() && self.on.any()
    }
    fn is_seen(&self) -> bool {
        self.is_worn() && !self.does.plain
    }
    fn is_solid(&self) -> bool {
        self.is_worn() && (self.on.solid() || !self.does.plain)
    }
    fn is_veil(&self) -> bool {
        self.does.surface && self.on.veils
    }
    fn is_thing(&self) -> bool {
        self.on.things || self.on.veils && !self.does.plain
    }
    fn place(&self) -> (u8, u8, &str) {
        let (class, rank) = match self.does {
            _ if self.is_seen() => (0, 0),
            d if d.decal || d.water => (1, 0),
            _ if self.is_worn() => (2, self.on.rank()),
            d if !d.things() => (3, 0),
            _ => (4, 0),
        };
        (class, rank, &self.name)
    }
    fn space(&self) -> String {
        match self.parts() {
            (f, Some(v)) => format!("v{}_{f}_{v}", f.len()),
            (f, None) => format!("s_{f}"),
        }
    }
}
impl Shelf {
    pub fn load(files: &[ShaderFile]) -> Self {
        let (mut texts, mut lost) = (vec![], vec![]);
        for f in files {
            if let Some(t) = f.text.as_ref().filter(|t| !is_effect(t)) {
                texts.push((f.clone(), t.to_string()));
                continue;
            }
            match skald_files::read_to_string(&f.path) {
                Ok(t) => texts.push((f.clone(), t)),
                Err(_) if f.text.is_some() => {
                    lost.push((&f.name, format!("{}: a shader for 2D counts once it is saved. Save it", f.label)))
                }
                Err(e) => lost.push((&f.name, format!("{} cannot be read, save it as UTF-8 text: {e:#}", f.label))),
            }
        }
        let mut s = Self::read(texts);
        lost.into_iter().for_each(|(name, why)| s.set_aside(name, why));
        s
    }
    pub(crate) fn read(all: Vec<(ShaderFile, String)>) -> Self {
        let mut s = Self::default();
        for (f, t) in all {
            let t = t.trim_start_matches('\u{feff}').replace("\r\n", "\n");
            let file = format!("{}.slang", f.name);
            let new = OwnShader::read(&f, &t);
            s.files.insert(file.clone(), f.path);
            s.sources.insert(file, (t, f.label.clone()));
            match new {
                Ok(new) => s.shaders.extend(new),
                Err(e) => s.set_aside(&f.name, format!("{}: {e:#}", f.label)),
            }
        }
        s.shaders.sort_by(|a, b| a.place().cmp(&b.place()));
        s
    }
    pub fn is_solid(&self) -> bool {
        !self.shaders.is_empty()
    }
    pub fn find(&self, name: &str) -> Option<(u32, &OwnShader)> {
        let k = self.shaders.iter().position(|s| s.name == name)?;
        Some((k as u32 + 1, &self.shaders[k]))
    }
    pub fn get(&self, name: &str) -> Result<(u32, &OwnShader)> {
        self.find(name).ok_or_else(|| {
            if let Some(why) = self.faults.get(name) {
                return anyhow!("{why}");
            }
            let base = name.split(':').next().unwrap_or_default();
            if let Some((_, label)) = self.sources.get(&format!("{base}.slang")) {
                let all = self.shaders.iter().map(OwnShader::parts).filter(|p| p.0 == base);
                let all: Vec<_> = all.filter_map(|p| Some(format!("{base}:{}", p.1?))).collect();
                if base != name {
                    return anyhow!(
                        "{label} has no variant '{}'. It has: {}. A line `#pragma variant {} WORD` in it adds one",
                        &name[base.len() + 1..],
                        if all.is_empty() { "none".into() } else { all.join(", ") },
                        &name[base.len() + 1..]
                    );
                }
                if !all.is_empty() {
                    return anyhow!("{label} does nothing without one of its variants, write {}", all.join(" or "));
                }
            }
            if let Some((_, label)) = self.sources.get(&format!("{name}.slang")) {
                return anyhow!(
                    "{label} has none of the functions the engine calls: surface, move, hole, decal, water, particle, \
                     ribbon, cell, speck, screen, draw, light or ui. Look at their spelling and at what they return, `skald docs \
                     shaders` lists them"
                );
            }
            let all: Vec<_> = self.shaders.iter().map(|s| s.name.as_str()).collect();
            anyhow!(
                "there is no shader '{name}'. Write shaders/{name}.slang, `skald docs shaders` shows how. This game \
                 has: {}",
                if all.is_empty() { "none".into() } else { all.join(", ") }
            )
        })
    }
    pub fn own(&self) -> Result<Own> {
        let mut own = Own { files: self.files.clone(), ..Default::default() };
        if self.is_solid() {
            text::make(self, &mut own)?;
        }
        Ok(own)
    }
    pub(crate) fn file(name: &str) -> String {
        format!("{OWN}{name}.slang")
    }
}
