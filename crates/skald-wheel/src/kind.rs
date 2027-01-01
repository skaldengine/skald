use crate::{AXES, Fit, Found};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Wheel,
    Pedals,
    Handbrake,
    Shifter,
}
impl Kind {
    pub fn name(self) -> &'static str {
        ["wheel", "pedals", "handbrake", "shifter"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Steer,
    Throttle,
    Brake,
    Clutch,
    Handbrake,
}
impl Role {
    pub const PEDALS: [Self; 4] = [Self::Throttle, Self::Brake, Self::Clutch, Self::Handbrake];
    pub fn name(self) -> &'static str {
        ["Steer", "Throttle", "Brake", "Clutch", "Handbrake"][self as usize]
    }
}

const WHEELS: [(u16, &[u16]); 14] = [
    (0x0079, &[0x1864]),
    (0x044f, &[0xb655, 0xb65d, 0xb65e, 0xb664, 0xb669, 0xb66d, 0xb66e, 0xb66f, 0xb677, 0xb67f, 0xb691, 0xb692, 0xb696]),
    (0x045b, &[0x59d7]),
    (
        0x046d,
        &[
            0xc24f, 0xc260, 0xc261, 0xc262, 0xc266, 0xc267, 0xc268, 0xc269, 0xc26d, 0xc26e, 0xc272, 0xc294, 0xc295,
            0xc298, 0xc299, 0xc29a, 0xc29b, 0xca03,
        ],
    ),
    (0x0483, &[0x0522, 0xa355]),
    (0x0583, &[0xa132, 0xa133, 0xa202, 0xb002, 0xb005, 0xb008, 0xb009, 0xb018]),
    (0x0eb7, &[0x0001, 0x0004, 0x0005, 0x0006, 0x0007, 0x0011, 0x0020, 0x0197, 0x038e, 0x0e03]),
    (0x11ff, &[0x0511, 0x2141]),
    (0x1209, &[0xffb0]),
    (0x16d0, &[0x0d5a, 0x0d5f, 0x0d60, 0x0d61]),
    (0x2433, &[0xf300, 0xf301, 0xf303, 0xf306]),
    (0x3416, &[0x0301, 0x0302]),
    (0x346e, &[0x0000, 0x0002, 0x0004, 0x0005, 0x0006, 0x0010, 0x0012, 0x0014, 0x0015, 0x0016]),
    (0x36e6, &[0x400f]),
];

pub fn recognise(vendor: u16, product: u16, name: &str) -> Option<Kind> {
    if WHEELS.iter().any(|w| w.0 == vendor && w.1.contains(&product)) {
        return Some(Kind::Wheel);
    }
    let name = name.to_lowercase();
    let says = |all: &[&str]| all.iter().any(|w| name.contains(w));
    if says(&["handbrake", "hand brake"]) {
        return Some(Kind::Handbrake);
    }
    if says(&["shifter", "gear shift", "gearshift"]) {
        return Some(Kind::Shifter);
    }
    if says(&["pedal"]) && !says(&["rudder"]) {
        return Some(Kind::Pedals);
    }
    says(&["racing wheel", "steering wheel", "wheel base", "wheelbase"]).then_some(Kind::Wheel)
}

pub fn claim(kind: u32, usage: (u16, u16), vendor: u16, product: u16, name: &str) -> Option<Kind> {
    let listed = recognise(vendor, product, "");
    let low = name.to_lowercase();
    let pad = kind & 0xff == 21 || usage == (1, 5) || low.contains("gamepad") || low.contains("joypad");
    if listed.is_some() || pad {
        return listed;
    }
    match (kind & 0xff, kind >> 8 & 0xff) {
        (22, _) => recognise(vendor, product, name).or(Some(Kind::Wheel)),
        (28, 6 | 7) => Some(Kind::Shifter),
        (28, 10..=12) => Some(Kind::Pedals),
        _ => recognise(vendor, product, name),
    }
}

const THRUSTMASTER: u16 = 0x044f;

pub(crate) fn places(f: &Found) -> Vec<(Role, usize)> {
    let mut out: Vec<(Role, usize)> = (0..AXES).filter_map(|k| Some((f.says[k]?, k))).collect();
    let mut offer = |role: Role, k: usize| {
        if k < AXES && f.axes[k] && !out.iter().any(|o| o.0 == role || o.1 == k) {
            out.push((role, k));
        }
    };
    let usual = if f.vendor == THRUSTMASTER { [5, 1, 6] } else { [1, 5, 6] };
    let pedals = [Role::Throttle, Role::Brake, Role::Clutch];
    match f.kind {
        Kind::Wheel => {
            offer(Role::Steer, 0);
            pedals.into_iter().zip(usual).for_each(|(r, k)| offer(r, k));
        }
        Kind::Pedals if f.axes[1] && f.axes[5] => pedals.into_iter().zip(usual).for_each(|(r, k)| offer(r, k)),
        Kind::Pedals => {
            let there = (0..AXES).filter(|k| f.axes[*k]);
            pedals.into_iter().zip(there).for_each(|(r, k)| offer(r, k));
        }
        Kind::Handbrake => offer(Role::Handbrake, (0..AXES).find(|k| f.axes[*k]).unwrap_or(AXES)),
        Kind::Shifter => {}
    }
    out
}
pub(crate) fn shared(f: &Found) -> Option<[(Role, Fit); 2]> {
    let k = places(f).iter().find(|p| p.0 == Role::Throttle)?.1;
    let half = |full| Fit { axis: k, rest: 0.5, full };
    f.combined.then(|| [(Role::Throttle, half(0.0)), (Role::Brake, half(1.0))])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn devices_are_told_apart() {
        assert_eq!(recognise(0x046d, 0xc24f, ""), Some(Kind::Wheel));
        assert_eq!(recognise(0x1234, 1, "Sim Pedals Sprint"), Some(Kind::Pedals));
        assert_eq!(recognise(0x1234, 1, "USB Handbrake"), Some(Kind::Handbrake));
        assert_eq!(recognise(0x1234, 1, "TH8A Shifter"), Some(Kind::Shifter));
        for other in ["Xbox Controller", "Rudder Pedals", "Wireless Controller", "Flight Stick", "Mouse wheel"] {
            assert_eq!(recognise(0x1234, 1, other), None, "{other}");
        }
        assert_eq!(recognise(0x046d, 0xc21d, "Gamepad F310"), None);
    }
    #[test]
    fn a_gamepad_is_never_taken() {
        for usage in [(1, 5), (1, 4)] {
            assert_eq!(claim(21, usage, 0x045e, 0x0b13, "Racing Wheel Controller"), None);
        }
        assert_eq!(claim(22, (1, 5), 0x045e, 0x0b13, "Xbox Wireless Controller"), None);
        assert_eq!(claim(20, (1, 4), 1, 1, "Flight Stick"), None);
        assert_eq!(claim(22, (1, 4), 1, 1, "Unknown"), Some(Kind::Wheel));
        assert_eq!(claim(22 | 2 << 8, (1, 4), 1, 1, "Handbrake"), Some(Kind::Handbrake));
        assert_eq!(claim(28 | 12 << 8, (1, 4), 1, 1, "Unknown"), Some(Kind::Pedals));
        assert_eq!(claim(21, (1, 5), 0x046d, 0xc24f, "Listed"), Some(Kind::Wheel));
    }
    #[test]
    fn the_list_of_wheels_has_no_row_twice() {
        let mut all: Vec<u16> = WHEELS.iter().map(|w| w.0).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), WHEELS.len());
    }
    #[test]
    fn pedals_are_where_the_maker_put_them() {
        let wheel = |vendor| places(&Found::new(vendor, 1, "", Kind::Wheel).with(&[0, 1, 5, 6], 20, true));
        let at = |all: &[(Role, usize)], r| all.iter().find(|p| p.0 == r).map(|p| p.1);
        let (a, b) = (wheel(0x046d), wheel(THRUSTMASTER));
        assert_eq!((at(&a, Role::Throttle), at(&a, Role::Brake), at(&a, Role::Clutch)), (Some(1), Some(5), Some(6)));
        assert_eq!((at(&b, Role::Throttle), at(&b, Role::Brake), at(&b, Role::Steer)), (Some(5), Some(1), Some(0)));
    }
    #[test]
    fn what_a_device_says_about_an_axis_counts_first() {
        let mut f = Found::new(1, 1, "", Kind::Wheel).with(&[0, 1, 2, 5], 8, true);
        f.says[1] = Some(Role::Brake);
        f.says[2] = Some(Role::Throttle);
        let all = places(&f);
        assert!(all.contains(&(Role::Brake, 1)) && all.contains(&(Role::Throttle, 2)) && all.len() == 3, "{all:?}");
    }
    #[test]
    fn a_handbrake_and_loose_pedals_take_the_axes_they_have() {
        let hand = places(&Found::new(1, 1, "", Kind::Handbrake).with(&[3], 1, false));
        assert_eq!(hand, [(Role::Handbrake, 3)]);
        let feet = places(&Found::new(1, 1, "", Kind::Pedals).with(&[0, 2, 3], 0, false));
        assert_eq!(feet, [(Role::Throttle, 0), (Role::Brake, 2), (Role::Clutch, 3)]);
    }
}
