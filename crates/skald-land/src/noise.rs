//! Rauschen, aus dem Berge werden: Gradientenrauschen mit Ableitung, in Lagen, gefaltet zu Graten.
use glam::Vec2;

/// Zufallszahl zu einem Gitterpunkt
pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}
/// Mehrere unabhängige Zahlen aus einer
pub fn next(h: &mut u32) -> f32 {
    *h = h.wrapping_mul(0x9E37_79B1).wrapping_add(0x7F4A_7C15);
    let x = (*h ^ (*h >> 16)).wrapping_mul(0x85EB_CA6B);
    ((x ^ (x >> 13)) >> 8) as f32 / 16_777_216.0
}

const fn dirs() -> [[f32; 2]; 16] {
    const A: f32 = 0.923_879_5;
    const B: f32 = 0.382_683_43;
    const C: f32 = std::f32::consts::FRAC_1_SQRT_2;
    [
        [1.0, 0.0],
        [A, B],
        [C, C],
        [B, A],
        [0.0, 1.0],
        [-B, A],
        [-C, C],
        [-A, B],
        [-1.0, 0.0],
        [-A, -B],
        [-C, -C],
        [-B, -A],
        [0.0, -1.0],
        [B, -A],
        [C, -C],
        [A, -B],
    ]
}
const DIRS: [[f32; 2]; 16] = dirs();

/// Wert etwa in −1..1 und seine Ableitung
pub fn grad(p: Vec2, seed: u32) -> (f32, Vec2) {
    let c = p.floor();
    let (x, y) = (c.x as i32, c.y as i32);
    let f = p - c;
    let g = |i: i32, j: i32| Vec2::from(DIRS[(hash(x.wrapping_add(i), y.wrapping_add(j), seed) >> 7 & 15) as usize]);
    let (ga, gb, gc, gd) = (g(0, 0), g(1, 0), g(0, 1), g(1, 1));
    let va = ga.dot(f);
    let vb = gb.dot(f - Vec2::X);
    let vc = gc.dot(f - Vec2::Y);
    let vd = gd.dot(f - Vec2::ONE);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let k = va - vb - vc + vd;
    let v = va + u.x * (vb - va) + u.y * (vc - va) + u.x * u.y * k;
    let d = ga
        + (gb - ga) * u.x
        + (gc - ga) * u.y
        + (ga - gb - gc + gd) * (u.x * u.y)
        + du * (Vec2::new(u.y, u.x) * k + Vec2::new(vb - va, vc - va));
    (v * 1.55, d * 1.55)
}
/// Mehrere Lagen, jede halb so groß. `least`: Kleiner als das wird nichts (Wellenlänge, gleiche Einheit wie `p`)
pub fn fbm(p: Vec2, seed: u32, octaves: u32, rough: f32, least: f32) -> f32 {
    let (mut q, mut a, mut sum, mut all, mut size) = (p, 1.0, 0.0, 0.0, 1.0);
    for k in 0..octaves {
        all += a;
        let fade = fine(size, least);
        if fade > 0.0 {
            sum += grad(q, seed.wrapping_add(k * 131)).0 * a * fade;
        }
        q = turn(q) * 2.0;
        (a, size) = (a * rough, size * 0.5);
    }
    sum / all.max(1e-6)
}
/// Gebirge: gefaltetes Rauschen, dessen feine Lagen auf den Graten kräftig sind und in den Tälern ruhen. 0..1
pub fn ridges(p: Vec2, seed: u32, octaves: u32, sharp: f32, least: f32) -> f32 {
    let (mut q, mut a, mut sum, mut all, mut size) = (p, 1.0, 0.0, 0.0, 1.0);
    let (mut weight, mut slope) = (1.0f32, Vec2::ZERO);
    for k in 0..octaves {
        all += a;
        let fade = fine(size, least);
        if fade > 0.0 {
            let (v, d) = grad(q, seed.wrapping_add(k * 197));
            let r = 1.0 - v.abs().min(1.0);
            let r = r + (r * r - r) * sharp.clamp(0.0, 1.5);
            // Wo es schon steil ist, zählen feine Lagen weniger: Hänge bleiben Hänge, statt zu zerkrümeln
            // Auf einem Grat kehrt sich das Gefälle um. Schlagartig gäbe es dort eine Stufe
            slope += d * -v / (v * v + 0.02).sqrt() * 0.55;
            sum += r * a * weight * fade / (1.0 + slope.length_squared() * 0.35);
            weight = (r * 1.6).clamp(0.0, 1.0);
        }
        q = turn(q) * 2.0;
        (a, size) = (a * 0.5, size * 0.5);
    }
    sum / all.max(1e-6)
}
/// Rinnen und Rippen, die einen Hang hinunterlaufen, −1 = Rinne, 1 = Rippe. `g`: Gefälle in Höhe je Einheit von `p`,
/// `tall`: Wie hoch die gröbste Lage steht. Jede Lage folgt dem Hang samt den Rippen der gröberen, deshalb laufen feine
/// Rinnen schräg in die großen
pub fn ribs(p: Vec2, g: Vec2, tall: f32, seed: u32, octaves: u32, least: f32) -> f32 {
    let (mut q, mut g, mut a, mut sum, mut all, mut size) = (p, g, 1.0, 0.0, 0.0, 1.0);
    for k in 0..octaves {
        all += a;
        let fade = fine(size, least);
        if fade > 0.0 {
            let across = g.perp().normalize_or(Vec2::X);
            let (v, turn) = stripes(q, across, seed.wrapping_add(k * 173));
            sum += v * a * fade;
            g += across * (turn * std::f32::consts::TAU / size * tall * 0.5 * a);
        }
        (q, a, size) = (q * 2.1 + 11.3, a * 0.5, size / 2.1);
    }
    sum / all.max(1e-6)
}
/// Streifen quer zu `across`, einer je Einheit, die ihre Richtung ändern dürfen: In jeder Zelle liegt eine eigene Welle,
/// und wo sie sich überdecken, einigen sie sich auf eine Phase. Dazu, wie steil sie gerade fällt
fn stripes(p: Vec2, across: Vec2, seed: u32) -> (f32, f32) {
    let c = p.floor();
    let (x, y, f) = (c.x as i32, c.y as i32, p - c);
    let mut wave = Vec2::ZERO;
    for j in -1..=1 {
        for i in -1..=1 {
            let mut h = hash(x.wrapping_add(i), y.wrapping_add(j), seed);
            let d = f - Vec2::new(i as f32 + next(&mut h), j as f32 + next(&mut h));
            let w = (1.0 - d.length_squared()).max(0.0);
            wave += Vec2::from_angle(d.dot(across) * std::f32::consts::TAU) * (w * w);
        }
    }
    // Wo sich die Wellen aufheben, ist der Hang glatt
    let wave = wave / wave.length().max(0.12);
    (wave.x, -wave.y)
}
/// Lagen, die feiner sind, als das Gitter fassen kann, blenden aus
fn fine(size: f32, least: f32) -> f32 {
    ((size / least.max(1e-9)) - 1.0).clamp(0.0, 1.0)
}
/// Jede Lage gedreht, sonst fallen ihre Gitter aufeinander
fn turn(p: Vec2) -> Vec2 {
    Vec2::new(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) + 19.7
}
/// Weiche Stufe
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slope_matches_the_value() {
        for k in 0..200 {
            let p = Vec2::new(k as f32 * 0.37 - 20.0, k as f32 * -0.83 + 3.0);
            let (_, d) = grad(p, 9);
            let e = 1e-2;
            let n = |x: f32, y: f32| grad(p + Vec2::new(x, y), 9).0;
            let m = Vec2::new(n(e, 0.0) - n(-e, 0.0), n(0.0, e) - n(0.0, -e)) / (2.0 * e);
            assert!((d - m).length() < 0.02, "{p} {d} {m}");
        }
    }
    #[test]
    fn mountains_have_no_steps() {
        let at = |k: i32| ridges(Vec2::new(k as f32 * 1e-3, 0.37), 11, 7, 1.0, 0.0);
        let most = (0..40_000).map(|k| (at(k) - at(k + 1)).abs()).fold(0.0, f32::max);
        assert!(most < 0.02, "{most}");
    }
    #[test]
    fn ribs_run_down_the_slope() {
        // Der Hang fällt nach x: Entlang x ändert sich wenig, quer dazu viel
        let at = |x: f32, y: f32| ribs(Vec2::new(x, y), Vec2::new(-1.0, 0.0), 0.1, 5, 1, 0.0);
        let (mut along, mut across) = (0.0, 0.0);
        for k in 0..4000 {
            let (x, y) = (k as f32 * 0.137, k as f32 * 0.071);
            assert!(at(x, y).abs() <= 1.0);
            along += (at(x + 0.05, y) - at(x, y)).abs();
            across += (at(x, y + 0.05) - at(x, y)).abs();
        }
        assert!(across > along * 1.5, "{across} {along}");
    }
    #[test]
    fn values_fill_their_range() {
        let all: Vec<f32> = (0..20000).map(|k| grad(Vec2::new(k as f32 * 0.171, k as f32 * 0.093), 3).0).collect();
        let (lo, hi) = (all.iter().copied().fold(9.0, f32::min), all.iter().copied().fold(-9.0, f32::max));
        assert!(lo > -1.15 && lo < -0.7 && hi < 1.15 && hi > 0.7, "{lo} {hi}");
        let r = (0..5000).map(|k| ridges(Vec2::new(k as f32 * 0.21, 4.0), 3, 7, 1.0, 0.0));
        assert!(r.clone().all(|v| (0.0..=1.0).contains(&v)));
        let mut h = 5;
        assert!((0..4000).map(|_| next(&mut h)).sum::<f32>() / 4000.0 - 0.5 < 0.03);
    }
}
