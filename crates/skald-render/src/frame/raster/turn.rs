use glam::Vec2;

pub(super) const SIZE: u32 = 512;
pub(super) const TILE: u32 = 64;
pub(super) const TILES: u32 = (SIZE / TILE) * (SIZE / TILE);
const JUMP: f32 = 3000.0;
const CHANGE: f32 = 0.15;
const WHOLE_FROM: f32 = -100.0;
const WHOLE_TO: f32 = -600.0;

#[derive(Default)]
pub(super) struct Turn {
    first: usize,
    places: [Vec2; 3],
    place: Vec2,
    looks: Option<[f32; 8]>,
    alone: bool,
    pub tile: u32,
    pub fresh: bool,
    pub whole: bool,
}
impl Turn {
    pub fn rest(&mut self) {
        (self.looks, self.fresh) = (None, false);
    }
    pub fn follow(&mut self, place: Vec2, above: f32, looks: [f32; 8]) {
        let whole = above > if self.whole { WHOLE_TO } else { WHOLE_FROM };
        let changed = |old: [f32; 8]| old.iter().zip(&looks).any(|(a, b)| (a - b).abs() > CHANGE);
        let new = whole != self.whole || self.looks.is_none_or(changed) || self.place.distance(place) > JUMP;
        let started = std::mem::replace(&mut self.fresh, new);
        (self.whole, self.looks, self.place) = (whole, Some(looks), place);
        if new {
            (self.places, self.tile, self.alone) = ([place; 3], 0, true);
            return;
        }
        self.tile = if started { 0 } else { self.tile + 1 };
        if self.tile == TILES {
            (self.first, self.tile, self.alone) = ((self.first + 1) % 3, 0, false);
        }
        if self.tile == 0 {
            self.places[self.slot(2)] = place;
        }
    }
    fn slot(&self, k: usize) -> usize {
        (self.first + k) % 3
    }
    pub fn shown(&self) -> [usize; 2] {
        [self.slot(self.alone as usize), self.slot(1)]
    }
    pub fn drawn(&self) -> [usize; 2] {
        if self.fresh { [self.slot(2), self.slot(1)] } else { [self.slot(1), self.slot(2)] }
    }
    pub fn share(&self) -> u32 {
        self.tile * 0xffff / TILES
    }
    pub fn corner(&self) -> [u32; 2] {
        let side = SIZE / TILE;
        [self.tile % side * TILE, self.tile / side * TILE]
    }
    pub fn since(&self, k: usize) -> Vec2 {
        self.place - self.places[k]
    }
    pub fn between(&self, a: usize, b: usize) -> Vec2 {
        self.places[a] - self.places[b]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LOOKS: [f32; 8] = [0.5; 8];

    fn seen(t: &Turn) -> Vec2 {
        let ([was, now], k) = (t.shown(), t.share() as f32 / 65535.0);
        t.places[was].lerp(t.places[now], k)
    }
    #[test]
    fn a_dome_is_shown_only_when_it_is_complete() {
        let mut t = Turn::default();
        t.follow(Vec2::ZERO, -900.0, LOOKS);
        assert!(t.fresh);
        assert_eq!(t.shown()[1], t.drawn()[1]);
        for _ in 0..TILES * 4 {
            t.follow(Vec2::ZERO, -900.0, LOOKS);
            assert!(!t.fresh && !t.shown().contains(&t.drawn()[1]));
            assert_eq!(t.shown()[1], t.drawn()[0]);
        }
    }
    #[test]
    fn a_ride_moves_the_sky_without_a_jump() {
        let mut t = Turn::default();
        let mut last = Vec2::ZERO;
        for n in 0..TILES * 6 {
            t.follow(Vec2::new(n as f32, 0.0), -900.0, LOOKS);
            let now = seen(&t);
            assert!((now.x - last.x).abs() < 1.6, "{} to {} in frame {n}", last.x, now.x);
            assert!(t.since(t.shown()[0]).x <= 3.0 * TILES as f32);
            last = now;
        }
    }
    #[test]
    fn a_leap_starts_again_and_a_step_does_not() {
        let mut t = Turn::default();
        t.follow(Vec2::ZERO, -900.0, LOOKS);
        let mut fresh = |place: Vec2, above: f32, looks: [f32; 8]| {
            t.follow(place, above, looks);
            t.fresh
        };
        assert!(!fresh(Vec2::splat(50.0), -900.0, LOOKS));
        assert!(fresh(Vec2::splat(9000.0), -900.0, LOOKS));
        assert!(fresh(Vec2::splat(9000.0), -900.0, [0.9; 8]));
        assert!(fresh(Vec2::splat(9000.0), 0.0, [0.9; 8]));
        assert!(!fresh(Vec2::splat(9000.0), -300.0, [0.9; 8]));
        assert!(fresh(Vec2::splat(9000.0), -700.0, [0.9; 8]));
    }
}
