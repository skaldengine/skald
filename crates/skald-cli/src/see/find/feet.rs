//! Rutschende Füße: Wer auf dem Boden steht, bleibt dort, bis der Fuß wieder abhebt.
use super::Finding;
use glam::Vec3;
use skald_core::world::{Char, Entity, World};
use std::collections::BTreeMap;

/// Ein Fuß, seit er aufgesetzt hat
#[derive(Clone, Copy, Default)]
struct Step {
    last: Option<Vec3>,
    /// Kleinste Höhe über dem Boden, die er je hatte: Dort steht er
    rest: f32,
    slid: f32,
    frames: u32,
    /// Schlimmster Schritt: Meter, Zeit
    worst: (f32, f32),
}
/// Beobachtet alle Figuren Bild für Bild
#[derive(Default)]
pub struct Feet(Steps);
type Steps = BTreeMap<(u32, usize), Step>;

/// Reitet, klettert oder schwimmt: steht nicht auf eigenen Füßen
pub fn held(c: &Char) -> bool {
    c.mount.is_some() || c.travel.as_ref().is_some_and(|t| t.attached())
}
/// Füße einer Figur und ob sie stehen. Bei Tieren weiß es ihr Gang, bei Menschen entscheidet die Höhe
fn soles(w: &World, e: &Entity, c: &Char, low: f32, all: &mut Steps) -> Vec<(Vec3, bool)> {
    if held(c) {
        return vec![];
    }
    if c.anim.rig.beast.is_some() {
        return c.anim.soles(e.scale.x);
    }
    let one = |(k, n): (usize, &str)| {
        let p = c.anim.bone_pos(n)?;
        let s = all.entry((e.id, k)).or_insert(Step { rest: f32::MAX, ..Default::default() });
        let high = p.y - w.below(p.x, p.z, p.y + 0.1).y;
        s.rest = s.rest.min(high).max(0.0);
        Some((p, high < s.rest + low * e.scale.y.max(1.0)))
    };
    ["foot_l", "foot_r"].into_iter().enumerate().filter_map(one).collect()
}

impl Feet {
    pub fn watch(&mut self, w: &World) {
        /// So wenig darf ein stehender Fuß über seiner Ruhehöhe sein
        const LOW: f32 = 0.012;
        for e in w.entities.iter().filter(|e| e.visible) {
            let Some(c) = &e.char else { continue };
            // Auf bewegtem Boden fährt der Fuß mit
            let rides = !w.phys.moved().is_empty() && w.phys.moved().iter().any(|m| m.id == c.stance.on);
            let stands = c.grounded && !rides && !c.frozen;
            for (k, (p, down)) in soles(w, e, c, LOW, &mut self.0).into_iter().enumerate() {
                let s = self.0.entry((e.id, k)).or_default();
                let down = down && stands;
                let moved = s.last.map_or(0.0, |l| (p - l).with_y(0.0).length());
                // Ein Sprung ist ein Versetzen, kein Rutschen
                if down && moved < 0.5 {
                    // Beim Aufsetzen rollt der Fuß noch ab, erst danach muss er stehen
                    s.frames += 1;
                    s.slid += if s.frames > 4 { moved } else { 0.0 };
                } else {
                    (s.slid, s.frames) = (0.0, 0);
                }
                // Zittern im Stand zählt nicht: Es muss ein echter Weg sein
                if s.slid > s.worst.0 {
                    s.worst = (s.slid, w.time as f32);
                }
                s.last = Some(p);
            }
        }
    }
    pub fn findings(&self, w: &World) -> Vec<Finding> {
        const MOST: f32 = 0.12;
        let mut worst = BTreeMap::<u32, (f32, f32)>::new();
        for ((id, _), s) in &self.0 {
            let e = worst.entry(*id).or_default();
            if s.worst.0 > e.0 {
                *e = s.worst;
            }
        }
        let row =
            |(id, (m, t)): (u32, (f32, f32))| {
                let e = w.get(id).filter(|e| m > MOST * e.scale.x.max(1.0))?;
                let clip =
                    e.char.as_ref().and_then(|c| c.anim.current()).map_or("no animation".into(), |c| c.0.to_string());
                let text = format!("a standing foot slides {m:.2} m until {t:.2} s, now playing {clip}");
                Some(Finding::new("slides", e, m, MOST, text).fix(
                    "match the speed of the figure to its animation, or lift the foot while the body moves".into(),
                ))
            };
        worst.into_iter().filter_map(row).collect()
    }
}
