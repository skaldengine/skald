//! Wie viel Himmel ein Punkt sieht: 1 = freie Ebene, 0 = Grund einer engen Schlucht.
use super::Field;
use glam::Vec2;

pub fn open_sky(f: &Field) -> Field {
    // Fein genug für Täler und Wände, mehr sieht niemand
    let small = if f.n > 520 { f.resized(513) } else { f.clone() };
    let mut out = small.like(vec![0.0; small.v.len()]);
    const DIRS: usize = 12;
    let dirs: [Vec2; DIRS] = std::array::from_fn(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / DIRS as f32));
    out.fill(|p, _| {
        let h = small.linear(p);
        let seen: f32 = dirs
            .iter()
            .map(|d| {
                let (mut r, mut up) = (small.step, 0.0f32);
                while r < 1600.0 {
                    up = up.max((small.linear(p + *d * r) - h) / r);
                    r *= 1.35;
                }
                // Anteil des Himmels über diesem Horizont, nach Kosinus gewichtet
                1.0 / (1.0 + up * up)
            })
            .sum();
        seen / DIRS as f32
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canyons_are_dark_and_plains_are_not() {
        let mut f = Field::around(400.0, 2.0);
        f.fill(|p, _| if p.x.abs() < 6.0 { -40.0 } else { 0.0 });
        let s = open_sky(&f);
        assert!(s.linear(Vec2::ZERO) < 0.35 && s.linear(Vec2::new(120.0, 0.0)) > 0.99);
    }
}
