use crate::{Found, Kind, Raw, Role};

const PEDALS: [usize; 4] = [1, 5, 6, 7];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub degrees: f32,
    pub pedals: [f32; 4],
    pub buttons: u128,
    pub hat: Option<f32>,
}
impl Hold {
    pub fn device(name: &str, force: bool) -> Found {
        let mix = |h: u32, b: u8| (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        let h = name.bytes().fold(0x811c_9dc5, mix);
        let mut found = Found::new(0, (h ^ h >> 16) as u16, name, Kind::Wheel).with(&[0], 128, force);
        PEDALS.iter().for_each(|k| found.axes[*k] = true);
        found.says[PEDALS[3]] = Some(Role::Handbrake);
        found
    }
    pub fn raw(&self, range: f32) -> Raw {
        let mut raw = Raw { buttons: self.buttons, hat: self.hat, ..Default::default() };
        raw.axes[0] = (0.5 + self.degrees / range.max(1.0)).clamp(0.0, 1.0);
        PEDALS.iter().zip(self.pedals).for_each(|(k, p)| raw.axes[*k] = 1.0 - p.clamp(0.0, 1.0));
        raw
    }
}
