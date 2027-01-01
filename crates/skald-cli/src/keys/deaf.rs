use super::{Bind, Keys};
use skald_core::input::Device;
use std::collections::HashSet;

impl Keys {
    pub(super) fn binds(&self) -> impl Iterator<Item = &Bind> {
        self.map.binds.iter().filter(|b| !self.deaf.has(b.device, &b.key))
    }
    pub(super) fn pulled(&self, taps: &HashSet<String>, d: Device, key: &str) -> f32 {
        match d {
            Device::Keys => (self.held.contains(key) || taps.contains(key)) as u32 as f32,
            Device::Pad => self.pads.value(key),
            Device::Wheel => self.steering.rig.value(key),
        }
    }
    pub(super) fn deafen(&mut self, taps: &HashSet<String>, heard: Option<(Device, String)>) {
        let mut deaf = std::mem::take(&mut self.deaf);
        let binds = self.map.binds.iter().map(|b| (b.device, &b.key[..]));
        deaf.hear(binds, heard, |d, k| self.pulled(taps, d, k));
        self.deaf = deaf;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::{
        input::{
            Input,
            wheel::{Found, Kind, Raw},
        },
        settings::Settings,
    };
    fn ok(i: &Input, s: &Settings) -> bool {
        i.down & s.actions.bit("menu_ok").unwrap() != 0
    }
    #[test]
    fn a_button_of_a_wheel_that_was_listened_for_does_nothing_until_it_is_let_go() {
        let (mut k, s) = (Keys::default(), Settings::builtin());
        let found = Found::new(0x046d, 0xc24f, "Wheel", Kind::Wheel).with(&[0, 1, 5, 6], 24, false);
        let mut now = 0.0;
        let mut frame = |k: &mut Keys, down: bool| {
            let mut raw = Raw::default();
            [1, 5, 6].into_iter().for_each(|a| raw.axes[a] = 1.0);
            raw.press(0, down);
            now += 1.0;
            k.steering.rig.see(&[(found.clone(), raw)], false, now);
            ok(&k.take(0.016, &s, false), &s)
        };
        assert!(!frame(&mut k, false));
        k.listen = Some(Device::Wheel);
        assert!(!frame(&mut k, true));
        assert_eq!(k.heard.take().as_deref(), Some("Button1"));
        assert!(!frame(&mut k, true) && !frame(&mut k, true) && !frame(&mut k, false));
        assert!(frame(&mut k, true), "the next press counts again");
    }
    #[test]
    fn a_button_of_a_gamepad_that_was_listened_for_does_nothing_until_it_is_let_go() {
        let (mut k, s) = (Keys::default(), Settings::builtin());
        k.listen = Some(Device::Pad);
        k.pads.held.extend(["South".to_string(), "DPadUp".to_string()]);
        k.pads.seen.push("South".into());
        for _ in 0..3 {
            let i = k.take(0.016, &s, false);
            assert!(!ok(&i, &s) && i.mv.y == 0.0, "{i:?}");
        }
        assert_eq!(k.heard.take().as_deref(), Some("South"));
        k.pads.held.remove("South");
        assert!(!ok(&k.take(0.016, &s, false), &s));
        k.pads.held.insert("South".into());
        let i = k.take(0.016, &s, false);
        assert!(ok(&i, &s) && i.mv.y == 0.0);
        k.pads.held.clear();
        k.take(0.016, &s, false);
        k.pads.held.insert("DPadUp".into());
        assert_eq!(k.take(0.016, &s, false).mv.y, 1.0);
    }
}
