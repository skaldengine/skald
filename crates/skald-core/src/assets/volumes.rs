use super::Assets;
use crate::{
    effects::EffectDesc,
    files::{self, Workspace},
    scene::SceneDesc,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_asset::thin_volume;
use skald_render::{MaterialDesc, OwnKind, OwnShader, Renderer, ShaderFile, Shelf, VolumeTex};
use std::{borrow::Cow, collections::BTreeSet};

#[derive(Deserialize)]
struct VolHead {
    size: [u32; 3],
    frames: u32,
    min: [f32; 3],
    max: [f32; 3],
    #[serde(default = "film")]
    fps: f32,
    #[serde(default)]
    rise: f32,
    #[serde(default)]
    kind: VolKind,
}
#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
enum VolKind {
    #[default]
    Smoke,
    Gas,
}
fn film() -> f32 {
    24.0
}
impl VolHead {
    fn bytes(&self) -> usize {
        self.size.iter().map(|n| *n as usize).product::<usize>() * 2
    }
}
fn read(b: &[u8]) -> Result<(VolHead, Cow<'_, [u8]>)> {
    ensure!(b.len() > 8 && &b[..4] == b"SKVL", "this is no volume, it does not start with SKVL");
    let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
    let (head, rest) = b[8..].split_at_checked(n).context("the file is cut off")?;
    let h: VolHead = serde_json::from_slice(head)?;
    ensure!(h.size.iter().all(|n| (1..=1024).contains(n)), "size needs three numbers from 1 to 1024");
    ensure!((0..3).all(|i| h.max[i] > h.min[i]), "max has to be above min on every axis");
    let packed = rest.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]);
    let all = if packed { Cow::from(zstd::decode_all(rest)?) } else { Cow::from(rest) };
    ensure!(h.frames > 0 && all.len() == h.bytes() * h.frames as usize, "the file is cut off");
    Ok((h, all))
}
fn frames(r: &mut Renderer, name: &str, b: &[u8]) -> Result<VolumeTex> {
    let (h, b) = read(b)?;
    let len = h.bytes();
    let thin = thin_volume(h.size)?;
    let all = (0..h.frames as usize).map(|i| thin(&b[i * len..(i + 1) * len]));
    let first = r.res.sequence(name, all)?;
    let size = std::array::from_fn(|i| h.max[i] - h.min[i]);
    Ok(VolumeTex {
        first,
        frames: h.frames,
        wide: size[0] / size[1],
        lo: h.min,
        size,
        pace: h.fps.max(0.1),
        rise: h.rise,
        gas: h.kind == VolKind::Gas,
    })
}

fn burning(text: &str, out: &mut BTreeSet<String>) {
    if text.contains("fire") && text.contains("volume") {
        flames(&toml::from_str(text).unwrap_or_default(), out);
    }
}
fn flames(t: &toml::Table, out: &mut BTreeSet<String>) {
    for (k, v) in t {
        let all = match v {
            toml::Value::Array(a) => a.iter().collect(),
            _ => vec![v],
        };
        for t in all.into_iter().filter_map(|v| v.as_table()) {
            let name = t.get("volume").and_then(|n| n.as_str()).filter(|n| k == "fire" && !n.is_empty());
            out.extend(name.map(String::from));
            flames(t, out);
        }
    }
}

impl Assets {
    pub(super) fn upload_fire(&self, r: &mut Renderer) -> Result<()> {
        let p = self.cook.raw_or_cooked("fire.vol");
        match files::read(&p) {
            Ok(b) => {
                let v = frames(r, "fire", &b).with_context(|| format!("{}, unpack Skald again", p.display()))?;
                r.fire_tex = Some(v);
            }
            Err(_) if self.burns() => {
                log::warn!("The game has a fire, but fire.vol is missing: only its light is there. Unpack Skald again.")
            }
            Err(_) => {}
        }
        Ok(())
    }
    pub(super) fn upload_volumes(&self, r: &mut Renderer) -> Result<()> {
        self.put_volumes(r, self.volumes()?)
    }
    pub(super) fn put_volumes(&self, r: &mut Renderer, names: BTreeSet<String>) -> Result<()> {
        for n in names {
            if r.res.volumes.contains_key(&n) {
                continue;
            }
            let file = format!("volumes/{n}.vol");
            self.packs.allows(&file)?;
            match files::read(self.cook.raw_or_cooked(&file)) {
                Ok(b) => {
                    let v = frames(r, &n, &b).with_context(|| file)?;
                    r.res.volumes.insert(n, v);
                }
                Err(_) => log::warn!("{file} is missing, what names it stays without its smoke or flame"),
            }
        }
        Ok(())
    }
    pub fn volumes(&self) -> Result<BTreeSet<String>> {
        let mut out: BTreeSet<_> = self.effects()?.into_iter().flat_map(|d| d.volume).map(|v| v.file).collect();
        let own = files::walk(&self.game).into_iter().filter(|p| Workspace::is_source(&self.game, p));
        let brought = self.packs.list.iter().flat_map(|p| p.walk("prefabs"));
        for p in own.chain(brought).filter(|p| p.extension().is_some_and(|x| x == "toml")) {
            burning(&files::read_to_string(&p)?, &mut out);
        }
        Ok(out)
    }
    pub(super) fn example_volumes(&self, scene: &str) -> Result<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        for f in SceneDesc::files(self, scene) {
            burning(&self.text(&f)?, &mut out);
        }
        Ok(out)
    }
    pub(super) fn thrown_models(&self) -> Result<BTreeSet<String>> {
        let all = self.effects()?.into_iter().flat_map(|d| d.emitter).map(|e| e.model);
        Ok(all.filter(|m| !m.is_empty()).collect())
    }
    pub(super) fn read_shaders(&self) -> Vec<ShaderFile> {
        let all = self.folder.shaders();
        let mats = if all.is_empty() { None } else { self.materials().ok() };
        match mats {
            Some(mats) => all.into_iter().map(|f| f.worn(&mats)).collect(),
            None => all,
        }
    }
    pub fn shelf_for(&self, mats: &[(String, MaterialDesc)]) -> Shelf {
        if mats.iter().any(|(_, m)| m.has_names()) { Shelf::load(&self.shaders()) } else { Shelf::default() }
    }
    pub(super) fn effect_sets(&self) -> Result<BTreeSet<String>> {
        let all: Vec<_> = self.effects()?.into_iter().flat_map(|d| d.emitter).collect();
        if all.iter().all(|e| e.shader.is_empty()) {
            return Ok(BTreeSet::new());
        }
        let shelf = Shelf::load(&self.shaders());
        Ok(all.iter().flat_map(|e| shelf.sets(&e.shader, &e.values)).cloned().collect())
    }
    pub(super) fn shader_sets(&self, scene: Option<&str>) -> Result<BTreeSet<String>> {
        let mut out = self.effect_sets()?;
        let shelf = Shelf::load(&self.shaders());
        let broken = shelf.sound().is_err();
        if !shelf.is_solid() && !broken {
            return Ok(out);
        }
        let all = scene.map_or_else(|| self.list("scenes", "toml"), |s| vec![s.to_string()]);
        let image = |s: &OwnShader| s.values.iter().any(|v| v.kind == OwnKind::Image);
        let wet = broken || shelf.shaders.iter().any(|s| s.does.water && image(s));
        for s in all {
            let d = if wet { self.scene(&s)? } else { SceneDesc::head(self, &s)? };
            let land = d.land.as_ref().filter(|_| wet).map(|n| self.land(n)).transpose()?;
            let waters = d.water.iter().chain(land.iter().flat_map(|l| l.waters.every()));
            out.extend(waters.flat_map(|w| shelf.sets(&w.shader, &w.values)).cloned());
            let steps = d.compute.iter().map(|c| (&c.shader, &c.values));
            let steps = steps.chain(d.screen.iter().map(|c| (&c.shader, &c.values)));
            out.extend(steps.flat_map(|(s, v)| shelf.sets(s, v)).cloned());
        }
        Ok(out)
    }
    fn effects(&self) -> Result<Vec<EffectDesc>> {
        self.list("effects", "toml").iter().map(|n| self.toml(&format!("effects/{n}.toml"))).collect()
    }
    pub fn burns(&self) -> bool {
        let word = |t: String| {
            let t = t.to_lowercase();
            t.contains("fire") || t.contains("flam") || t.contains("burning")
        };
        let own = files::walk(&self.game).into_iter().filter(|p| Workspace::is_source(&self.game, p));
        let mut all = own.chain(self.packs.dirs().flat_map(files::walk));
        !self.is_flat_game()
            && (!self.list("sims", "toml").is_empty()
                || all.any(|p| {
                    p.extension().is_some_and(|x| x == "toml" || x == "luau" || x == "talk")
                        && files::read_to_string(&p).is_ok_and(word)
                }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fire_of_the_engine_can_be_read() {
        let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fire.vol")).unwrap();
        let (h, all) = read(&b).unwrap();
        assert_eq!((h.size, h.frames, all.len()), ([56, 112, 56], 48, 33_718_272));
        let n = 8 + u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        let raw = [&b[..n], &all[..]].concat();
        assert_eq!(read(&raw).unwrap().1, all);
        assert!(h.fps == 24.0 && h.kind == VolKind::Smoke);
        assert!(read(&raw[..raw.len() - 9]).is_err() && read(&b[..60]).is_err() && read(b"RIFF....").is_err());
    }
    #[test]
    fn fires_name_their_own_volumes() {
        let t = "[fire]\nvolume = \"camp\"\n[[entity]]\nname = \"a\"\nfire = { volume = \"torch\" }\n[[volume]]\nfile = \"x\"";
        let mut out = BTreeSet::new();
        flames(&toml::from_str(t).unwrap(), &mut out);
        assert_eq!(out.into_iter().collect::<Vec<_>>(), ["camp", "torch"]);
    }
}
