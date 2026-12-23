//! Morgennebel: In klaren, stillen Nächten sammelt sich kalte Luft im Tal, und die Sonne löst sie wieder auf.
use super::{SkyDesc, astro::bodies};
use skald_scene::weather::smooth;

/// 0 bis 1. `wind`: m/s, `clouds`: Anteil des Himmels
pub fn mist(s: &SkyDesc, wind: f32, clouds: f32) -> f32 {
    let height = |time: f32| bodies(&SkyDesc { time, ..s.clone() }).sun.y;
    let now = height(s.time);
    // Abends beginnt er erst im Dunkeln, morgens hält er sich, bis die Sonne ins Tal scheint
    let rising = smooth(-0.03, 0.03, height(s.time + 0.5) - now);
    let deep = now.asin().to_degrees();
    let (evening, morning) = (0.5 * smooth(-1.0, -14.0, deep), smooth(28.0, 6.0, deep));
    (evening + (morning - evening) * rising) * smooth(6.0, 1.5, wind) * (1.0 - 0.7 * clouds.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(time: f32, wind: f32) -> f32 {
        mist(&SkyDesc { time, day: 100.0, ..SkyDesc::default() }, wind, 0.0)
    }
    #[test]
    fn mist_belongs_to_the_morning() {
        assert!(at(6.0, 1.0) > 0.9 && at(12.0, 1.0) == 0.0 && at(17.5, 1.0) < 0.05);
        assert!(at(6.0, 8.0) == 0.0);
        let steps = (0..480).map(|i| (at(i as f32 / 20.0, 1.0) - at((i + 1) as f32 / 20.0, 1.0)).abs());
        assert!(steps.fold(0.0, f32::max) < 0.08);
    }
}
