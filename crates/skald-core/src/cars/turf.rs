//! Belag eines Landes unter den Rädern: Wiese, Schotter, Fels, Straße. Je Rad gemerkt, wo zuletzt nachgesehen wurde,
//! denn ein Land zu fragen kostet viel mehr als ein Rad zu rechnen.
use crate::{audio::book, land::Country};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_drive::Surfaces;

/// So weit rollt ein Rad, bevor es wieder fragt
const STEP: f32 = 0.4;
/// Versetzt worden: alle Räder zugleich
const JUMP: f32 = 12.0;

/// Nummer des Belags und wie viel die Haftung davon gilt
type Kind = (u8, f32);
#[derive(Clone, Copy, Debug)]
pub struct Turf {
    at: [Vec2; 4],
    kind: [Kind; 4],
}
impl Default for Turf {
    fn default() -> Self {
        Self { at: [Vec2::MAX; 4], kind: [(0, 1.0); 4] }
    }
}
impl Turf {
    /// Ohne Land ist überall derselbe
    pub fn all(&mut self, kind: u8) {
        self.kind = [(kind, 1.0); 4];
    }
    /// Höchstens ein Rad in jedem Bild sieht nach: das, dessen Antwort am weitesten zurückliegt
    pub fn feel(&mut self, wheels: [Vec2; 4], ask: impl Fn(Vec2) -> Kind) {
        let far: [f32; 4] = std::array::from_fn(|i| wheels[i].distance_squared(self.at[i]));
        let one = (0..4).max_by(|a, b| far[*a].total_cmp(&far[*b])).unwrap_or(0);
        for i in 0..4 {
            if far[one] > JUMP * JUMP || i == one && far[i] > STEP * STEP {
                (self.at[i], self.kind[i]) = (wheels[i], ask(wheels[i]));
            }
        }
    }
    /// Belag für eine Stelle unter dem Auto: der des nächsten Rads
    pub fn near(&self, p: Vec3) -> Kind {
        if self.kind.iter().all(|k| *k == self.kind[0]) {
            return self.kind[0];
        }
        let far = |i: &usize| self.at[*i].distance_squared(p.xz());
        self.kind[(0..4).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0)]
    }
}
/// Belag des Landes an dieser Stelle. Es gilt, was so heißt wie ein Belag für Autos, sonst was am ehesten dazu passt
pub(super) fn of_land(c: &Country, cars: &Surfaces, sound: &book::Surfaces, p: Vec2, other: u8) -> Kind {
    let word = c.land.kind_at(p);
    let d = c.land.desc.ground.iter().find(|g| g.name == word);
    let set = d.and_then(|g| g.material.get("set")).and_then(|s| s.as_str()).unwrap_or_default();
    // Ein Boden namens `wood` ist Laub unter Bäumen, keine Dielen
    let own = cars.find(word).filter(|_| word != "wood");
    let heard = || cars.find(super::tick::ground_name(&sound.get(sound.find([word, set])?).name));
    let kind = own.or_else(|| cars.find(alike(word))).or_else(heard).unwrap_or(other);
    (kind, d.map_or(1.0, |g| g.grip.clamp(0.05, 3.0)))
}
fn alike(word: &str) -> &str {
    match word {
        "road" => "asphalt",
        "path" | "wood" | "forest" | "needles" | "swamp" | "field" | "earth" | "mud" => "dirt",
        "pebbles" | "scree" | "shingle" | "rubble" => "gravel",
        "rock" | "slab" | "cliff" | "stone" => "concrete",
        "meadow" | "lawn" | "moss" => "grass",
        w => w,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_wheel_asks_per_picture() {
        let mut t = Turf::default();
        let wheels = |x: f32| [(0.0, 0.0), (1.6, 0.0), (0.0, 2.6), (1.6, 2.6)].map(|(a, b)| Vec2::new(x + a, b));
        let asked = std::cell::Cell::new(0);
        let ask = |p: Vec2| {
            asked.set(asked.get() + 1);
            ((p.x > 1.0) as u8, 1.0)
        };
        t.feel(wheels(0.0), ask);
        assert_eq!(asked.get(), 4, "the first time all of them");
        assert_eq!((t.near(Vec3::ZERO).0, t.near(Vec3::new(1.5, 0.0, 2.0)).0), (0, 1));
        t.feel(wheels(0.1), ask);
        assert_eq!(asked.get(), 4, "a car that stands asks nobody");
        t.feel(wheels(1.2), ask);
        assert_eq!(asked.get(), 5);
        t.feel(wheels(80.0), ask);
        assert_eq!(asked.get(), 9, "somewhere else, all of them again");
    }
    #[test]
    fn grounds_of_a_land_have_a_surface_for_tyres() {
        let all = Surfaces::default();
        for w in ["road", "wood", "pebbles", "rock", "meadow", "snow", "sand", "gravel"] {
            assert!(all.find(alike(w)).is_some(), "{w}");
        }
    }
}
