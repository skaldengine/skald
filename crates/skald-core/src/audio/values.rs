//! Werte des Spiels, denen Klänge folgen und nach denen `when` fragt. Auf einem geteilten Bildschirm hat jeder Spieler
//! seinen eigenen Himmel (`open`) und seine eigene Tiefe unter Wasser (`depth`), alles andere gilt für alle.
use crate::{scene::When, world::World};
use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Values {
    all: BTreeMap<String, f32>,
    /// `open` und `depth` der Spieler ab dem zweiten
    others: Vec<[f32; 2]>,
}
impl Values {
    pub fn set(&mut self, name: String, v: f32) {
        self.all.insert(name, v);
    }
    pub fn clear(&mut self) {
        self.all.clear();
    }
    /// Die des ersten Spielers
    pub fn all(&self) -> &BTreeMap<String, f32> {
        &self.all
    }
    /// Was die Engine selbst weiß. `ear`: Ohr des ersten Spielers
    pub fn measure(&mut self, w: &World, ear: Vec3) {
        let deep = |p: Vec3| w.water.at(p.x, p.z).map_or(0.0, |s| (s.y - p.y).max(0.0));
        let open = |k: usize| w.acoustics.as_ref().map_or(1.0, |a| a.near(k).room.open);
        for (n, v) in [("wind", w.scene.env.wind), ("open", open(0)), ("depth", deep(ear))] {
            match self.all.get_mut(n) {
                Some(x) => *x = v,
                None => drop(self.all.insert(n.into(), v)),
            }
        }
        self.others.clear();
        self.others.extend(w.other_ears().enumerate().map(|(k, o)| [open(k + 1), deep(o.0)]));
    }
    /// Der Wert, wie er für diesen Spieler gilt
    pub fn of(&self, name: &str, who: usize) -> f32 {
        match (who.checked_sub(1).and_then(|k| self.others.get(k)), name) {
            (Some(o), "open") => o[0],
            (Some(o), "depth") => o[1],
            _ => self.all.get(name).copied().unwrap_or(0.0),
        }
    }
    /// Für einen Klang ohne Ort: der größte
    pub fn most(&self, name: &str) -> f32 {
        (1..=self.others.len()).fold(self.of(name, 0), |a, k| a.max(self.of(name, k)))
    }
    /// Liegen für diesen Spieler alle Werte in ihren Grenzen?
    pub fn hold(&self, when: &When, who: usize) -> bool {
        when.iter().all(|(n, [a, b])| {
            let x = self.of(n, who);
            if a <= b { x >= *a && x <= *b } else { x >= *a || x <= *b }
        })
    }
    /// Tun sie es für irgendeinen? Alle hören dieselben Lautsprecher
    pub fn hold_for_any(&self, when: &When) -> bool {
        (0..=self.others.len()).any(|k| self.hold(when, k))
    }
    /// Anteil der Spieler, die unter Wasser sind
    pub fn under(&self) -> f32 {
        let n = self.others.len() + 1;
        (0..n).filter(|k| self.of("depth", *k) > 0.0).count() as f32 / n as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn when(n: &str, r: [f32; 2]) -> When {
        When::from([(n.to_string(), r)])
    }
    #[test]
    fn hours_pass_midnight() {
        let at = |h: f32| {
            let mut v = Values::default();
            v.set("hour".into(), h);
            v
        };
        let night = when("hour", [21.0, 5.0]);
        assert!(at(23.0).hold(&night, 0) && at(2.0).hold(&night, 0) && !at(12.0).hold(&night, 0));
        assert!(at(12.0).hold(&When::new(), 0));
    }
    #[test]
    fn every_player_has_a_sky_of_their_own() {
        let mut v = Values::default();
        v.set("open".into(), 1.0);
        v.set("depth".into(), 0.0);
        v.set("hour".into(), 7.0);
        assert_eq!((v.under(), v.most("depth")), (0.0, 0.0));
        v.others = vec![[0.1, 2.0]];
        let inside = when("open", [0.0, 0.3]);
        assert!(!v.hold(&inside, 0) && v.hold(&inside, 1) && v.hold_for_any(&inside));
        assert!(!v.hold_for_any(&when("open", [0.4, 0.6])));
        assert_eq!((v.of("hour", 1), v.under(), v.most("depth"), v.most("open")), (7.0, 0.5, 2.0, 1.0));
    }
}
