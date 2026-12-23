//! Zwei Figuren tun etwas zusammen: packen, niederstrecken, aufsitzen, die Hand geben. Beschrieben in `pairs/`.
mod desc;
mod run;

use super::World;
use crate::{
    anim::{Clip, motion::Warp},
    assets::Assets,
};
use anyhow::{Context, Result, bail, ensure};
pub use desc::PairDesc;
use desc::{Lead, Moment};
use skald_asset::motion::Spot;
use std::{collections::BTreeMap, sync::Arc};

/// Alle Paare des Spiels und die gerade laufenden
#[derive(Default)]
pub struct Pairs {
    all: BTreeMap<String, Arc<PairDesc>>,
    pub(super) now: Vec<Pair>,
}
/// Wie ein Paar läuft
#[derive(Clone, Copy, Debug)]
pub struct PairHow {
    pub speed: f32,
    pub fade: f32,
    /// Am Ende bleibt die letzte Haltung von a, von b
    pub hold: [bool; 2],
}
#[derive(Clone)]
struct Side {
    id: u32,
    clip: Option<Arc<Clip>>,
    /// Zeit in der Animation, zuletzt gesehen
    t: f32,
    over: bool,
    /// Beginnt, wenn a so weit ist
    waits: Option<f32>,
    /// Hier in ihrer eigenen Animation stehen beide richtig
    meet: f32,
}
#[derive(Clone)]
pub(super) struct Pair {
    name: String,
    desc: Arc<PairDesc>,
    /// a und b
    side: [Side; 2],
    how: PairHow,
    met: bool,
    /// Platz von b, gesehen von a, in diesem Augenblick. Meter
    rel: Spot,
    /// Je Griff: von, bis und ob er gerade gilt
    grab: Vec<(f32, f32, bool)>,
}

impl Pairs {
    pub fn load(a: &Assets) -> Result<Self> {
        let mut all = BTreeMap::new();
        for n in a.list("pairs", "toml") {
            let file = format!("pairs/{n}.toml");
            for (name, d) in a.toml::<BTreeMap<String, PairDesc>>(&file)? {
                d.check().with_context(|| format!("{file}, [{name}]"))?;
                ensure!(all.insert(name.clone(), Arc::new(d)).is_none(), "{file}: there are two pairs called '{name}'");
            }
        }
        Ok(Self { all, now: vec![] })
    }
    /// Neu gelesene Beschreibungen. Was läuft, läuft wie begonnen zu Ende
    pub fn renew(&mut self, new: Self) {
        self.all = new.all;
    }
}
fn moment(m: &Moment, c: &Clip) -> Result<f32> {
    match m {
        Moment::At(t) => Ok(t.clamp(0.0, c.len)),
        Moment::Mark(n) => {
            let e = c.events.iter().find(|e| e.name == *n);
            Ok(e.with_context(|| format!("the clip '{}' has no event '{n}'", c.name))?.t)
        }
    }
}
/// Weg der Animation in Metern der Welt
fn travel(c: Option<&Arc<Clip>>, from: f32, to: f32, scale: f32) -> Spot {
    let s = c.map_or_else(Spot::default, |c| c.travel(from, to));
    Spot { pos: (s.pos * scale).with_y(0.0), ..s }
}
/// Dieselbe Stelle anders herum: wo a steht, gesehen von b
fn back(s: Spot) -> Spot {
    s.to(Spot::default())
}

impl World {
    /// Platz einer Figur und wie viele Meter ein Meter ihrer Animation ist
    fn spot_of(&self, id: u32) -> Option<(Spot, f32)> {
        let e = self.get(id)?;
        let c = e.char.as_ref()?;
        let at = Spot { pos: e.pos, yaw: c.yaw.to_radians() };
        Some((at, c.anim.rig.unit() * e.scale.x * c.root_scale))
    }
    /// Zwei Figuren zusammen beginnen lassen. `None`: Sie stehen zu weit auseinander
    pub fn pair(&mut self, name: &str, a: u32, b: u32, how: PairHow) -> Result<Option<f32>> {
        let d = self.pairs.all.get(name).cloned().with_context(|| {
            format!("there is no pair '{name}' in pairs/. Available: {:?}", self.pairs.all.keys().collect::<Vec<_>>())
        })?;
        ensure!(a != b, "world:pair needs two different characters");
        let ca = self.clip(a, &d.a)?;
        let cb = d.b.as_ref().map(|n| self.clip(b, n)).transpose()?;
        let (Some((sa, ua)), Some((sb, ub))) = (self.spot_of(a), self.spot_of(b)) else {
            bail!("world:pair needs two characters");
        };
        let meet = moment(&d.meet, &ca)?;
        let after = d.after.as_ref().map_or(Ok(0.0), |m| moment(m, &ca))?;
        let meets = [meet, (meet - after).max(0.0)];
        let mut grab = vec![];
        for g in &d.hold {
            let (who, other) = if g.who.is_a() { (a, b) } else { (b, a) };
            ensure!(self.bone(other, &g.on).is_some(), "pair '{name}': there is no bone '{}' to hold on to", g.on);
            ensure!(self.spot_of(who).is_some());
            let from = g.from.as_ref().map_or(Ok(meet), |m| moment(m, &ca))?;
            grab.push((from, g.to.as_ref().map_or(Ok(ca.len), |m| moment(m, &ca))?, false));
        }
        let rel = Spot { pos: d.at * ua / self.root_scale(a), yaw: d.yaw.to_radians() };
        // Wo jede von selbst ankäme und wo sie ankommen soll
        let own = [sa.then(travel(Some(&ca), 0.0, meet, ua)), sb.then(travel(cb.as_ref(), 0.0, meets[1], ub))];
        let goal = goals(d.lead, own, rel);
        let far: f32 = own.iter().zip(&goal).map(|(o, g)| (g.pos - o.pos).with_y(0.0).length()).sum();
        if far > d.most * ua.max(ub) {
            return Ok(None);
        }
        self.unpair(a);
        self.unpair(b);
        let clips = [Some(ca), cb];
        for (k, id) in [a, b].into_iter().enumerate() {
            let partner = [b, a][k];
            let c = self.get_mut(id).unwrap().char.as_mut().unwrap();
            c.pair = partner;
            let Some(clip) = clips[k].as_ref().filter(|_| k == 0 || after <= 0.0) else { continue };
            c.anim.play(clip.clone(), how.fade, how.speed, 0.0, how.hold[k]);
            let g = goal[k];
            c.anim.warp = Some(Warp {
                to: g.pos,
                yaw: Some(g.yaw),
                from: 0.0,
                until: meets[k].max(0.05),
                most: far + 1.0,
                paid: glam::Vec3::ZERO,
            });
        }
        let secs = self.get(a).and_then(|e| e.char.as_ref()?.anim.left()).unwrap_or(0.0);
        let [ca, cb] = clips;
        let side = |id, clip: Option<_>, meet, waits| Side { id, over: clip.is_none(), clip, t: 0.0, waits, meet };
        let waits = (after > 0.0 && cb.is_some()).then_some(after);
        let side = [side(a, ca, meets[0], None), side(b, cb, meets[1], waits)];
        self.pairs.now.push(Pair { name: name.into(), desc: d, side, how, met: false, rel, grab });
        Ok(Some(secs))
    }
    fn bone(&self, id: u32, n: &str) -> Option<usize> {
        self.get(id)?.char.as_ref()?.anim.rig.bone(n)
    }
    fn root_scale(&self, id: u32) -> f32 {
        self.get(id).and_then(|e| e.char.as_ref()).map_or(1.0, |c| c.root_scale.max(0.01))
    }
}
/// Wo a und b beim Treffen stehen sollen. `own`: wo ihre Animationen sie allein hinbrächten
fn goals(lead: Lead, own: [Spot; 2], rel: Spot) -> [Spot; 2] {
    let by_b = own[1].then(back(rel));
    let a = match lead {
        Lead::A => own[0],
        Lead::B => by_b,
        Lead::Both => {
            let turn = crate::anim::motion::wrap_rad(by_b.yaw - own[0].yaw);
            Spot { pos: own[0].pos.lerp(by_b.pos, 0.5), yaw: own[0].yaw + turn * 0.5 }
        }
    };
    [a, if lead == Lead::B { own[1] } else { a.then(rel) }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn everybody_meets_as_described() {
        let own = [Spot { pos: Vec3::new(1.0, 0.0, 2.0), yaw: 0.4 }, Spot { pos: Vec3::new(-0.5, 0.0, 0.3), yaw: 2.8 }];
        let rel = Spot { pos: Vec3::new(0.1, 0.0, -1.3), yaw: 3.0 };
        for lead in [Lead::A, Lead::B, Lead::Both] {
            let [a, b] = goals(lead, own, rel);
            let seen = a.to(b);
            assert!(seen.pos.distance(rel.pos) < 1e-5, "{lead:?}: {seen:?}");
            assert!(crate::anim::motion::wrap_rad(seen.yaw - rel.yaw).abs() < 1e-5);
        }
        assert!(goals(Lead::B, own, rel)[1] == own[1] && goals(Lead::A, own, rel)[0] == own[0]);
    }
}
