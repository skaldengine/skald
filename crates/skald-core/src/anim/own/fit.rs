//! Welcher Knochen der Figur welchem einer Aufnahme folgt. Gleiche Namen gehören zusammen. Größe und Blickrichtung
//! dürfen sich unterscheiden, denn eine Datei wird beim Einlesen gedreht und manchmal in Zentimetern gebaut.
use super::Place;
use crate::anim::{
    motion::{BoneClip, RigMap},
    rig::Rig,
};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Skeleton};
use std::{f32::consts::FRAC_PI_2, sync::Arc};

/// Was ein Knochen der Figur in einer Aufnahme tut
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    /// Folgt diesem Knochen des Skeletts
    Bone(usize),
    /// Liegt über dem obersten Knochen, den es gibt, und ruht
    Rest,
    /// Kommt nicht vor: bleibt, wie er gerechnet ist
    Free,
}
/// Zwischenspeicher, damit kein Bild Speicher anfordert
#[derive(Clone, Default)]
pub struct Buf {
    pose: BonePose,
    places: Vec<Place>,
    /// Knochen der Figur, von ihr aus gesehen, bei Größe 1
    pub fig: Vec<Place>,
}
#[derive(Debug)]
pub struct Fit {
    pub skel: Arc<Skeleton>,
    of: Vec<Of>,
    /// Dreht das Skelett dorthin, wohin die Figur schaut
    turn: Quat,
    /// Meter der Figur je Meter der Aufnahme
    pub size: f32,
    /// Oberster Knochen, den beide haben, und wo er in Ruhe ist. Nur er wandert, alle anderen drehen sich
    top: usize,
    home: Vec3,
}
impl Fit {
    pub fn new(rig: &Rig, skel: &Arc<Skeleton>) -> Result<Self> {
        let n = skel.len();
        let bone = RigMap::by_name(rig, skel.clone()).bone;
        let hits = bone.iter().flatten().count();
        let missing: Vec<&str> =
            skel.names.iter().zip(&bone).filter(|b| b.1.is_none()).map(|b| b.0.as_str()).take(6).collect();
        ensure!(
            hits > 0 && hits * 2 >= n.min(rig.names.len()),
            "the motion is for another skeleton, the model has only {hits} of its {n} bones. Missing are {missing:?} …"
        );
        let rest = skel.rest();
        // Strecken von Knochen zu Knochen, in der Aufnahme und in der Figur
        let mut pairs = vec![];
        for (i, b) in bone.iter().enumerate() {
            let mut up = skel.parent[i];
            while up >= 0 && bone[up as usize].is_none() {
                up = skel.parent[up as usize];
            }
            if let (Some(b), true) = (b, up >= 0)
                && let Some(p) = bone[up as usize]
            {
                pairs.push((rest[i] - rest[up as usize], rig.bind[*b] - rig.bind[p]));
            }
        }
        let (turn, size) = align(&pairs).context(
            "the bones of the motion have the names of those in the model, but stand elsewhere. Import both from the \
             same file",
        )?;
        let top = top(skel, &bone);
        let mut of = vec![Of::Free; rig.names.len()];
        bone.iter().enumerate().for_each(|(i, b)| {
            if let Some(b) = b {
                of[*b] = Of::Bone(i);
            }
        });
        let mut up = bone[top].map_or(-1, |b| rig.parent[b]);
        while up >= 0 {
            if of[up as usize] == Of::Free {
                of[up as usize] = Of::Rest;
            }
            up = rig.parent[up as usize];
        }
        // Haare wehen von selbst
        rig.beast.iter().flat_map(|p| p.hair.iter().flatten()).for_each(|b| of[*b] = Of::Free);
        Ok(Self { skel: skel.clone(), of, turn, size, top, home: rest[top] })
    }
    /// Führt die Aufnahme diesen Knochen?
    pub fn leads(&self, b: usize) -> bool {
        self.of[b] != Of::Free
    }
    /// Die Haltung zur Zeit `t` nach `buf.fig`
    pub fn figure(&self, rig: &Rig, c: &BoneClip, t: f32, buf: &mut Buf) {
        c.sample(t, &mut buf.pose);
        self.skel.places(&buf.pose, &mut buf.places);
        let back = self.turn.inverse();
        buf.fig.clear();
        for (b, of) in self.of.iter().enumerate() {
            let (up, hold) = match rig.parent[b] {
                p if p < 0 => ((Quat::IDENTITY, Vec3::ZERO), Vec3::ZERO),
                p => (buf.fig[p as usize], rig.bind[p as usize]),
            };
            let q = match *of {
                Of::Bone(i) => (self.turn * buf.places[i].0 * back).normalize(),
                Of::Rest => Quat::IDENTITY,
                Of::Free => up.0,
            };
            let at = if *of == Of::Bone(self.top) {
                rig.bind[b] + self.turn * (buf.places[self.top].1 - self.home) * self.size
            } else {
                up.1 + up.0 * (rig.bind[b] - hold)
            };
            buf.fig.push((q, at));
        }
    }
    /// Weg in Metern der Figur
    pub fn way(&self, v: Vec3) -> Vec3 {
        self.turn * v * self.size
    }
}
/// Oberster gemeinsamer Knochen in dem Baum, in dem die meisten liegen. Manche Dateien haben daneben noch Hilfsknochen
fn top(skel: &Skeleton, bone: &[Option<usize>]) -> usize {
    let mut root = vec![0; skel.len()];
    let mut count = vec![0; skel.len()];
    for i in 0..skel.len() {
        root[i] = if skel.parent[i] < 0 { i } else { root[skel.parent[i] as usize] };
        count[root[i]] += bone[i].is_some() as usize;
    }
    let most = count.iter().max().copied().unwrap_or(0);
    let big = count.iter().position(|c| *c == most).unwrap_or(0);
    (0..skel.len()).find(|i| root[*i] == big && bone[*i].is_some()).unwrap_or(0)
}
/// Drehung und Größe, mit denen die ersten Strecken auf den zweiten liegen. `None`: Sie passen nicht zusammen
fn align(pairs: &[(Vec3, Vec3)]) -> Option<(Quat, f32)> {
    let (a, b) = pairs.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0.length(), s.1 + p.1.length()));
    if a < 1e-6 || b < 1e-6 {
        return Some((Quat::IDENTITY, 1.0));
    }
    let mut best = (f32::MIN, Quat::IDENTITY);
    // Fast immer genügt eine Drehung um die Senkrechte, nur manche Datei liegt auf der Seite
    for tip in [0.0, -FRAC_PI_2, FRAC_PI_2] {
        let tip = Quat::from_rotation_x(tip);
        let (mut c, mut s, mut y) = (0.0, 0.0, 0.0);
        for (from, to) in pairs {
            let p = tip * *from;
            c += to.x * p.x + to.z * p.z;
            s += to.x * p.z - to.z * p.x;
            y += to.y * p.y;
        }
        let good = c.hypot(s) + y;
        if good > best.0 + 1e-3 * a * b {
            let yaw = s.atan2(c);
            best = (good, if yaw.abs() < 2e-3 { tip } else { Quat::from_rotation_y(yaw) * tip });
        }
    }
    let size = b / a;
    let off: f32 = pairs.iter().map(|(from, to)| (*to - best.1 * *from * size).length()).sum();
    (off < 0.5 * b).then_some((best.1, size))
}
