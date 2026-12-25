use glam::Vec3;

const TIME: f32 = 1.5;
const MOST: f32 = 300.0;
const LEAST: f32 = 6.0;
const JUMP: f32 = 400.0;

#[derive(Default)]
pub struct Ahead {
    last: Option<Vec3>,
    speed: Vec3,
}
impl Ahead {
    pub fn step(&mut self, eye: Vec3, dt: f32, cut: bool) {
        let last = self.last.replace(eye).filter(|_| !cut);
        let new = last.map(|l| (eye - l) / dt.max(1e-3)).filter(|v| v.length() < JUMP);
        self.speed = new.map_or(Vec3::ZERO, |v| self.speed + (v - self.speed) * (dt * 4.0).min(1.0));
    }
    pub fn point(&self) -> Option<Vec3> {
        let way = (self.speed * TIME).clamp_length_max(MOST);
        self.last.filter(|_| way.length() > LEAST).map(|l| l + way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_is_fast_is_expected() {
        let run = |speed: f32| {
            let mut a = Ahead::default();
            (0..120).for_each(|k| a.step(Vec3::X * speed * k as f32 / 60.0, 1.0 / 60.0, false));
            a
        };
        assert!(run(2.0).point().is_none(), "walking");
        let mut fast = run(60.0);
        let x = fast.point().unwrap().x;
        assert!((195.0..=209.0).contains(&x), "{x}");
        assert!(run(399.0).point().unwrap().x < 1200.0);
        fast.step(Vec3::ZERO, 1.0 / 60.0, true);
        assert!(fast.point().is_none(), "after a cut nobody is on the way");
        let mut far = run(60.0);
        far.step(Vec3::X * 5000.0, 1.0 / 60.0, false);
        assert!(far.point().is_none(), "nor after a jump");
    }
}
