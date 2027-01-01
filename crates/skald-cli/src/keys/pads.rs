use gilrs::{
    Axis, Button, EventType, Gamepad, GamepadId, Gilrs,
    ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Replay, Ticks},
};
use glam::Vec2;
use skald_core::{input::Deaf, settings::Rumble};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

const SONY: u16 = 0x054c;
const TILT: f32 = 0.5;

pub struct Pads {
    all: Option<Gilrs>,
    pub held: HashSet<String>,
    taps: HashSet<String>,
    pub seen: Vec<String>,
    pub used: bool,
    latest: Option<GamepadId>,
    pub playstation: bool,
    seats: [Option<GamepadId>; 4],
    pub kept: Option<usize>,
    others: HashSet<GamepadId>,
    fresh: Vec<(GamepadId, String)>,
    running: Vec<(Effect, Instant)>,
}
impl Default for Pads {
    fn default() -> Self {
        let all = if cfg!(test) { None } else { open() };
        Self {
            all,
            held: HashSet::new(),
            taps: HashSet::new(),
            seen: vec![],
            used: false,
            latest: None,
            playstation: false,
            seats: [None; 4],
            kept: None,
            others: HashSet::new(),
            fresh: vec![],
            running: vec![],
        }
    }
}
fn open() -> Option<Gilrs> {
    Gilrs::new().map_err(|e| log::warn!("Gamepads are not available: {e}")).ok()
}
impl Pads {
    pub fn keep(&mut self, on: bool) {
        let free = || self.seats.iter().position(Option::is_none);
        self.kept = if on { self.kept.or_else(free) } else { None };
    }
    pub fn poll(&mut self, claimed: impl Fn(Option<u16>, Option<u16>) -> bool) {
        self.used = false;
        self.taps.clear();
        self.fresh.clear();
        let Some(g) = &mut self.all else { return };
        let taken = g.gamepads().filter(|(_, p)| claimed(p.vendor_id(), p.product_id()));
        self.others = taken.map(|(id, _)| id).collect();
        self.seats.iter_mut().filter(|s| s.is_some_and(|s| self.others.contains(&s))).for_each(|s| *s = None);
        while let Some(e) = g.next_event() {
            let EventType::ButtonPressed(b, _) = e.event else { continue };
            if self.others.contains(&e.id) {
                continue;
            }
            (self.used, self.latest) = (true, Some(e.id));
            let p = g.gamepad(e.id);
            let name = p.name().to_lowercase();
            let sony = ["dualsense", "dualshock", "playstation", "ps4", "ps5"].iter().any(|n| name.contains(n));
            self.playstation = p.vendor_id() == Some(SONY) || sony;
            if b != Button::Unknown {
                self.taps.insert(format!("{b:?}"));
                self.fresh.push((e.id, format!("{b:?}")));
            }
        }
        for (id, _) in g.gamepads() {
            if self.seats.contains(&Some(id)) || self.others.contains(&id) {
                continue;
            }
            let free = |s: &Option<GamepadId>| s.is_none_or(|s| !g.gamepad(s).is_connected());
            if let Some((_, s)) = self.seats.iter_mut().enumerate().find(|(k, s)| self.kept != Some(*k) && free(s)) {
                *s = Some(id);
            }
        }
        let before = std::mem::take(&mut self.held);
        for (_, p) in g.gamepads().filter(|(id, _)| !self.others.contains(id)) {
            for b in BUTTONS.iter().filter(|b| p.is_pressed(**b)) {
                self.held.insert(format!("{b:?}"));
            }
            for (side, x, y) in SIDES {
                let v = Vec2::new(p.value(x), p.value(y));
                for (name, k) in [("Up", v.y), ("Down", -v.y), ("Right", v.x), ("Left", -v.x)] {
                    if k > TILT {
                        self.held.insert(format!("{side}Stick{name}"));
                    }
                }
            }
        }
        self.seen.extend(self.held.union(&self.taps).filter(|n| !before.contains(*n)).cloned());
        let n = self.seen.len().saturating_sub(4);
        self.seen.drain(..n);
        self.running.retain(|r| r.1 > Instant::now());
    }
    fn own(&self) -> impl Iterator<Item = (GamepadId, Gamepad<'_>)> {
        let all = self.all.iter().flat_map(|g| g.gamepads());
        all.filter(|(id, _)| !self.others.contains(id))
    }
    pub fn value(&self, name: &str) -> f32 {
        let trigger = match name {
            "LeftTrigger2" => Some(Button::LeftTrigger2),
            "RightTrigger2" => Some(Button::RightTrigger2),
            _ => None,
        };
        let pulled = |b| {
            let all = self.own();
            all.filter_map(|(_, p)| Some(p.button_data(b)?.value())).fold(0.0, f32::max)
        };
        let on = (self.held.contains(name) || self.taps.contains(name)) as u32 as f32;
        match trigger.map(pulled) {
            Some(v) if v > 0.02 => v.max(on * 0.51),
            _ => on,
        }
    }
    pub fn name(&self) -> String {
        let used = self.own().find(|(id, _)| Some(*id) == self.latest);
        used.or_else(|| self.own().next()).map(|(_, p)| p.name().to_string()).unwrap_or_default()
    }
    pub fn raw(&self) -> [Vec2; 2] {
        self.sticks(&Deaf::default())
    }
    pub fn sticks(&self, deaf: &Deaf) -> [Vec2; 2] {
        let far = |x, y| {
            let all = self.own();
            let v = all.map(|(_, p)| Vec2::new(p.value(x), p.value(y)));
            v.fold(Vec2::ZERO, |a, b| if b.length() > a.length() { b } else { a })
        };
        SIDES.map(|(side, x, y)| if deaf.stick(&format!("{side}Stick")) { Vec2::ZERO } else { far(x, y) })
    }
    pub fn rumble(&mut self, r: &Rumble, k: f32) {
        let Some(g) = &mut self.all else { return };
        let one = r.pad.map(|k| self.seats[k as usize % 4]);
        let mine = |id: GamepadId| one.is_none_or(|o| o == Some(id)) && !self.others.contains(&id);
        let ids: Vec<_> = g.gamepads().filter(|(id, p)| mine(*id) && p.is_ff_supported()).map(|(id, _)| id).collect();
        if ids.is_empty() || k * r.strong.max(r.weak) < 0.01 {
            return;
        }
        let power = |v: f32| (v.clamp(0.0, 1.0) * k * 65535.0) as u16;
        let kinds =
            [BaseEffectType::Strong { magnitude: power(r.strong) }, BaseEffectType::Weak { magnitude: power(r.weak) }];
        let time = Ticks::from_ms((r.secs * 1000.0) as u32);
        let scheduling = Replay { play_for: time, with_delay: Ticks::from_ms(600_000), ..Default::default() };
        let mut b = EffectBuilder::new();
        for kind in kinds {
            b.add_effect(BaseEffect { kind, scheduling, ..Default::default() });
        }
        match b.gamepads(&ids).finish(g).and_then(|e| e.play().map(|_| e)) {
            Ok(e) => self.running.push((e, Instant::now() + Duration::from_secs_f32(r.secs + 0.05))),
            Err(e) => log::debug!("Vibration: {e}"),
        }
        let n = self.running.len().saturating_sub(8);
        self.running.drain(..n);
    }
}
impl Pads {
    pub fn names(&self, wheel: String) -> [String; 4] {
        let name = |id| self.all.as_ref().map(|g| g.gamepad(id).name().to_string());
        let mut all = self.seats.map(|s| s.and_then(name).unwrap_or_default());
        self.kept.into_iter().for_each(|k| all[k] = wheel.clone());
        all
    }
    pub fn one(&self, k: usize, deaf: &Deaf) -> Option<(impl Fn(&str) -> f32 + '_, [Vec2; 2])> {
        let (id, g) = (self.seats[k]?, self.all.as_ref()?);
        let p = g.gamepad(id);
        if !p.is_connected() {
            return None;
        }
        let stick = |(side, x, y): (&str, Axis, Axis)| {
            if deaf.stick(&format!("{side}Stick")) { Vec2::ZERO } else { Vec2::new(p.value(x), p.value(y)) }
        };
        let sticks = SIDES.map(stick);
        let value = move |name: &str| {
            for (i, side) in ["LeftStick", "RightStick"].iter().enumerate() {
                if let Some(way) = name.strip_prefix(side) {
                    let v = sticks[i];
                    let k = match way {
                        "Up" => v.y,
                        "Down" => -v.y,
                        "Right" => v.x,
                        _ => -v.x,
                    };
                    return (k > TILT) as u32 as f32;
                }
            }
            let Some(b) = BUTTONS.iter().find(|b| format!("{b:?}") == name) else { return 0.0 };
            let tap = self.fresh.iter().any(|f| f.0 == id && f.1 == name);
            let on = (p.is_pressed(*b) || tap) as u32 as f32;
            match b {
                Button::LeftTrigger2 | Button::RightTrigger2 => {
                    p.button_data(*b).map_or(on, |d| d.value().max(on * 0.51))
                }
                _ => on,
            }
        };
        Some((value, sticks))
    }
}
const SIDES: [(&str, Axis, Axis); 2] =
    [("Left", Axis::LeftStickX, Axis::LeftStickY), ("Right", Axis::RightStickX, Axis::RightStickY)];
const BUTTONS: [Button; 17] = [
    Button::South,
    Button::East,
    Button::North,
    Button::West,
    Button::LeftTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger,
    Button::RightTrigger2,
    Button::Select,
    Button::Start,
    Button::Mode,
    Button::LeftThumb,
    Button::RightThumb,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
];
