//! Luft an den Flächen: Sie drückt senkrecht darauf und zieht ein wenig daran entlang. So bläht sich ein Umhang im Lauf
//! und flattert, statt wie ein Brett zu wehen.
use super::Net;
use glam::Vec3A;

/// Halbe Dichte der Luft, kg/m³
const RHO: f32 = 0.6;
/// Anteil der Reibung entlang der Fläche am Druck auf ihr
const SKIN: f32 = 0.06;
/// Stärke der Wirbel, die sich am Stoff ablösen, als Anteil der Luftgeschwindigkeit
const FLAP: f32 = 0.22;

/// Geschwindigkeiten nach der Luft. `wind`: ihre Bewegung, `weight` kg/m², `h` Sekunden
pub(super) fn blow(
    net: &Net,
    p: &[Vec3A],
    v: &mut [Vec3A],
    (wind, flap): (Vec3A, f32),
    (weight, air): (f32, f32),
    h: f32,
) {
    if air <= 0.0 {
        return;
    }
    let k = RHO * air / weight.max(0.02);
    for (at, q) in net.patches.iter().enumerate() {
        let i = q.at.map(usize::from);
        let n = (p[i[3]] - p[i[0]]).cross(p[i[2]] - p[i[1]]).normalize_or_zero();
        let rel = wind - (v[i[0]] + v[i[1]] + v[i[2]] + v[i[3]]) * 0.25;
        let speed = rel.length();
        // Wirbel laufen mit der Luft am Stoff hinab, deshalb flattert er
        let wave = (flap - at as f32 * 0.83).sin() * FLAP * speed;
        let into = rel.dot(n) + wave;
        // Nie mehr als der Wind selbst: Kleine Schritte dürfen leichten Stoff nicht aufschaukeln
        let press = (k * into.abs() * h * 1.3).min(0.5);
        let drag = (k * SKIN * speed * h).min(0.5);
        let push = n * into * press + (rel - n * rel.dot(n)) * drag;
        for i in i {
            v[i] += push * (0.25 * net.edge[i]);
        }
    }
}
