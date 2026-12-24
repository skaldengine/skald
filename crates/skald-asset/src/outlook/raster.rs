//! Dreiecke auf ein Raster zeichnen: um zu sehen, was vor wem steht, und um eine Textur zu malen.
use glam::{Vec2, Vec3};

/// Ruft `f` für jedes Feld, dessen Mitte im Dreieck liegt oder höchstens `slack` Felder daneben, mit den Anteilen der drei
/// Ecken und ob es wirklich darin liegt
pub(super) fn raster(p: [Vec2; 3], [w, h]: [usize; 2], slack: f32, mut f: impl FnMut(usize, usize, Vec3, bool)) {
    let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
    if area.abs() < 1e-9 || w == 0 || h == 0 {
        return;
    }
    let low = p[0].min(p[1]).min(p[2]) - slack - 0.5;
    let high = p[0].max(p[1]).max(p[2]) + slack - 0.5;
    if high.x < 0.0 || high.y < 0.0 || low.x > w as f32 || low.y > h as f32 {
        return;
    }
    let (x0, y0) = (low.x.ceil().max(0.0) as usize, low.y.ceil().max(0.0) as usize);
    let (x1, y1) = ((high.x.floor() as usize).min(w - 1), (high.y.floor() as usize).min(h - 1));
    // Höhe über der Seite, die der Ecke gegenüberliegt: Damit wird aus einem Anteil ein Abstand in Feldern
    let tall = [0, 1, 2].map(|k| area.abs() / p[(k + 1) % 3].distance(p[(k + 2) % 3]).max(1e-6));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let [a, b, d] = p.map(|q| q - c);
            let k = Vec3::new(b.perp_dot(d), d.perp_dot(a), a.perp_dot(b)) / area;
            if (0..3).any(|i| k[i] * tall[i] < -slack) {
                continue;
            }
            let inside = k.min_element() >= 0.0;
            let near = k.max(Vec3::ZERO);
            f(x, y, near / near.element_sum().max(1e-9), inside);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_halves_fill_a_square_once() {
        let c = [Vec2::ZERO, Vec2::new(8.0, 0.0), Vec2::new(8.0, 8.0), Vec2::new(0.0, 8.0)];
        let count = |slack: f32| {
            let mut n = [0; 64];
            for t in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                raster(t, [8, 8], slack, |x, y, k, inside| {
                    let at = t[0] * k.x + t[1] * k.y + t[2] * k.z;
                    let off = at.distance(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                    assert!(if inside { off < 1e-3 } else { off < 1.5 }, "{off}");
                    n[y * 8 + x] += 1;
                });
            }
            n
        };
        assert!(count(0.0).iter().all(|n| (1..3).contains(n)), "every cell belongs to one of them");
        assert!(count(0.75).iter().sum::<i32>() > count(0.0).iter().sum::<i32>());
    }
}
