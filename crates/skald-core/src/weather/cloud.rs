//! Wie dicht die Wolken an einem Ort sind, für Skripte: Turbulenz, Verstecken, Klang. Rechnet dieselben Wolken wie
//! shaders/cloud_density.slang und cloud_noise.slang, nur ohne die feinsten Fransen.
use crate::world::World;
use anyhow::Result;
use glam::{IVec3, Vec2, Vec3, Vec3Swizzles, Vec4};
use skald_render::AirGpu;

/// Kantenlängen in Metern, wie im Shader
const PLAN: f32 = 26_000.0;
const BIG: f32 = 4600.0;

fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}
fn rnd(s: &mut u32) -> f32 {
    *s = pcg(*s);
    (*s >> 8) as f32 / 16_777_216.0
}
fn cell(p: IVec3, n: i32, k: u32) -> Vec3 {
    let q = p.rem_euclid(IVec3::splat(n)).as_uvec3();
    let s = pcg(k);
    let s = pcg(q.z.wrapping_add(s));
    let s = pcg(q.y.wrapping_add(s));
    let mut s = pcg(q.x.wrapping_add(s));
    Vec3::new(rnd(&mut s), rnd(&mut s), rnd(&mut s))
}
fn knots(u: Vec3, n: i32, k: u32) -> f32 {
    let p = u * n as f32;
    let (i, f) = (p.floor(), p - p.floor());
    let mut d = 9f32;
    for c in 0..27 {
        let o = IVec3::new(c % 3, c / 3 % 3, c / 9) - 1;
        d = d.min((o.as_vec3() + cell(i.as_ivec3() + o, n, k) - f).length_squared());
    }
    (1.0 - d.sqrt()).clamp(0.0, 1.0)
}
fn slopes(u: Vec3, n: i32, k: u32) -> f32 {
    let p = u * n as f32;
    let (i, f) = (p.floor(), p - p.floor());
    let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let mut r = 0.0;
    for c in 0..8 {
        let o = IVec3::new(c & 1, c >> 1 & 1, c >> 2);
        let g = (cell(i.as_ivec3() + o, n, k) * 2.0 - 1.0 + 1e-4).normalize();
        let o = o.as_vec3();
        r += g.dot(f - o) * (1.0 - w + (w * 2.0 - 1.0) * o).element_product();
    }
    r * 1.5
}
fn slopes_sum(u: Vec3, mut n: i32, octaves: u32, k: u32) -> f32 {
    let (mut s, mut a, mut m) = (0.0, 0.5, 0.0);
    for i in 0..octaves {
        s += a * slopes(u, n, k + i);
        m += a;
        a *= 0.55;
        n *= 2;
    }
    s / m
}
fn knots_sum(u: Vec3, n: i32, k: u32) -> f32 {
    knots(u, n, k) * 0.625 + knots(u, n * 2, k + 1) * 0.25 + knots(u, n * 4, k + 2) * 0.125
}
fn remap(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn profile(h: f32, art: f32) -> f32 {
    let layer = remap(h, 0.0, 0.06) * remap(h, 0.30, 0.14);
    let heap = remap(h, 0.0, 0.08) * remap(h, 0.72, 0.22);
    let tower = remap(h, 0.0, 0.05) * remap(h, 1.0, 0.78);
    if art < 0.5 { mix(layer, heap, art * 2.0) } else { mix(heap, tower, art * 2.0 - 1.0) }
}

/// 0 klare Luft bis 1 dichte Wolke. `p`: Ort, gemessen vom Ursprung des Wetters
fn density(a: &AirGpu, p: Vec3) -> f32 {
    let h = (p.y - a.cloud_low) / (a.cloud_high - a.cloud_low);
    if !(0.0..1.0).contains(&h) {
        return 0.0;
    }
    let (q, front) = (p.xz(), Vec3::from(a.front));
    let k = ((front.z - q.dot(front.xy())) / a.front_width * 0.5 + 0.5).clamp(0.0, 1.0);
    let w = Vec4::from(a.cloud_a).lerp(a.cloud_b.into(), k * k * (3.0 - 2.0 * k));
    let way = q - Vec2::from(a.cloud_drift) + Vec2::from(a.wind) * h * 45.0;
    let u = way / PLAN;
    let place = slopes_sum(u.extend(0.37), 6, 5, 11) * 0.75 + 0.5;
    let place = place.clamp(0.0, 1.0) * 0.62 + knots_sum(u.extend(0.61), 9, 21) * 0.5;
    let room = remap(place.min(1.0), 0.80 - w.x * 0.74, 1.02 - w.x * 0.62);
    let room = room.max((w.x * 5.0 - 3.6).clamp(0.0, 1.0) * 0.65);
    if w.x <= 0.01 || room <= 0.01 {
        return 0.0;
    }
    let tall = (slopes_sum(u.extend(0.13), 8, 3, 31) * 0.9 + 0.5).clamp(0.0, 1.0);
    let art = (w.y + (tall - 0.5) * 0.5 * (1.0 - (w.y * 2.0 - 1.0).abs())).clamp(0.0, 1.0);
    let prof = profile(h / mix(0.55 + 0.45 * room, 1.0, (w.x * 1.6 - 0.8).clamp(0.0, 1.0)), art);
    if prof <= 0.01 {
        return 0.0;
    }
    let u = Vec3::new(way.x, p.y * 1.15, way.y) / BIG;
    let knot = knots_sum(u, 6, 50) * 0.625 + knots_sum(u, 12, 60) * 0.25 + knots_sum(u, 20, 70) * 0.125;
    let form = (slopes_sum(u, 5, 4, 7) * 0.5 + 0.5).clamp(0.0, 1.0);
    let form = mix(knots_sum(u, 5, 40), 1.0, form);
    let d = remap(form, 0.92 * (1.0 - knot) - 0.05, 1.0);
    let full = (room * mix(0.62, 1.05, w.x.min(1.0))).clamp(0.0, 1.0);
    let d = mix(d, 0.5 + 0.5 * d, (w.x * 2.2 - 1.2).clamp(0.0, 1.0) * (1.0 - art * 0.55));
    let form = remap(d * prof, 1.0 - full, 1.0) * full;
    // Die Fransen im Mittel
    (remap(form, 0.32 * (1.0 - form * 0.45), 1.0) * 3.0).min(1.0)
}

impl World {
    /// Dichte der Wolken an einem Ort, 0 bis 1
    pub fn cloud_at(&self, p: Vec3) -> Result<f32> {
        self.weather_desc()?;
        let o = self.weather.origin;
        Ok(density(&self.air().1.gpu, p - Vec3::new(o.x, 0.0, o.y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sky(clouds: f32) -> AirGpu {
        let w = [clouds, 0.5, 1.0, 0.0];
        AirGpu {
            cloud_a: w,
            cloud_b: w,
            front: [1.0, 0.0, 0.0],
            front_width: 2600.0,
            cloud_low: 400.0,
            cloud_high: 1200.0,
            ..AirGpu::default()
        }
    }
    /// Anteil der Orte in Wolken und größte Dichte in der Höhe y
    fn share(a: &AirGpu, y: f32) -> (f32, f32) {
        let all: Vec<f32> =
            (0..900).map(|i| density(a, Vec3::new((i % 30) as f32 * 430.0, y, (i / 30) as f32 * 430.0))).collect();
        (all.iter().filter(|d| **d > 0.2).count() as f32 / 900.0, all.into_iter().fold(0.0, f32::max))
    }
    #[test]
    fn clouds_lie_between_their_limits() {
        let a = sky(0.6);
        assert_eq!((share(&a, 399.0).0, share(&a, 1201.0).0), (0.0, 0.0));
        let (part, most) = share(&a, 560.0);
        assert!((0.15..0.95).contains(&part) && most > 0.6, "{part} {most}");
        assert!(share(&sky(0.2), 560.0).0 < part);
        assert_eq!(share(&sky(0.0), 560.0).1, 0.0);
    }
    #[test]
    fn noise_repeats_without_a_seam() {
        let u = Vec3::new(0.13, 0.4, 0.77);
        assert!((knots(u, 6, 50) - knots(u + Vec3::X, 6, 50)).abs() < 1e-3);
        assert!((slopes(u, 5, 7) - slopes(u - Vec3::Z, 5, 7)).abs() < 1e-3);
    }
}
