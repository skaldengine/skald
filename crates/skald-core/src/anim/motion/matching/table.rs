//! Die Suchtabelle: alle Augenblicke einer Auswahl von Aufnahmen, ihre Merkmale auf gleiche Größenordnung gebracht.
//! Sie wird beim Aufbereiten gebaut und liegt neben den Modellen im Cache.
use super::{
    BODY, WIDTH,
    features::{Row, rows},
    search::{self, Bounds},
};
use crate::{
    anim::motion::{BoneClip, Libs},
    files,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{io::Read, sync::Arc};

/// `[match.<name>]` in `moves/`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct MatchDesc {
    /// Aufnahmen, `held/run*` nimmt alle, die so anfangen
    pub motions: Vec<String>,
    /// Alles noch einmal mit vertauschten Seiten
    #[serde(default)]
    pub mirror: bool,
    /// Wie wichtig die Haltung ist und wie wichtig der Weg
    #[serde(default = "one")]
    pub body: f32,
    #[serde(default = "one")]
    pub path: f32,
    /// Sekunden zwischen zwei Suchen und Dauer der Übergänge
    #[serde(default = "every")]
    pub every: f32,
    #[serde(default = "fade")]
    pub fade: f32,
    /// So weit darf das Tempo der Aufnahme an das der Figur angepasst werden
    #[serde(default = "rate")]
    pub rate: [f32; 2],
}
fn one() -> f32 {
    1.0
}
fn every() -> f32 {
    0.1
}
fn fade() -> f32 {
    0.3
}
fn rate() -> [f32; 2] {
    [0.85, 1.2]
}
/// Augenblick: Aufnahme und Zeitpunkt darin
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub clip: u32,
    pub frame: u32,
}
pub struct Table {
    pub desc: MatchDesc,
    pub clips: Vec<BoneClip>,
    /// Erste Zeile jeder Aufnahme
    pub first: Vec<usize>,
    pub at: Vec<Moment>,
    pub rows: Vec<Row>,
    small: Vec<Bounds>,
    large: Vec<Bounds>,
    pub mean: Row,
    pub scale: Row,
}
const VERSION: u32 = 1;
/// Gewichte: Füße, Tempo der Füße, Tempo der Hüfte, Weg, Blickrichtung
const WEIGHT: [(usize, usize, f32); 7] =
    [(0, 3, 0.75), (3, 6, 0.75), (6, 9, 1.0), (9, 12, 1.0), (12, 15, 1.0), (15, 21, 1.3), (21, 27, 1.5)];

/// So kurz vor dem Ende einer einmaligen Aufnahme lohnt es nicht mehr, dorthin zu springen. Sekunden
const TAIL: f32 = 0.45;

impl Table {
    pub fn load(libs: &Libs, file: &str, name: &str, desc: &MatchDesc) -> Result<Self> {
        let what = || format!("moves/{file}.toml, match '{name}'");
        let clips = Self::clips(libs, desc).with_context(what)?;
        let mut t = Self::empty(clips, desc.clone());
        let mut key = format!("{VERSION}-{:?}-{:?}-{}", desc.body.to_bits(), desc.path.to_bits(), t.at.len());
        for c in &t.clips {
            key += &format!("-{}:{:x}:{}", c.take.name, c.take.stamp(), c.mirror.is_some());
        }
        let out = libs.cooked.join(format!("{file}.{name}.skmm"));
        if t.read(&out, &key).is_err() {
            t.build();
            // Ohne Schreibrecht geht es auch so, dann wird beim nächsten Mal neu gerechnet
            t.write(&out, &key).unwrap_or_else(|e| log::debug!("{}: {e:#}", out.display()));
        }
        t.small = search::bounds(&t.rows, search::SMALL);
        t.large = search::bounds(&t.rows, search::LARGE);
        Ok(t)
    }
    pub fn from_clips(clips: Vec<BoneClip>, desc: MatchDesc) -> Self {
        let mut t = Self::empty(clips, desc);
        t.build();
        t.small = search::bounds(&t.rows, search::SMALL);
        t.large = search::bounds(&t.rows, search::LARGE);
        t
    }
    fn clips(libs: &Libs, d: &MatchDesc) -> Result<Vec<BoneClip>> {
        let mut clips = vec![];
        for m in &d.motions {
            for c in libs.all(m)? {
                ensure!(c.skel.len() == skald_asset::motion::Human::COUNT, "'{m}' is not a human motion");
                if d.mirror {
                    let mut b = c.clone();
                    b.mirror = Some(Arc::new(c.skel.mirror()));
                    clips.push(b);
                }
                clips.push(c);
            }
        }
        ensure!(!clips.is_empty(), "motions is empty");
        ensure!(d.rate[0] > 0.0 && d.rate[0] <= 1.0 && d.rate[1] >= 1.0, "rate needs [at most 1, at least 1]");
        Ok(clips)
    }
    fn empty(clips: Vec<BoneClip>, desc: MatchDesc) -> Self {
        let (mut first, mut at) = (vec![], vec![]);
        for (i, c) in clips.iter().enumerate() {
            first.push(at.len());
            at.extend((0..c.take.frames as u32).map(|frame| Moment { clip: i as u32, frame }));
        }
        let zero = [0.0; WIDTH];
        Self { desc, clips, first, at, rows: vec![], small: vec![], large: vec![], mean: zero, scale: zero }
    }
    fn build(&mut self) {
        use rayon::prelude::*;
        self.rows = self.clips.par_iter().map(rows).collect::<Vec<_>>().concat();
        let n = self.rows.len() as f32;
        for (a, b, w) in WEIGHT {
            // Eine Gruppe teilt sich die Streuung, sonst zählt seitwärts mehr als vorwärts
            let mut var = 0.0;
            for k in a..b {
                self.mean[k] = self.rows.iter().map(|r| r[k]).sum::<f32>() / n;
                var += self.rows.iter().map(|r| (r[k] - self.mean[k]).powi(2)).sum::<f32>() / n;
            }
            let w = w * if a < BODY { self.desc.body } else { self.desc.path };
            let s = w / (var / (b - a) as f32).sqrt().max(1e-3);
            (a..b).for_each(|k| self.scale[k] = s);
        }
        let (mean, scale) = (self.mean, self.scale);
        self.rows.par_iter_mut().for_each(|r| *r = normal(r, &mean, &scale));
    }
    pub fn normal(&self, r: &Row) -> Row {
        normal(r, &self.mean, &self.scale)
    }
    /// Darf man an diese Stelle springen?
    fn open(&self, i: usize) -> bool {
        let (m, c) = (self.at[i], &self.clips[self.at[i].clip as usize].take);
        let last = c.frames - 1;
        if c.looped { (m.frame as usize) < last } else { (m.frame as f32) < last as f32 - TAIL * c.rate }
    }
    /// Bester Augenblick für `q`, der besser ist als `best`. Nicht aus der Nähe von `not`, dort ist man schon
    pub fn search(&self, q: &Row, best: f32, not: Option<usize>) -> Option<(usize, f32)> {
        let near = |i: usize| not.is_some_and(|n| self.at[n].clip == self.at[i].clip && n.abs_diff(i) < 10);
        search::nearest(&self.rows, &self.small, &self.large, q, best, |i| self.open(i) && !near(i))
    }
    /// Zeile zur Zeit `t` einer Aufnahme
    pub fn row(&self, clip: usize, t: f32) -> usize {
        let c = &self.clips[clip].take;
        let t = if c.looped { t.rem_euclid(c.len()) } else { t.clamp(0.0, c.len()) };
        self.first[clip] + ((t * c.rate).round() as usize).min(c.frames - 1)
    }
    fn write(&self, f: &std::path::Path, key: &str) -> Result<()> {
        std::fs::create_dir_all(f.parent().context("no folder")?)?;
        let mut b = (key.len() as u32).to_le_bytes().to_vec();
        b.extend(key.as_bytes());
        b.extend(bytemuck::bytes_of(&self.mean));
        b.extend(bytemuck::bytes_of(&self.scale));
        b.extend(bytemuck::cast_slice(&self.rows));
        let tmp = f.with_extension("tmp");
        std::fs::write(&tmp, b)?;
        Ok(std::fs::rename(tmp, f)?)
    }
    fn read(&mut self, f: &std::path::Path, key: &str) -> Result<()> {
        ensure!(files::exists(f), "not built yet");
        let mut r = files::open(f)?;
        let mut n = [0; 4];
        r.read_exact(&mut n)?;
        ensure!(u32::from_le_bytes(n) as usize == key.len(), "outdated");
        let mut k = vec![0; key.len()];
        r.read_exact(&mut k)?;
        ensure!(k == key.as_bytes(), "outdated");
        r.read_exact(bytemuck::bytes_of_mut(&mut self.mean))?;
        r.read_exact(bytemuck::bytes_of_mut(&mut self.scale))?;
        let mut rows = vec![[0.0f32; WIDTH]; self.at.len()];
        r.read_exact(bytemuck::cast_slice_mut(&mut rows))?;
        self.rows = rows;
        Ok(())
    }
}
fn normal(r: &Row, mean: &Row, scale: &Row) -> Row {
    std::array::from_fn(|k| (r[k] - mean[k]) * scale[k])
}
