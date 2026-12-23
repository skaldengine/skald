//! Quellen, nach denen sich lebende Teilchen richten: Sie ziehen sie an, lassen sie kreisen oder nehmen sie mit. Ihr
//! Platz in der Tabelle der Karte bleibt, bis das letzte vergangen ist.
use glam::{Quat, Vec3};
use skald_render::EffectHome;
use std::{collections::HashMap, iter::once};

/// Mehr solche Quellen zugleich fliegen frei
const MOST: usize = 1024;

struct Home {
    id: u32,
    until: f64,
    at: EffectHome,
}
#[derive(Default)]
pub(super) struct Homes {
    all: Vec<Home>,
    /// Wo eine Quelle zuletzt stand. Bei tausend Quellen wäre Suchen in jedem Schritt eine Million Vergleiche
    place: HashMap<u32, usize>,
    /// So viele Plätze wurden schon vergeben
    settled: u64,
}
impl Homes {
    /// Platz der Quelle ab 1, 0 = keiner frei. `until`: bis dahin lebt ihr neuestes Teilchen
    pub fn take(&mut self, id: u32, (pos, rot, scale): (Vec3, Quat, f32), now: f64, until: f64) -> u32 {
        if let Some(i) = self.place.get(&id).copied()
            && self.all[i].until > now
        {
            self.all[i].until = self.all[i].until.max(until);
            return i as u32 + 1;
        }
        let i = match self.all.iter().position(|h| h.until <= now) {
            Some(i) => i,
            None if self.all.len() < MOST => self.all.len(),
            None => return 0,
        };
        self.settled += 1;
        let new = Home { id, until, at: EffectHome { nr: self.settled, pos, rot, scale } };
        if i == self.all.len() {
            self.all.push(new);
        } else {
            let old = std::mem::replace(&mut self.all[i], new);
            if self.place.get(&old.id) == Some(&i) {
                self.place.remove(&old.id);
            }
        }
        self.place.insert(id, i);
        i as u32 + 1
    }
    /// Die Quelle steht jetzt dort
    pub fn settle(&mut self, id: u32, pos: Vec3, rot: Quat) {
        if let Some(i) = self.place.get(&id)
            && pos.is_finite()
            && rot.is_finite()
        {
            (self.all[*i].at.pos, self.all[*i].at.rot) = (pos, rot);
        }
    }
    /// In der nächsten Welt kann eine andere Quelle dieselbe Nummer haben
    pub fn orphan(&mut self, by: Vec3) {
        self.place.clear();
        for h in &mut self.all {
            (h.id, h.at.pos) = (u32::MAX, h.at.pos + by);
        }
    }
    /// Der erste Platz ist leer. Ohne Quellen fehlt auch er
    pub fn view(&self) -> Vec<EffectHome> {
        if self.all.is_empty() {
            return vec![];
        }
        once(EffectHome::default()).chain(self.all.iter().map(|h| h.at)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_source_finds_its_place_again_and_leaves_it_to_others() {
        let (mut h, at) = (Homes::default(), (Vec3::X, Quat::IDENTITY, 1.0));
        assert_eq!([h.take(5, at, 0.0, 1.0), h.take(6, at, 0.0, 3.0), h.take(5, at, 0.5, 2.0)], [1, 2, 1]);
        h.settle(6, Vec3::Y, Quat::IDENTITY);
        h.settle(5, Vec3::NAN, Quat::IDENTITY);
        assert_eq!([h.view()[1].pos, h.view()[2].pos], [Vec3::X, Vec3::Y]);
        // 7 erbt den Platz von 5. Kommt 5 wieder, darf es ihn nicht mehr verschieben
        assert_eq!([h.take(7, at, 2.5, 9.0), h.take(5, at, 2.5, 9.0)], [1, 3]);
        h.settle(5, Vec3::Z, Quat::IDENTITY);
        assert_eq!([h.view()[1].pos, h.view()[3].pos], [Vec3::X, Vec3::Z]);
        let far: Vec<u32> = (100..1200).map(|id| h.take(id, at, 2.5, 9.0)).collect();
        assert_eq!((far[0], *far.last().unwrap(), h.view().len()), (4, 0, MOST + 1));
    }
}
