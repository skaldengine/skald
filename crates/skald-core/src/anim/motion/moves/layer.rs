//! Ebenen, die über jedem Zustand liegen: Aufnahmen, Animationen oder Mischräume für einen Teil des Körpers.
use super::{
    blend::{Blend, Space},
    desc::LayerDesc,
    round::Round,
    when::{Facts, Names, Num, When},
};
use crate::anim::{
    ClipSet,
    motion::{BoneClip, Drive, Libs, Mask, PoseSource},
};
use anyhow::{Context, Result, ensure};
use skald_asset::motion::{BonePose, Human as H, Skeleton};
use std::{collections::BTreeMap, sync::Arc};

enum What {
    Clip(BoneClip, bool, Round),
    Blend(Arc<Space>),
}
pub struct Layer {
    pub name: String,
    what: What,
    mask: Mask,
    add: bool,
    pub weight: Num,
    pub when: Option<When>,
    fade: f32,
    step: bool,
}
/// Eigener Körperteil aus `[mask]`: Anteil je Knochen
pub fn mask(name: &str, own: &BTreeMap<String, BTreeMap<String, f32>>) -> Result<Mask> {
    let Some(m) = own.get(name) else {
        return Mask::named(name).with_context(|| format!("[mask] in this file has {:?}", own.keys()));
    };
    let bones = Skeleton::human().names;
    let mut out = Mask([0.0; H::COUNT]);
    for (b, w) in m {
        let i = bones.iter().position(|n| n == b);
        let i = i.with_context(|| format!("mask '{name}': there is no bone '{b}'. Available: {}", bones.join(", ")))?;
        ensure!((0.0..=1.0).contains(w), "mask '{name}': '{b}' has to be between 0 and 1");
        out.0[i] = *w;
    }
    Ok(out)
}
impl Layer {
    pub fn load(
        name: &str,
        d: LayerDesc,
        libs: &Libs,
        clips: &ClipSet,
        masks: &BTreeMap<String, BTreeMap<String, f32>>,
        own: &Names,
    ) -> Result<Self> {
        let count = d.motion.is_some() as u8 + d.clip.is_some() as u8 + d.blend.is_some() as u8;
        ensure!(count == 1, "needs exactly one of motion, clip, blend");
        let first = |c: &mut BoneClip| {
            let mut p = BonePose::default();
            c.sample(0.0, &mut p);
            c.base = Some(Arc::new(p));
        };
        let mut part = mask(&d.mask, masks)?;
        let what = if let Some(b) = &d.blend {
            What::Blend(Arc::new(Space::load(libs, b, own, d.add)?))
        } else {
            let (mut c, looped) = if let Some(m) = &d.motion {
                let c = libs.clip(m)?;
                let looped = c.take.looped;
                (c, looped)
            } else {
                let n = d.clip.as_deref().unwrap_or("");
                let c = clips.0.get(n);
                let c = c.with_context(|| format!("there is no animation '{n}' in {:?}", clips.0.keys()))?;
                let b = c.baked()?;
                if part.is_full() {
                    part = b.mask.clone();
                }
                (b, c.looped)
            };
            if d.add && c.base.is_none() {
                first(&mut c);
            }
            let r = Round::of(&c);
            What::Clip(c, looped, r)
        };
        let when = d.when.as_ref().map(|w| When::parse(w, own)).transpose()?;
        let weight = Num::new(&d.weight, own)?;
        ensure!(d.fade >= 0.0, "fade must not be negative");
        Ok(Self { name: name.into(), what, mask: part, add: d.add, weight, when, fade: d.fade, step: d.step })
    }
}
/// Eine Ebene an einer Figur
#[derive(Clone, Default)]
pub struct Live {
    /// Ein- und Ausblenden durch `when`
    on: f32,
    t: f32,
    blend: Option<Blend>,
    /// So stark ist sie in diesem Bild zu sehen
    pub w: f32,
}
impl Live {
    pub fn step(&mut self, l: &Layer, d: &Drive, f: &Facts, phase: Option<f32>, first: bool) {
        let goal = if l.when.as_ref().is_none_or(|w| w.holds(f)) { 1.0 } else { 0.0 };
        let by = if first || l.fade <= 0.0 { 1.0 } else { d.dt / l.fade };
        self.on += (goal - self.on).clamp(-by, by);
        self.w = self.on * l.weight.get(f).clamp(0.0, 1.0);
        if self.w <= 0.0 {
            (self.t, self.blend) = (0.0, None);
            return;
        }
        match &l.what {
            What::Clip(c, looped, r) => {
                let len = c.len().max(1e-3);
                self.t = match phase.filter(|_| l.step) {
                    Some(p) => r.time(p).rem_euclid(len),
                    None if *looped => (self.t + d.dt).rem_euclid(len),
                    None => (self.t + d.dt).min(len),
                };
            }
            What::Blend(s) => {
                let b = self.blend.get_or_insert_with(|| Blend::new(s.clone()));
                b.aim(f);
                b.step(d);
                if let Some(p) = phase.filter(|_| l.step) {
                    b.set_phase(p);
                }
            }
        }
    }
    /// Auf `out` legen. `spare`: Platz zum Rechnen
    pub fn lay(&self, l: &Layer, out: &mut BonePose, spare: &mut BonePose, parent: &[i32]) {
        if self.w <= 0.0 {
            return;
        }
        match (&l.what, &self.blend) {
            (What::Clip(c, ..), _) => c.sample(self.t, spare),
            (_, Some(b)) => b.pose(spare),
            _ => return,
        }
        let w = self.w * self.w * (3.0 - 2.0 * self.w);
        if l.add {
            out.add(spare, w, Some(&l.mask.0[..]));
        } else {
            l.mask.lay(out, spare, w, parent);
        }
    }
}
