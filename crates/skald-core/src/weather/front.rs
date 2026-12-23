//! Die Wolkenfront am ganzen Himmel. Sie zieht auch dann ohne Sprung weiter, wenn mitten im Übergang ein anderes Wetter
//! gewünscht wird: Vor ihr bleibt alles, wie es war, hinter ihr verwandeln sich die Wolken in die neuen.
use super::Lage;
use glam::Vec4;
use skald_scene::weather::smooth;

/// Halbe Breite der Front in Metern
pub const WIDTH: f32 = 2600.0;
/// Hier beginnt und endet ihr Weg. Dahinter verschwinden Wolken im Dunst
const FAR: f32 = 60_000.0;
/// So schnell ist sie nah der Kamera: Meter je halbem Übergang, vorher und nachher
const NEAR: [f32; 2] = [15_000.0, 26_000.0];

#[derive(Clone, Copy, Default)]
pub struct Clouds {
    before: Vec4,
    /// Hinter der Front, als zuletzt ein Wetter begann. Von da werden sie zu denen der Lage, die kommt
    behind: Vec4,
    /// So weit war die Front damals schon, 0 bis 1
    start: f32,
}
impl Clouds {
    /// Überall dasselbe
    pub fn new(l: &Lage) -> Self {
        let all = l.clouds_gpu().into();
        Self { before: all, behind: all, start: 0.0 }
    }
    fn go(&self, to: &Lage, mix: f32) -> (Vec4, f32) {
        let behind = self.behind.lerp(to.clouds_gpu().into(), smooth(0.25, 0.85, mix));
        (behind, self.start + (1.0 - self.start) * mix)
    }
    /// Statt `old`, das bis `mix` gekommen ist, kommt jetzt `new`
    pub fn turn(&mut self, old: &Lage, new: &Lage, mix: f32) {
        if mix >= 1.0 {
            *self = Self { before: old.clouds_gpu().into(), behind: new.clouds_gpu().into(), start: 0.0 };
        } else {
            (self.behind, self.start) = self.go(old, mix);
        }
    }
    /// Wolken vor und hinter der Front, und wie weit sie an der Kamera vorbei ist, in Metern
    pub fn at(&self, to: &Lage, mix: f32) -> (Vec4, Vec4, f32) {
        let (behind, way) = self.go(to, mix);
        let u = way * 2.0 - 1.0;
        let near = NEAR[(u > 0.0) as usize];
        (self.before, behind, u * (near + (FAR - near) * u.powi(4)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sky(clouds: f32) -> Lage {
        Lage { clouds, ..Lage::default() }
    }
    #[test]
    fn a_new_wish_does_not_change_the_sky_at_once() {
        let (fair, storm, snow) = (sky(0.4), sky(0.9), sky(0.7));
        for mix in [0.0, 0.2, 0.5, 0.7, 0.99] {
            let mut c = Clouds::new(&fair);
            c.turn(&fair, &storm, 1.0);
            let was = c.at(&storm, mix);
            c.turn(&storm, &snow, mix);
            let now = c.at(&snow, 0.0);
            assert!(was.0 == now.0 && was.1.distance(now.1) < 1e-5 && (was.2 - now.2).abs() < 1.0, "{was:?} {now:?}");
            assert!((c.at(&snow, 1.0).1.x - 0.7).abs() < 1e-5);
        }
    }
    #[test]
    fn the_front_comes_from_afar_and_is_here_at_half_time() {
        let mut c = Clouds::new(&sky(0.0));
        c.turn(&sky(0.0), &sky(1.0), 1.0);
        let way = |mix: f32| c.at(&sky(1.0), mix).2;
        assert_eq!((way(0.0), way(0.5), way(1.0)), (-FAR, 0.0, FAR));
        assert!((1..=100).all(|i| way(i as f32 / 100.0) > way((i - 1) as f32 / 100.0)));
    }
}
