use glam::Vec2;

const STILL: f32 = 28.0;
const NOTCH: f32 = 70.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Open,
    Drags,
    Scrolls,
}
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    from: Vec2,
    way: Way,
}
impl Finger {
    pub fn new(at: Vec2) -> Self {
        Self { from: at, way: Way::Open }
    }
    pub fn moves(&mut self, at: Vec2, menu: bool) -> f32 {
        let by = at - self.from;
        if self.way == Way::Open && by.length() > STILL {
            self.way = if menu && by.y.abs() > by.x.abs() { Way::Scrolls } else { Way::Drags };
        }
        if self.way != Way::Scrolls {
            return 0.0;
        }
        let notches = (by.y / NOTCH).trunc();
        self.from.y += notches * NOTCH;
        notches
    }
    pub fn drags(&self) -> bool {
        self.way == Way::Drags
    }
    pub fn is_tap(&self) -> bool {
        self.way == Way::Open
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tap_a_pull_and_a_swipe_are_told_apart() {
        let from = Vec2::new(500.0, 500.0);
        let after = |steps: &[[f32; 2]], menu: bool| {
            let mut f = Finger::new(from);
            let wheel: f32 = steps.iter().map(|s| f.moves(from + Vec2::from(*s), menu)).sum();
            (f.is_tap(), f.drags(), wheel)
        };
        assert_eq!(after(&[[5.0, -12.0]], true), (true, false, 0.0));
        assert_eq!(after(&[[40.0, 10.0], [90.0, 300.0]], true), (false, true, 0.0));
        assert_eq!(after(&[[0.0, -40.0], [3.0, -150.0], [3.0, -215.0]], true), (false, false, -3.0));
        assert_eq!(after(&[[0.0, -40.0], [3.0, -150.0]], false), (false, true, 0.0));
    }
}
