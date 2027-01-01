use super::{Actions, Bits, Device, Input, Seat};
use glam::Vec2;
use skald_wheel::Rig;

pub fn seat<'a>(rig: &Rig, binds: impl Iterator<Item = (&'a str, Bits, Option<usize>)>) -> Seat {
    let mut s = Seat { here: rig.here(), ..Default::default() };
    for (key, bit, pull) in binds {
        let on = rig.value(key);
        if on > 0.5 {
            s.down |= bit;
        }
        if let Some(p) = pull {
            s.pull[p] = s.pull[p].max(on);
        }
    }
    (s.steer, s.steer_turn) = steering(rig);
    s.mv = Vec2::new(s.steer.unwrap_or(0.0), 0.0);
    s
}
pub fn steering(rig: &Rig) -> (Option<f32>, Option<[f32; 2]>) {
    let turn = || Some([rig.degrees()?, rig.range()?]);
    rig.steer().map_or((None, None), |v| (Some(v), turn()))
}
pub fn binds(acts: &Actions) -> impl Iterator<Item = (&str, Bits, Option<usize>)> {
    acts.list.iter().enumerate().flat_map(move |(k, a)| {
        let pull = acts.pull(&a.name);
        a.on(Device::Wheel).iter().map(move |n| (&n[..], 1 << k, pull))
    })
}
impl Seat {
    pub fn join(&mut self, o: &Seat) {
        self.down |= o.down;
        self.pull.iter_mut().zip(o.pull).for_each(|(a, b)| *a = a.max(b));
        if o.steer.is_some() {
            (self.steer, self.steer_turn, self.mv.x) = (o.steer, o.steer_turn, o.mv.x);
        }
    }
}
impl Input {
    pub fn seat(&self) -> Seat {
        let (steer, steer_turn) = (self.steer, self.steer_turn);
        Seat { here: true, mv: self.mv, look: self.look, down: self.down, pull: self.pull, steer, steer_turn }
    }
    pub fn sit(&mut self, s: &Seat) {
        (self.mv, self.look, self.down, self.pull) = (s.mv, s.look, s.down, s.pull);
        (self.steer, self.steer_turn) = (s.steer, s.steer_turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_wheel::Hold;
    #[test]
    fn a_wheel_presses_actions() {
        let acts = Actions::with("[[action]]\nname = 'throttle'\nanalog = true\ngroup = 'move'").unwrap();
        let h = Hold { degrees: 135.0, pedals: [0.5, 0.0, 0.0, 0.0], buttons: 1, hat: None };
        let s = seat(&Rig::holding(&h), binds(&acts));
        assert!((s.pull[0] - 0.5).abs() < 1e-3 && (s.mv.x - 0.5).abs() < 1e-3);
        assert!(s.down & acts.bit("menu_ok").unwrap() != 0 && s.down & acts.bit("left").unwrap() == 0);
        let [deg, range] = s.steer_turn.unwrap();
        assert!((deg - 135.0).abs() < 0.1 && range == 900.0);
    }
}
