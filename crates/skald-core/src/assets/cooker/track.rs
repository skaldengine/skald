//! Das Modell einer Rennstrecke entsteht aus `tracks/<name>.toml`, nicht aus einer Rohdatei.
use super::{Cooker, stamp};
use crate::{assets::Height, files};
use anyhow::{Context, Result};
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_drive::{
    Surfaces,
    track::{Road, TrackDesc, line, mesh},
};
use skald_scene::cars::TRACK as PREFIX;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    sync::Arc,
};

/// Erhöhen, wenn dasselbe `.toml` ein anderes Netz ergibt
const MAKER: u32 = 6;

impl Cooker {
    /// Datei der Strecke, wenn `model` das Modell einer ist und sie lose vorliegt
    pub(super) fn track_file(&self, model: &str) -> Option<PathBuf> {
        let p = files::within(&self.game, &format!("tracks/{}.toml", model.strip_prefix(PREFIX)?)).ok()?;
        p.is_file().then_some(p)
    }
    pub(super) fn track_key(&self, track: &Path) -> String {
        let ground = self.track_desc(track).ok().and_then(|d| self.track_ground(&d));
        let all = [Some(self.game.join("surfaces.toml")), ground].into_iter().flatten().filter_map(|p| stamp(&p));
        format!("-t{MAKER}-{}{}", all.collect::<Vec<_>>().join("-"), self.open_key(track))
    }
    /// Text einer Strecke, die im Editor offen und noch nicht gespeichert ist
    fn open_text(&self, track: &Path) -> Option<Arc<str>> {
        self.unsaved.text(&format!("tracks/{}", track.file_name()?.to_str()?))
    }
    /// Kennung dieses Textes, leer, wenn gilt, was auf der Platte steht
    fn open_key(&self, track: &Path) -> String {
        let of = |t: Arc<str>| {
            let mut h = DefaultHasher::new();
            t.hash(&mut h);
            format!("-{:x}", h.finish())
        };
        self.open_text(track).map(of).unwrap_or_default()
    }
    /// Dasselbe für ein Modell, das keine Strecke sein muss
    pub(in crate::assets) fn open_model(&self, model: &str) -> String {
        self.track_file(model).map(|f| self.open_key(&f)).unwrap_or_default()
    }
    fn track_desc(&self, file: &Path) -> Result<TrackDesc> {
        let own = || files::read_to_string(file);
        let text = self.open_text(file).map_or_else(own, |t| Ok(t.to_string()))?;
        TrackDesc::parse(&text).with_context(|| file.display().to_string())
    }
    /// Höhenkarte, auf der die Strecke liegt: ihre eigene oder die des Spiels
    fn track_ground(&self, d: &TrackDesc) -> Option<PathBuf> {
        let own = d.height.clone().or_else(|| {
            let game: toml::Table = files::read_to_string(self.game.join("game.toml")).ok()?.parse().ok()?;
            Some(game.get("height")?.as_str()?.to_string())
        });
        Some(self.raw_or_cooked(own.as_deref().unwrap_or("terrain.hgt"))).filter(|p| files::exists(p))
    }
    pub(crate) fn track_ground_key(&self, d: &TrackDesc) -> String {
        let key = |p: PathBuf| format!("{} {}", p.display(), stamp(&p).unwrap_or_default());
        self.track_ground(d).map(key).unwrap_or_default()
    }
    /// Verlauf und Boden einer Strecke. Netz und Physik rechnen beide hiermit
    pub(crate) fn road(&self, d: &TrackDesc, all: &Surfaces) -> Result<(Road, Option<Height>)> {
        let h = self.track_ground(d).map(|p| Height::load(&p)).transpose()?;
        let road = Road::new(d, all, &|x, z| h.as_ref().map_or(0.0, |h| h.at(x, z)))?;
        Ok((road, h))
    }
    pub(super) fn raw_track(&self, file: &Path) -> Result<RawMesh> {
        let d = self.track_desc(file)?;
        let own = files::read_to_string(self.game.join("surfaces.toml")).unwrap_or_default();
        let all = Surfaces::parse(&own).context("surfaces.toml")?;
        let (road, h) = self.road(&d, &all).with_context(|| file.display().to_string())?;
        let best = line::best(&road, 1.25);
        let mut out = RawMesh::default();
        for p in mesh::build(&road, &best, &|x, z| h.as_ref().map_or(0.0, |h| h.at(x, z))) {
            // Streifen heißen wie ihr Belag
            let slot = match p.slot.strip_prefix("surface:").and_then(|n| n.parse().ok()) {
                Some(n) => all.name(n).to_string(),
                None => p.slot.clone(),
            };
            let name = d.materials.get(&slot).cloned().unwrap_or_else(|| format!("{PREFIX}{slot}"));
            let m = out.materials.iter().position(|m| *m == name).unwrap_or_else(|| {
                out.materials.push(name);
                out.materials.len() - 1
            });
            // Bei `special = "terrain"` ist Grün der Anteil der Erde
            let verge = slot == "verge";
            let first = out.vertices.len() as u32;
            let mix = |i: usize| (p.mix[i].clamp(0.0, 1.0) * 255.0).round() as u8;
            out.vertices.extend((0..p.pos.len()).map(|i| Vertex {
                pos: p.pos[i].into(),
                normal: pack_normal(p.normal[i]),
                tangent: 0,
                uv: p.uv[i].into(),
                color: if verge { [255, mix(i), 128, 0] } else { [255, 255, 128, mix(i)] },
            }));
            out.indices.extend(p.index.iter().map(|i| i + first));
            out.tri_material.extend(std::iter::repeat_n(m as u32, p.index.len() / 3));
        }
        Ok(out)
    }
}
