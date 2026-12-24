//! Risse vor dem Bruch: Was angeschlagen ist, wird schon in seinen Stücken gezeichnet, und wo eine Bindung Schaden hat,
//! klafft sie. So sieht man, wo etwas gleich nachgibt. Die Körper wissen davon nichts, sie halten noch wie vorher.
use super::Wrecks;
use crate::{assets::ShardNames, world::Entity};
use glam::{Mat4, Quat, Vec3};
use skald_asset::shatter::{Shard, Shards};
use skald_render::{Decal, Instance};
use std::{collections::HashMap, sync::Arc};

/// Ab diesem Schaden klafft eine Bindung
pub(super) const OPEN: f32 = 0.3;
/// So weit klafft sie kurz vor dem Bruch, m
const GAP: f32 = 0.007;
/// Höchstens dieser Anteil am kleineren der beiden Stücke
const SHARE: f32 = 0.06;
/// Stein bekommt offene Fugen, Glas nur einen Haarriss. Reihenfolge wie `Stuff`
const WIDE: [f32; 5] = [1.0, 0.8, 0.6, 0.12, 0.3];

/// So fein wird festgehalten, wie weit eine Bindung klafft
const STEPS: f32 = 15.0;

/// Wie ein Stück zwischen seinen Rissen sitzt
#[derive(Clone, Copy, Default)]
pub(super) struct Gape {
    shift: Vec3,
    turn: Vec3,
    shrink: f32,
}
impl Gape {
    /// Von der Lage im heilen Ding dorthin, wo es jetzt sitzt
    pub fn at(&self) -> Mat4 {
        let turn = Quat::from_scaled_axis(self.turn.clamp_length_max(0.03));
        Mat4::from_scale_rotation_translation(Vec3::splat(1.0 - self.shrink), turn, self.shift.clamp_length_max(GAP))
    }
}
/// Wie weit es bei diesem Schaden klafft: 0 = gar nicht, 15 = kurz vor dem Bruch. So kommt es auf die Leitung und ins Band
fn level(hurt: f32) -> u8 {
    if hurt > OPEN { ((hurt - OPEN) / (1.0 - OPEN) * STEPS).ceil().clamp(1.0, STEPS) as u8 } else { 0 }
}
/// Und zurück. Bleibt unter 1: Von allein bricht davon nichts
pub fn hurt_of(level: u8) -> f32 {
    if level == 0 { 0.0 } else { OPEN + (1.0 - OPEN) * ((level as f32).min(STEPS) - 0.5) / STEPS }
}
/// Was von diesen Bindungen klafft und wie weit
pub fn levels(hurt: impl Iterator<Item = (u32, f32)> + Clone) -> impl Iterator<Item = (u32, u8)> + Clone {
    hurt.map(|(of, h)| (of, level(h))).filter(|o| o.1 > 0)
}
/// Klafft es so viel weiter, dass es andere erfahren sollen? Das geschieht je Bindung höchstens zweimal
pub(super) fn wider(was: f32, now: f32) -> bool {
    level(was).div_ceil(8) < level(now).div_ceil(8)
}
/// Alle Stücke eines Dings mit seinen Schäden. Leer: Nichts klafft
pub(super) fn gapes(s: &Shards, hurt: impl Iterator<Item = (u32, f32)>) -> Vec<Gape> {
    let mut out = vec![];
    for (of, h) in hurt.filter(|h| h.1 > OPEN) {
        if out.is_empty() {
            out.resize(s.pieces.len(), Gape::default());
        }
        let Some(b) = s.bonds.get(of as usize) else { continue };
        let size = |k: u32| s.pieces[k as usize].radius.max(1e-3);
        let most = GAP.min(size(b.a).min(size(b.b)) * SHARE)
            * WIDE[s.grade(b.a as usize).kind as usize].min(WIDE[s.grade(b.b as usize).kind as usize]);
        let gap = most * ((h - OPEN) / (1.0 - OPEN)).min(1.0);
        let axis = b.dir.any_orthogonal_vector().normalize_or_zero();
        for (k, way) in [(b.a, -0.5), (b.b, 0.5)] {
            let g = &mut out[k as usize];
            g.shift += b.dir * (gap * way);
            g.turn += axis * (gap * way / size(k));
            g.shrink = g.shrink.max(gap * 0.5 / size(k));
        }
    }
    out
}
/// Was am ganzen Ding klebt, klebt auch an diesem Stück, wenn es bis dorthin reicht
pub(super) fn stuck(all: &Option<Arc<Vec<Decal>>>, p: &Shard) -> Option<Arc<Vec<Decal>>> {
    let near = |d: &&Decal| {
        let reach = [d.at.x_axis, d.at.y_axis, d.at.z_axis].map(|a| a.truncate().length_squared()).iter().sum::<f32>();
        d.at.w_axis.truncate().distance(p.mid) < reach.sqrt() + p.radius
    };
    let mine = |d: &Decal| Decal { at: Mat4::from_translation(-p.mid) * d.at, ..d.clone() };
    let list: Vec<Decal> = all.as_ref()?.iter().filter(near).map(mine).collect();
    (!list.is_empty()).then(|| Arc::new(list))
}

impl Wrecks {
    /// Schäden eines Dings, das noch ganz ist, falls man sie sieht
    pub fn cracked(&self, e: &Entity) -> Option<&[f32]> {
        if self.dents.is_empty() {
            return None;
        }
        self.dents.get(&e.id).filter(|d| d.iter().any(|h| *h > OPEN)).map(|d| &d[..])
    }
    /// Hat dieses Ding schon einmal Schaden genommen?
    pub fn touched(&self, id: u32) -> bool {
        self.list.contains_key(&id) || self.dents.contains_key(&id)
    }
    /// Alles, was zerbrochen ist oder sichtbare Risse hat
    pub fn marked(&self) -> impl Iterator<Item = u32> {
        let seen = self.dents.iter().filter(|d| d.1.iter().any(|h| *h > OPEN));
        self.list.keys().copied().chain(seen.map(|d| *d.0))
    }
    /// Ein ganzes Ding mit Rissen fürs Bild. `like`: wie es heil gezeichnet würde
    pub fn show_cracked(
        &self,
        model: &str,
        hurt: &[f32],
        mesh: &HashMap<String, u32>,
        like: &Instance,
        out: &mut Vec<Instance>,
    ) {
        let mut names = ShardNames::new(model);
        let Some(s) = self.kinds.get(model).filter(|_| mesh.contains_key(names.of(0))) else {
            return out.push(like.clone());
        };
        let size = like.xform.x_axis.truncate().length();
        let gapes = gapes(s, (0u32..).zip(hurt.iter().copied()));
        for (k, (p, g)) in s.pieces.iter().zip(&gapes).enumerate() {
            let Some(&m) = mesh.get(names.of(k)) else { continue };
            let at = Mat4::from_translation(p.mid) * g.at();
            let mut i = Instance { mesh: m, xform: like.xform * at, prev: like.prev * at, ..like.clone() };
            i.rt = like.rt && p.radius * size > 0.06;
            i.decals = stuck(&like.decals, p);
            out.push(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::shatter::Bond;
    #[test]
    fn a_crack_survives_the_line() {
        for k in 0..=15 {
            assert_eq!(level(hurt_of(k)), k);
        }
        assert!(hurt_of(15) < 1.0 && hurt_of(1) > OPEN);
        assert!([(0.1, 0.31), (0.31, 0.9)].iter().all(|x| wider(x.0, x.1)) && !wider(0.31, 0.35) && !wider(0.0, 0.3));
        let all: Vec<_> = levels((0u32..).zip([0.0, 0.5, 0.2, f32::NAN, 2.0])).collect();
        assert_eq!(all, [(1, 5), (4, 15)]);
    }
    #[test]
    fn a_damaged_bond_gapes_and_a_scratch_does_not() {
        let piece = |x: f32| Shard { mid: Vec3::X * x, radius: 0.3, ..Default::default() };
        let bond =
            |a: u32| Bond { a, b: a + 1, area: 0.1, at: Vec3::X * (a as f32 + 0.5), dir: Vec3::X, grain: Vec3::ZERO };
        let s = Shards {
            pieces: vec![piece(0.0), piece(1.0), piece(2.0)],
            bonds: vec![bond(0), bond(1)],
            ..Default::default()
        };
        assert!(gapes(&s, [(0, 0.2), (1, 0.29)].into_iter()).is_empty());
        let g = gapes(&s, [(0, 0.9), (1, 0.1)].into_iter());
        let x = |k: usize| g[k].at().w_axis.x;
        assert!(x(0) < -0.001 && x(1) > 0.001 && x(2) == 0.0, "{} {} {}", x(0), x(1), x(2));
        assert!(x(1) - x(0) < GAP);
    }
}
