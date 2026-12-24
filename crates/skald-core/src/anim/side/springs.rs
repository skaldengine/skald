//! `[spring.<name>]`: welche Knochen nachfedern, woran sie hängen und wo der Körper im Weg ist. Gerechnet wird in
//! `skald_body::spring`.
use super::twist::above;
use crate::anim::{
    animator::{Animator, Frame},
    cloth::body,
    math::smooth,
    rig::Rig,
};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use skald_body::{
    cloth::Cone,
    spring::{Around, Link, SpringDesc},
};
use std::collections::BTreeMap;

/// Ab hier federt es weniger, und ab hier hängt es starr am Körper, siehe `Input::coarse`. Das sind 26 und 36 m
const FAR: [f32; 2] = [0.5, 0.86];

/// Knochen eines Eintrags
#[derive(Clone, Debug)]
pub(in crate::anim) struct Springs {
    pub name: String,
    bones: Vec<usize>,
    links: Vec<Link>,
}
/// Passt `name` zu einem Muster mit `*`?
pub(in crate::anim) fn like(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let Some(mut rest) = name.strip_prefix(parts.next().unwrap_or("")) else { return false };
    let Some(last) = parts.next_back() else { return rest.is_empty() };
    for p in parts {
        let Some(i) = rest.find(p) else { return false };
        rest = &rest[i + p.len()..];
    }
    rest.ends_with(last)
}
/// Rumpf, Arme, Beine und Kopf. Nur Menschen haben hier einen Körper
fn shape(r: &Rig, at: impl Fn(usize) -> (Quat, Vec3), u: f32) -> Vec<Cone> {
    if !r.human() {
        return vec![];
    }
    let (q, p) = at(r.spine[4]);
    let head = Cone::new(p + q * Vec3::Y * 0.05 * u, p + q * Vec3::new(0.0, 0.1, -0.02) * u, 0.085 * u, 0.095 * u);
    body(r, at, u).into_iter().chain([head]).collect()
}
impl Rig {
    /// Nachfedernde Knochen heraussuchen
    pub fn spring(&mut self, desc: &BTreeMap<String, SpringDesc>) -> Result<()> {
        let mut taken: BTreeMap<usize, &String> = BTreeMap::new();
        let skin = shape(self, |b| (Quat::IDENTITY, self.bind[b]), self.unit());
        let mut all = vec![];
        for (name, d) in desc {
            let hit = |b: usize| d.bones.iter().any(|p| like(p, &self.names[b]));
            for p in &d.bones {
                ensure!(
                    self.names.iter().any(|n| like(p, n)),
                    "spring.{name}: no bone is called '{p}'. Free bones: {}",
                    self.free_bones()
                );
            }
            ensure!(!d.bones.is_empty(), "spring.{name}: bones is missing. Free bones: {}", self.free_bones());
            let bones: Vec<usize> = (0..self.bind.len()).filter(|b| hit(*b) || above(self, *b).any(&hit)).collect();
            for b in &bones {
                ensure!(
                    self.loose.binary_search(b).is_ok(),
                    "spring.{name}: the bone '{}' already belongs to the body, its hair or its cloth. Free bones: {}",
                    self.names[*b],
                    self.free_bones()
                );
                if let Some(other) = taken.insert(*b, name) {
                    anyhow::bail!("spring.{name}: the bone '{}' is already in spring.{other}", self.names[*b]);
                }
            }
            let links = bones.iter().map(|b| self.link(*b, &bones, &skin, d)).collect();
            all.push(Springs { name: name.clone(), bones, links });
        }
        self.springs = all;
        Ok(())
    }
    fn free_bones(&self) -> String {
        let n: Vec<&str> = self.loose.iter().map(|b| self.names[*b].as_str()).collect();
        if n.is_empty() { "none".into() } else { n.join(", ") }
    }
    fn link(&self, b: usize, bones: &[usize], skin: &[Cone], d: &SpringDesc) -> Link {
        let up = usize::try_from(self.parent[b]).ok();
        let off = self.bind[b] - up.map_or(Vec3::ZERO, |p| self.bind[p]);
        let next = bones.iter().find(|n| self.parent[**n] == b as i32).map(|n| self.bind[*n] - self.bind[b]);
        let up = up.and_then(|p| bones.binary_search(&p).ok());
        // Das letzte Glied ist so lang wie das davor, ein einzelnes hängt eine Handbreit herab
        let last = if up.is_some() { off } else { Vec3::NEG_Y * 0.12 * self.unit() };
        let tip = next.filter(|d| d.length() > 1e-3).unwrap_or(last);
        let tip = if tip.length() > 1e-3 { tip } else { Vec3::NEG_Y * 0.05 * self.unit() };
        let end = self.bind[b] + tip;
        let deep = |c: &Cone| c.gap(end) < d.thick * self.unit();
        let inside = skin.iter().enumerate().filter(|c| deep(c.1)).fold(0, |m, (i, _)| m | 1 << i);
        Link { up, off, tip, inside }
    }
}
impl Animator {
    /// `[spring.<name>]` aus der Datei der Figur, ein Eintrag je Gruppe
    pub fn hang(&mut self, desc: &BTreeMap<String, SpringDesc>) {
        self.side.springs.resize_with(self.rig.springs.len(), Default::default);
        for (s, d) in self.rig.springs.iter().zip(&mut self.side.springs) {
            d.0 = desc.get(&s.name).cloned().unwrap_or_default();
        }
    }
    /// Nach einem Ortswechsel hängt alles wieder in Ruhe
    pub(in crate::anim) fn still(&mut self) {
        self.side.springs.iter_mut().for_each(|s| s.1.reset());
    }
    /// Die Welt ist um `by` verrückt: Alles Lose schwingt weiter, als wäre nichts geschehen
    pub(in crate::anim) fn swing_on(&mut self, by: Vec3) {
        self.side.springs.iter_mut().for_each(|s| s.1.shift(by));
    }
    /// Alles Lose federt der Haltung nach
    pub(in crate::anim) fn swing(&mut self, f: &Frame) {
        if self.side.springs.is_empty() {
            return;
        }
        let much = smooth(((FAR[1] - f.i.coarse) / (FAR[1] - FAR[0])).clamp(0.0, 1.0));
        if f.i.bare || much <= 0.0 {
            return self.still();
        }
        let skin = shape(f.rig, |b| self.global[b], f.u);
        for (s, (d, sim)) in f.rig.springs.iter().zip(&mut self.side.springs) {
            let root = |i: usize| match usize::try_from(f.rig.parent[s.bones[i]]) {
                Ok(p) => self.global[p],
                Err(_) => (f.ry, f.i.pos),
            };
            let a = Around {
                dt: f.dt,
                scale: f.i.scale,
                unit: f.u,
                wind: f.i.wind,
                afloat: f.i.afloat,
                body: &skin,
                root: &root,
            };
            sim.step(&s.links, d, &a);
            for (b, o) in s.bones.iter().zip(&sim.out) {
                // `global` ist hier noch die starre Lage
                let g = &mut self.global[*b];
                *g = if much < 1.0 { (g.0.slerp(o.0, much), g.1.lerp(o.1, much)) } else { *o };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::like;
    #[test]
    fn patterns() {
        for (p, n, want) in [
            ("hair", "hair", true),
            ("hair", "hair_1", false),
            ("hair*", "hair_1", true),
            ("*hair*", "x_j_sec_hair_01", true),
            ("x_*_l", "x_pouch_l", true),
            ("x_*_l", "x_pouch_r", false),
            ("a*b*a", "aba", true),
            ("a*a", "a", false),
            ("*", "anything", true),
        ] {
            assert_eq!(like(p, n), want, "{p} {n}");
        }
    }
}
