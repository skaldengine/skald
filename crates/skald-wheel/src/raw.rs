use crate::{Kind, Role};

pub const AXES: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct Raw {
    pub axes: [f32; AXES],
    pub buttons: u128,
    pub hat: Option<f32>,
}
impl Default for Raw {
    fn default() -> Self {
        Self { axes: [0.5; AXES], buttons: 0, hat: None }
    }
}
impl Raw {
    pub fn button(&self, k: usize) -> bool {
        k < 128 && self.buttons >> k & 1 != 0
    }
    pub fn press(&mut self, k: usize, down: bool) {
        self.buttons = self.buttons & !(1 << k) | (down as u128) << k;
    }
    pub fn hat(&self) -> [bool; 4] {
        let Some(at) = self.hat else { return [false; 4] };
        [0.0f32, 180.0, 270.0, 90.0].map(|way| ((at - way + 540.0).rem_euclid(360.0) - 180.0).abs() < 60.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub id: String,
    pub vendor: u16,
    pub product: u16,
    pub name: String,
    pub kind: Kind,
    pub axes: [bool; AXES],
    pub says: [Option<Role>; AXES],
    pub buttons: usize,
    pub combined: bool,
    pub force: bool,
}
impl Found {
    pub fn new(vendor: u16, product: u16, name: &str, kind: Kind) -> Self {
        Self {
            id: format!("{vendor:04x}_{product:04x}"),
            vendor,
            product,
            name: name.into(),
            kind,
            axes: [false; AXES],
            says: [None; AXES],
            buttons: 0,
            combined: false,
            force: false,
        }
    }
    pub fn with(mut self, axes: &[usize], buttons: usize, force: bool) -> Self {
        axes.iter().for_each(|k| self.axes[*k] = true);
        (self.buttons, self.force) = (buttons, force);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hat_points_two_ways_at_a_corner() {
        let at = |hat| Raw { hat, ..Default::default() }.hat();
        assert_eq!(at(None), [false; 4]);
        assert_eq!(at(Some(0.0)), [true, false, false, false]);
        assert_eq!(at(Some(315.0)), [true, false, true, false]);
        assert_eq!(at(Some(135.0)), [false, true, false, true]);
    }
    #[test]
    fn buttons_go_down_and_up() {
        let mut r = Raw::default();
        r.press(3, true);
        r.press(127, true);
        r.press(3, false);
        assert_eq!((r.button(3), r.button(127), r.button(500)), (false, true, false));
    }
}
