use super::Device;
use std::collections::HashSet;

const LET_GO: f32 = 0.25;

#[derive(Clone, Debug, Default)]
pub struct Deaf(HashSet<(Device, String)>);
impl Deaf {
    pub fn has(&self, d: Device, key: &str) -> bool {
        self.0.iter().any(|(on, k)| *on == d && k == key)
    }
    pub fn stick(&self, side: &str) -> bool {
        self.0.iter().any(|(on, k)| *on == Device::Pad && k.starts_with(side))
    }
    pub fn hear<'a>(
        &mut self,
        binds: impl Iterator<Item = (Device, &'a str)>,
        heard: Option<(Device, String)>,
        pulled: impl Fn(Device, &str) -> f32,
    ) {
        self.0.retain(|(d, k)| pulled(*d, k) > LET_GO);
        let Some((d, name)) = heard else { return };
        let held = binds.filter(|b| b.0 == d && pulled(d, b.1) > 0.5);
        self.0.extend(held.map(|b| (d, b.1.to_string())));
        self.0.insert((d, name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stick_is_deaf_as_a_whole() {
        let mut d = Deaf::default();
        d.hear([].into_iter(), Some((Device::Pad, "LeftStickUp".into())), |_, _| 1.0);
        assert!(d.stick("LeftStick") && !d.stick("RightStick") && !d.has(Device::Wheel, "LeftStickUp"));
        d.hear([].into_iter(), None, |_, _| 0.3);
        assert!(d.has(Device::Pad, "LeftStickUp"));
        d.hear([].into_iter(), None, |_, _| 0.1);
        assert!(!d.stick("LeftStick"));
    }
}
