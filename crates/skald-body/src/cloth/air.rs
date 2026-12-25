use super::Net;
use glam::Vec3A;

const RHO: f32 = 0.6;
const SKIN: f32 = 0.06;
const FLAP: f32 = 0.22;

pub(super) fn waves(flap: f32, n: usize, out: &mut Vec<f32>) {
    out.clear();
    out.extend((0..n).map(|at| (flap - at as f32 * 0.83).sin() * FLAP));
}
pub(super) fn blow(
    net: &Net,
    p: &[Vec3A],
    v: &mut [Vec3A],
    (wind, wave): (Vec3A, &[f32]),
    (weight, air): (f32, f32),
    h: f32,
) {
    if air <= 0.0 {
        return;
    }
    let k = RHO * air / weight.max(0.02);
    for (q, wave) in net.patches.iter().zip(wave) {
        let i = q.at.map(usize::from);
        let n = (p[i[3]] - p[i[0]]).cross(p[i[2]] - p[i[1]]).normalize_or_zero();
        let rel = wind - (v[i[0]] + v[i[1]] + v[i[2]] + v[i[3]]) * 0.25;
        let speed = rel.length();
        let into = rel.dot(n) + wave * speed;
        let press = (k * into.abs() * h * 1.3).min(0.5);
        let drag = (k * SKIN * speed * h).min(0.5);
        let push = n * into * press + (rel - n * rel.dot(n)) * drag;
        for i in i {
            v[i] += push * (0.25 * net.edge[i]);
        }
    }
}
