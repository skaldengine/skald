use skald_core::{
    input::wheel::{Goal, Learned},
    settings::{Desk, Settings, Val},
};

const RANGE: &str = "steering.range";
const INVERT: &str = "steering.invert";

fn put(s: &mut Settings, key: &str, v: Val) {
    if let Err(e) = s.set(key, v) {
        log::warn!("What was measured at the steering wheel was not kept: {e}");
        return;
    }
    let plain = s.default_value(key);
    if s.saved.values.contains_key(key)
        && let Some(own) = s.saved.devices.get_mut(&s.saved.wheel)
    {
        own.values.entry(key.into()).or_insert(plain);
    }
}
pub(super) fn keep(d: &mut Desk, l: &Learned, name: String) {
    let s = &mut d.settings;
    let own = s.saved.devices.entry(l.id.clone()).or_default();
    own.name = name;
    let range = l.apply(&mut own.profile);
    if let Some(range) = range {
        put(s, RANGE, Val::Num(range as f64));
    }
    if matches!(l.goal, Goal::Left | Goal::Right) && s.tune().invert {
        put(s, INVERT, Val::Bool(false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "046d_c24f";
    fn desk() -> Desk {
        let mut d = Desk { settings: Settings::builtin(), ..Default::default() };
        d.settings.saved.wheel = ID.into();
        d
    }
    fn measure(d: &mut Desk, goal: Goal, from: f32, to: f32) {
        keep(d, &Learned { id: ID.into(), goal, axis: 0, from, to }, "Wheel".into());
    }
    #[test]
    fn whoever_measures_left_and_right_steers_the_right_way_round() {
        for everywhere in [false, true] {
            let mut d = desk();
            if everywhere {
                d.settings.saved.values.insert(INVERT.into(), Val::Bool(true));
            } else {
                d.settings.set(INVERT, Val::Bool(true)).unwrap();
            }
            measure(&mut d, Goal::Pedal(skald_core::input::wheel::Role::Brake), 1.0, 0.0);
            assert!(d.settings.tune().invert, "a pedal says nothing about the wheel");
            measure(&mut d, Goal::Left, 0.5, 0.9);
            measure(&mut d, Goal::Right, 0.9, 0.1);
            assert!(!d.settings.tune().invert);
            let t = d.settings.profile(ID).steer.unwrap();
            assert_eq!((t.left, t.right), (0.9, 0.1));
            d.settings.set(INVERT, Val::Bool(true)).unwrap();
            assert!(d.settings.tune().invert, "the player may still turn it round");
        }
    }
    #[test]
    fn the_usual_range_counts_when_it_was_measured() {
        let mut d = desk();
        d.settings.saved.values.insert(RANGE.into(), Val::Num(270.0));
        measure(&mut d, Goal::Quarter, 0.5, 0.6);
        assert_eq!(d.settings.tune().range, 900.0);
    }
}
