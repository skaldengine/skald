use super::{State, Turn, World, Zone};
use crate::{
    assets::{Assets, Height, Steady},
    world::plot::{Job, Plot},
};
use anyhow::Result;
use skald_work::Instant;
use std::{sync::Arc, time::Duration};

const MOST: usize = 8;
const SHARE: u64 = 512 << 20;
const LONG: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(super) struct Side {
    same: Option<Arc<Steady>>,
    room: Option<usize>,
    begun: Vec<usize>,
    next: usize,
    pub came: usize,
    pub waited: Duration,
}
impl Side {
    pub fn story(&self, took: Duration) -> Option<String> {
        let (all, waited, room) = (took.as_secs_f32(), self.waited.as_secs_f32(), self.room.unwrap_or(1));
        (took >= LONG).then(|| {
            let came = format!("{} zones came at once in {all:.1} s", self.came);
            format!("{came}, {waited:.1} s of it waiting until they were built, at most {room} side by side")
        })
    }
    fn room(&mut self) -> usize {
        *self.room.get_or_insert_with(|| match skald_work::is_serial() {
            true => 1,
            false => fitting(skald_work::hands(), skald_work::free()),
        })
    }
}
fn fitting(hands: usize, free: u64) -> usize {
    let fits = usize::try_from(free / SHARE).unwrap_or(MOST);
    hands.min(fits).clamp(1, MOST)
}
fn is_same(a: &Option<Arc<Height>>, b: &Option<Arc<Height>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => a.is_none() && b.is_none(),
    }
}
impl Zone {
    fn waits(&self, t: &Turn) -> bool {
        t.now && t.go && matches!(self.state, State::Away)
    }
}
impl World {
    pub(super) fn call_zone(&mut self, a: &Assets, k: usize, side: &mut Side) -> State {
        let a = a.steady_with(side.same.get_or_insert_with(Default::default));
        let j = Job::begin(self, a, &self.zones[k].desc);
        self.zones[k].need = j.need.clone();
        State::Coming(j, 0)
    }
    pub(super) fn call_side_by_side(&mut self, a: &Assets, k: usize, turns: &[Turn], side: &mut Side) {
        side.begun.retain(|j| *j >= k);
        side.next = side.next.max(k);
        while side.next < turns.len() {
            let j = side.next;
            if self.zones[j].waits(&turns[j]) {
                if side.begun.len() >= side.room() {
                    break;
                }
                self.zones[j].state = self.call_zone(a, j, side);
                side.begun.push(j);
            }
            side.next += 1;
        }
    }
    pub(super) fn built_zone(&mut self, a: &Assets, k: usize, j: Job, side: &mut Side) -> Result<Plot> {
        let (stands, t) = (is_same(&j.land, &self.height), Instant::now());
        let p = j.finish(&self.zones[k].desc)?;
        side.waited += t.elapsed();
        if stands || p.height.is_some() || !side.begun.contains(&k) {
            return Ok(p);
        }
        side.room = Some(1);
        let State::Coming(j, _) = self.call_zone(a, k, side) else { return Ok(p) };
        let t = Instant::now();
        let p = j.finish(&self.zones[k].desc);
        side.waited += t.elapsed();
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{SceneDesc, ZoneDesc};
    use glam::Vec3;
    #[test]
    fn as_many_as_the_computer_has_room_for() {
        let gb = 1 << 30;
        assert_eq!(fitting(7, 32 * gb), 7);
        assert_eq!(fitting(20, 32 * gb), MOST);
        assert_eq!(fitting(7, gb), 2, "little memory");
        assert_eq!(fitting(7, 0), 1);
        assert_eq!(fitting(0, u64::MAX), 1, "a single thread");
    }
    #[test]
    fn only_a_long_jump_is_told() {
        let s = Side { room: Some(8), came: 46, waited: Duration::from_millis(61_240), ..Default::default() };
        assert_eq!(s.story(Duration::from_millis(900)), None);
        let long = s.story(Duration::from_millis(70_900)).unwrap();
        let want =
            "46 zones came at once in 70.9 s, 61.2 s of it waiting until they were built, at most 8 side by side";
        assert_eq!(long, want);
    }
    #[test]
    fn a_jump_calls_the_next_ones_in_their_order() {
        let pos = Vec3::X * 1e5;
        let zone = ZoneDesc { scene: "nowhere".into(), pos, size: [1.0; 2], near: 1.0, stand_in: String::new() };
        let a = Assets::bare();
        let begun = |now: bool, k: usize, side: &mut Side| {
            let mut scene = SceneDesc::default();
            scene.zone = vec![zone.clone(); 20];
            let mut w = World::new(&a, "bare", scene, 7).unwrap();
            let turns: Vec<Turn> = (0..20).map(|j| Turn { away: 0.0, go: j != k + 1, now }).collect();
            w.call_side_by_side(&a, k, &turns, side);
            let coming = |z: &(usize, &Zone)| matches!(z.1.state, State::Coming(..));
            w.zones.iter().enumerate().filter(coming).map(|z| z.0).collect::<Vec<_>>()
        };
        let side = |room: usize| Side { room: Some(room), ..Default::default() };
        assert_eq!(begun(true, 0, &mut side(1)), [0]);
        assert_eq!(begun(true, 3, &mut side(4)), [3, 5, 6, 7], "the fourth is not wanted");
        assert_eq!(begun(true, 17, &mut side(8)), [17, 19]);
        assert_eq!(begun(true, 3, &mut Side { begun: vec![2, 5, 6], next: 7, ..side(4) }), [7, 8]);
        assert_eq!(begun(false, 0, &mut side(8)), [0; 0], "driving stays as it is");
        skald_work::serial(true);
        let alone = Side::default().room();
        skald_work::serial(false);
        assert_eq!(alone, 1);
    }
}
