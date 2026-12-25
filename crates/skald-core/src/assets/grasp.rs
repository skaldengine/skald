//! Wie dick ein Ding dort ist, wo es in der Faust liegt, und wie groß ein Lenkrad. Gemessen am Modell, nebenher und nur
//! einmal je Modell.
use super::{Assets, Cooker};
use glam::{Mat4, Vec3};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

/// Schnitte quer durch den Griff, Meter von der Mitte der Hand
const AT: [f32; 3] = [-0.025, 0.0, 0.025];
/// Was weiter weg ist, gehört nicht mehr zum Griff: Bügel, Magazin, Parierstange
const FAR: f32 = 0.055;

/// Modell und seine Lage in der Hand
type Key = (String, [u32; 16]);

#[derive(Clone)]
pub struct Grasps {
    cook: Cooker,
    /// `None`, solange noch gemessen wird oder wo nichts zu greifen ist
    known: Arc<Mutex<HashMap<Key, Option<[f32; 3]>>>>,
}
impl Assets {
    pub fn grasps(&self) -> Grasps {
        Grasps { cook: self.cook.clone(), known: Default::default() }
    }
}
impl Grasps {
    /// Radius in Metern, 0: Dort lässt sich nichts umfassen. Beim ersten Mal fehlt er noch: Das Modell zu lesen dauert
    /// länger als ein Bild
    pub fn round(&self, model: &str, local: &Mat4) -> Option<f32> {
        let m = *local;
        self.ask((model.into(), m.to_cols_array().map(f32::to_bits)), move |t| {
            Some([girth(t, &m).unwrap_or(0.0), 0.0, 0.0])
        })
        .map(|r| r[0])
    }
    /// Kranz eines Lenkrads, dessen Achse z ist: Radius bis zur Mitte des Kranzes, der des Kranzes, und wie weit er vor
    /// dem Ursprung liegt
    pub fn rim(&self, model: &str) -> Option<[f32; 3]> {
        self.ask((model.into(), [0; 16]), rim)
    }
    fn ask(&self, key: Key, f: impl FnOnce(&[[Vec3; 3]]) -> Option<[f32; 3]> + Send + 'static) -> Option<[f32; 3]> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(r) = known.get(&key) {
            return *r;
        }
        known.insert(key.clone(), None);
        drop(known);
        let me = self.clone();
        crate::apace::later("grasp", move || {
            let r = me.cook.mesh(&key.0).and_then(|m| m.surface()).ok().and_then(|t| f(&t));
            me.known.lock().unwrap_or_else(PoisonError::into_inner).insert(key, r);
        });
        None
    }
}
/// Mittlerer Radius um die Achse x der Hand. `m`: vom Modell in die Hand
fn girth(all: &[[Vec3; 3]], m: &Mat4) -> Option<f32> {
    let mut cut = [(Vec3::MAX, Vec3::MIN); 3];
    for t in all {
        let [a, b, c] = t.map(|p| m.transform_point3(p));
        for (x, (low, high)) in AT.iter().zip(&mut cut) {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let (u, v) = (p.x - x, q.x - x);
                if (u < 0.0) == (v < 0.0) {
                    continue;
                }
                let at = p.lerp(q, u / (u - v));
                if at.y.hypot(at.z) < FAR {
                    (*low, *high) = (low.min(at), high.max(at));
                }
            }
        }
    }
    let wide =
        cut.iter().filter(|(low, high)| low.y <= high.y).map(|(low, high)| (high.y - low.y + high.z - low.z) / 4.0);
    let mut wide: Vec<f32> = wide.collect();
    wide.sort_by(f32::total_cmp);
    wide.get(wide.len() / 2).copied().filter(|r| *r > 0.002)
}
fn rim(all: &[[Vec3; 3]]) -> Option<[f32; 3]> {
    let points = || all.iter().flatten();
    let most = points().map(|p| p.x.hypot(p.y)).fold(0.0, f32::max);
    let (low, high) = points()
        .filter(|p| p.x.hypot(p.y) > 0.93 * most)
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.z), b.max(p.z)));
    let round = (high - low) / 2.0;
    ((0.08..1.0).contains(&most) && round < 0.3 * most).then(|| [most - round, round.max(0.004), (high + low) / 2.0])
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Vierkantstab entlang y
    fn rod(half: f32, long: f32) -> Vec<[Vec3; 3]> {
        let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec3::new(x * half, 0.0, z * half));
        let (up, down) = (Vec3::Y * long, Vec3::NEG_Y * long);
        (0..4)
            .flat_map(|k| {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                [[a + down, b + down, b + up], [a + down, b + up, a + up]]
            })
            .collect()
    }
    #[test]
    fn a_grip_is_measured_where_the_hand_is() {
        // In der Hand liegt der Stab entlang x
        let m = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let r = girth(&rod(0.015, 0.5), &m).unwrap();
        assert!((r - 0.015).abs() < 1e-4, "{r}");
        // Ein Griff mit einer breiten Klinge weit davor
        let mut t = rod(0.012, 0.1);
        t.extend(rod(0.04, 0.05).iter().map(|t| t.map(|p| p + Vec3::Y * 0.2)));
        assert!((girth(&t, &m).unwrap() - 0.012).abs() < 1e-4);
        // Ein Lenkrad aus 24 Stücken Rohr
        let ring: Vec<[Vec3; 3]> = (0..24)
            .flat_map(|k| {
                let q = glam::Quat::from_rotation_z(k as f32 * std::f32::consts::TAU / 24.0);
                rod(0.012, 0.024).into_iter().map(move |t| t.map(|p| q * (p + Vec3::new(0.18, 0.0, 0.03))))
            })
            .collect();
        let [r, round, deep] = rim(&ring).unwrap();
        assert!((r - 0.18).abs() < 0.004 && (round - 0.012).abs() < 1e-4 && (deep - 0.03).abs() < 1e-4, "{r}");
        // Eine Kiste und nichts lassen sich nicht umfassen
        assert_eq!((girth(&rod(0.3, 0.3), &m), girth(&[], &m)), (None, None));
    }
}
