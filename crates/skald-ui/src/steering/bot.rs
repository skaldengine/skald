use super::Steering;
use crate::{
    input::{
        Bits, Deaf, Device, Input, steer,
        wheel::{Fake, Found, Hold, Motor, Wheels},
    },
    settings::Desk,
};
use glam::Vec2;

const STEP: f64 = 0.004;

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub name: String,
    pub range: f32,
    pub force: bool,
    pub reversed: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BotWheel {
    pub model: Model,
    pub free: bool,
    pub hold: Hold,
}
impl Model {
    fn found(&self) -> Found {
        Hold::device(&self.name, self.force)
    }
}

pub struct Invented {
    fake: Fake,
    at: Steering,
    model: Option<Model>,
    deaf: Deaf,
    rim: bool,
}
impl Default for Invented {
    fn default() -> Self {
        let fake = Fake::default();
        let at = Steering::with(Wheels::by_hand(fake.clone()));
        Self { fake, at, model: None, deaf: Deaf::default(), rim: false }
    }
}
impl Invented {
    pub fn frame(&mut self, told: Option<&BotWheel>, i: &mut Input, d: &mut Desk) {
        d.invented = true;
        self.plug(told.map(|t| &t.model), d);
        if let Some(t) = told {
            self.hold(t);
        }
        let n = (f64::from(i.dt) / STEP).ceil().clamp(1.0, 50.0);
        (0..n as usize).for_each(|_| self.at.wait(f64::from(i.dt) / n));
        self.at.serve(d);
        self.at.poll(&d.settings, d.apart);
        self.press(i, d);
    }
    pub fn leave(&mut self, d: &mut Desk) {
        self.frame(None, &mut Input::default(), d);
        d.invented = false;
    }
    fn plug(&mut self, model: Option<&Model>, d: &Desk) {
        if model == self.model.as_ref() {
            return;
        }
        if let Some(old) = self.model.take() {
            self.fake.unplug(&old.found().id);
        }
        if let Some(new) = model {
            self.fake.plug(new.found(), Hold::default().raw(new.range));
        }
        self.model = model.cloned();
        for _ in 0..2 {
            self.at.look();
            self.at.wait(0.0);
        }
        self.at.poll(&d.settings, d.apart);
    }
    fn hold(&self, t: &BotWheel) {
        let (id, range) = (t.model.found().id, t.model.range);
        let raw = t.hold.raw(range);
        let turned = raw.axes[0];
        self.fake.with(&id, |r| {
            let at = r.axes[0];
            *r = raw;
            r.axes[0] = at;
        });
        if t.free {
            let pull = Motor::default().pull * if t.model.reversed { -1.0 } else { 1.0 };
            self.fake.motor(&id, Motor { pull, range, ..Default::default() });
        } else {
            self.fake.hold(&id, turned);
        }
    }
    fn press(&mut self, i: &mut Input, d: &mut Desk) {
        let fresh = self.at.rig.fresh().filter(|_| d.listen == Some(Device::Wheel));
        let heard = fresh.map(String::from);
        if let Some(n) = &heard {
            (d.listen, d.heard) = (None, Some(n.clone()));
        }
        let (s, rig) = (&d.settings, &self.at.rig);
        let binds = move || {
            s.actions.list.iter().enumerate().flat_map(move |(k, a)| {
                let pull = s.actions.pull(&a.name);
                s.bound(a, Device::Wheel).iter().map(move |n| (&n[..], (1 as Bits) << k, pull))
            })
        };
        let on = Device::Wheel;
        self.deaf.hear(binds().map(|b| (on, b.0)), heard.map(|n| (on, n)), |_, k| rig.value(k));
        let seat = steer::seat(rig, binds().filter(|b| !self.deaf.has(on, b.0)));
        let other = i.down != 0 || i.mv != Vec2::ZERO || i.look != Vec2::ZERO;
        i.down |= seat.down;
        i.pull.iter_mut().zip(seat.pull).for_each(|(a, b)| *a = a.max(b));
        self.at.steer(i);
        self.rim = self.at.used || self.rim && !other;
        (i.rim, i.pad) = (self.rim, i.pad || self.rim);
    }
}
