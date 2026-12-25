//! Gerechnetes Feuer und Rauch als Bilderfolgen von Volumen: `fire.vol` der Engine und `volumes/` eines Spiels.
use super::Assets;
use crate::{
    effects::EffectDesc,
    files::{self, Workspace},
    scene::SceneDesc,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_asset::thin_volume;
use skald_render::{MaterialDesc, On, OwnKind, OwnShader, Renderer, ShaderFile, Shelf, VolumeTex};
use std::{borrow::Cow, collections::BTreeSet};

/// Kopf einer Datei, als JSON
#[derive(Deserialize)]
struct VolHead {
    size: [u32; 3],
    frames: u32,
    /// Kasten in Metern
    min: [f32; 3],
    max: [f32; 3],
    /// Bilder je Sekunde
    #[serde(default = "film")]
    fps: f32,
    /// So schnell steigt das Heiße im Mittel, in m/s: Damit wandert es zwischen zwei Bildern weiter
    #[serde(default)]
    rise: f32,
    /// `smoke`: Hitze und Ruß. `gas`: brennbares Gas (Wurzel davon) und Hitze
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
    /// Größe eines der Volumen: je Punkt Hitze und Ruß
    fn bytes(&self) -> usize {
        self.size.iter().map(|n| *n as usize).product::<usize>() * 2
    }
}
/// Kopf und Volumen. Die Volumen dürfen mit zstd gepackt sein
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
/// Eine ganze Folge auf die Karte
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

/// Jedes `fire.volume` in einer Datei, wie tief es auch steht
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
            // Ein fertiges Spiel ohne Feuer hat die Datei mit Absicht nicht
            Err(_) if self.burns() => {
                log::warn!("The game has a fire, but fire.vol is missing: only its light is there. Unpack Skald again.")
            }
            Err(_) => {}
        }
        Ok(())
    }
    /// Volumen, die ein Effekt oder ein Feuer des Spiels nennt. Einmal geladen bleiben sie
    pub(super) fn upload_volumes(&self, r: &mut Renderer) -> Result<()> {
        for n in self.volumes()? {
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
    /// Namen aller Volumen aus `effects/` und die der Feuer in Szenen und Bausteinen
    pub fn volumes(&self) -> Result<BTreeSet<String>> {
        let mut out: BTreeSet<_> = self.effects()?.into_iter().flat_map(|d| d.volume).map(|v| v.file).collect();
        for p in files::walk(&self.game).into_iter().filter(|p| Workspace::is_source(&self.game, p)) {
            let text = if p.extension().is_some_and(|x| x == "toml") { files::read_to_string(&p)? } else { continue };
            if text.contains("fire") && text.contains("volume") {
                flames(&toml::from_str(&text).unwrap_or_default(), &mut out);
            }
        }
        Ok(out)
    }
    /// Modelle, die Effekte des Spiels werfen
    pub(super) fn thrown_models(&self) -> Result<BTreeSet<String>> {
        let all = self.effects()?.into_iter().flat_map(|d| d.emitter).map(|e| e.model);
        Ok(all.filter(|m| !m.is_empty()).collect())
    }
    /// Eigene Shader des Spiels und seiner Pakete, und worauf seine Materialien sie benutzen
    pub fn shaders(&self) -> Vec<ShaderFile> {
        let mut all = self.folder.shaders();
        // Kaputte Materialien meldet, wer sie braucht
        if !all.is_empty()
            && let Ok(mats) = self.materials()
        {
            all.iter_mut().for_each(|f| f.on = On::of(&f.name, &mats));
        }
        all
    }
    /// Die Shader, mit denen [`MaterialDesc::every_set`] Textursätze von Bildern der Schritte unterscheidet. Nennt kein
    /// Material etwas beim Namen, wird nichts gelesen
    pub fn shelf_for(&self, mats: &[(String, MaterialDesc)]) -> Shelf {
        if mats.iter().any(|(_, m)| m.has_names()) { Shelf::load(&self.shaders()) } else { Shelf::default() }
    }
    /// Textursätze, die Shader des Spiels an Teilchen benutzen
    pub(super) fn effect_sets(&self) -> Result<BTreeSet<String>> {
        let all: Vec<_> = self.effects()?.into_iter().flat_map(|d| d.emitter).collect();
        if all.iter().all(|e| e.shader.is_empty()) {
            return Ok(BTreeSet::new());
        }
        let shelf = Shelf::load(&self.shaders());
        Ok(all.iter().flat_map(|e| shelf.sets(&e.shader, &e.values)).cloned().collect())
    }
    /// Dazu die, die Schritte dieser Szene benutzen, ohne Namen die aller Szenen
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
            // Gewässer stehen auch in anderen Dateien der Szene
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
    /// Kann in diesem Spiel etwas mit der Flamme der Engine brennen? Lieber einmal zu oft ja: Es reicht ein Wort mit
    /// `fire`, `flam` oder `burning` in einer Szene, einem Effekt oder einem Skript, oder eine Stadt, in der Häuser brennen können.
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
        // Ungepackt geht dieselbe Datei auch, abgeschnitten nicht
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
