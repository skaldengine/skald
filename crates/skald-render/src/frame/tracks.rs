//! Spuren im Schnee: eine Karte um die Kamera, in die Füße und Körper drücken und die langsam zuschneit. Rückt sie
//! weiter, kommen die früheren Abdrücke am neuen Rand aus dem Gedächtnis zurück, siehe `marks/`.
use super::Ctx;
use crate::{
    Stamp,
    marks::{SNOWS, radius},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{IVec2, Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

const N: u32 = 2048;
/// Kante der Karte in Metern
pub const SIZE: f32 = 48.0;
/// Felder je Kante. Ein Bildpunkt der Karte sieht nur die Abdrücke seines Felds. Wie in shaders/trail.slang
const BINS: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailPush {
    s: u64,
    bins: u64,
    src: u32,
    dst: u32,
    center: [f32; 2],
    shift: [f32; 2],
    size: f32,
    heal: f32,
    n: u32,
    count: u32,
}

pub struct Tracks {
    pipe: Pipe,
    img: [Image; 2],
    pub center: Vec2,
    /// Wo sie im letzten Bild lag, `None`: Noch steht nichts darauf
    old: Option<Vec2>,
}
impl Tracks {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let mk = |n| gpu.image(&ImageDesc::d2(n, vk::Format::R16G16_SFLOAT, N, N).storage());
        Ok(Self {
            pipe: pl.compute("trail.slang", "trails"),
            img: [mk("trail a")?, mk("trail b")?],
            center: Vec2::ZERO,
            old: None,
        })
    }
    pub fn now(&self, cur: usize) -> &Image {
        &self.img[cur]
    }

    /// Karte der Kamera nachführen, immer um ganze Zellen und sofort: Käme sie in großen Schritten nach, erschienen und
    /// verschwänden ferne Spuren auf einmal. `fresh`: alte Spuren vergessen. Rückgabe: Verschiebung als Anteil der Karte
    pub fn follow(&mut self, cam: Vec3, fresh: bool) -> [f32; 2] {
        let step = SIZE / N as f32;
        let want = Vec2::new(cam.x, cam.z);
        if fresh {
            self.center = (want / step).round() * step;
            self.old = None;
            return [9.0, 9.0];
        }
        let way = ((want - self.center) / step).round();
        self.old = Some(self.center);
        self.center += way * step;
        (way / N as f32).to_array()
    }

    pub fn record(&self, cmd: &Cmd, x: &Ctx, shift: [f32; 2]) {
        let (v, new, old) = (x.v, &self.img[x.cur], &self.img[x.old]);
        let again = match &v.marks {
            Some(m) if self.old != Some(self.center) => {
                let area = |c: Vec2| (c - SIZE * 0.5, c + SIZE * 0.5);
                m.lock().unwrap().inside(area(self.center), self.old.map(area))
            }
            _ => vec![],
        };
        let (stamps, bins) = sort(&v.stamps, &again, self.center - SIZE * 0.5);
        cmd.sampled(&[old]).storage(&[new]);
        let p = TrailPush {
            s: if stamps.is_empty() { 0 } else { cmd.data(&stamps) },
            bins: if stamps.is_empty() { 0 } else { cmd.data(&bins) },
            src: old.tex,
            dst: new.rw[0],
            center: self.center.into(),
            shift,
            size: SIZE,
            heal: x.last.passed(v) * (SNOWS * v.env.snowfall + v.trail_heal),
            n: N,
            count: stamps.len() as u32,
        };
        cmd.dispatch_px(x.pl.get(self.pipe), &p, N, N);
    }
}
/// Abdrücke nach Feldern der Karte, und ab wo die eines Felds liegen. Was in mehrere reicht, steht mehrmals da. Die aus
/// dem Gedächtnis haben eine negative Dichte: Sie gelten nur, wo die Karte neu ist
fn sort(new: &[Stamp], again: &[Stamp], corner: Vec2) -> (Vec<Stamp>, Vec<u32>) {
    if new.is_empty() && again.is_empty() {
        return (vec![], vec![]);
    }
    let edge = SIZE / BINS as f32;
    let fields = |s: &Stamp| {
        let (p, r) = (Vec2::from(s.pos) - corner, radius(s));
        let most = IVec2::splat(BINS as i32 - 1);
        let (a, b) = (((p - r) / edge).floor().as_ivec2(), ((p + r) / edge).floor().as_ivec2());
        // Liegt alles daneben, ist der Bereich leer
        let (a, b) = (a.max(IVec2::ZERO), b.min(most));
        (a.y..=b.y).flat_map(move |y| (a.x..=b.x).map(move |x| y as usize * BINS + x as usize))
    };
    let old = again.iter().map(|s| Stamp { pack: -s.pack.max(1e-4), ..*s });
    let all: Vec<Stamp> = old.chain(new.iter().copied()).collect();
    let mut from = vec![0u32; BINS * BINS + 1];
    all.iter().flat_map(fields).for_each(|k| from[k + 1] += 1);
    for k in 0..BINS * BINS {
        from[k + 1] += from[k];
    }
    let mut next = from.clone();
    let mut out = vec![Stamp::zeroed(); from[BINS * BINS] as usize];
    for s in &all {
        for k in fields(s) {
            out[next[k] as usize] = *s;
            next[k] += 1;
        }
    }
    (out, from)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_field_knows_its_stamps() {
        let one = |x: f32, z: f32| Stamp { pos: [x, z], dir: [1.0, 0.0], len: 0.1, width: 0.1, depth: 0.1, pack: 0.5 };
        let corner = Vec2::splat(-24.0);
        // Mitten in einem Feld, auf einer Ecke zwischen vieren, und außerhalb
        let (s, from) = sort(&[one(0.375, 0.375), one(3.0, 3.0), one(90.0, 0.0)], &[one(-10.125, 0.375)], corner);
        let of = |x: f32, z: f32| {
            let (i, j) = (((x + 24.0) / 0.75) as usize, ((z + 24.0) / 0.75) as usize);
            &s[from[j * BINS + i] as usize..from[j * BINS + i + 1] as usize]
        };
        assert_eq!(s.len(), 6);
        assert_eq!(of(0.4, 0.4).len(), 1);
        assert!(of(3.1, 3.1).len() == 1 && of(2.9, 3.1).len() == 1 && of(2.9, 2.9).len() == 1);
        assert_eq!(of(-10.1, 0.4)[0].pack, -0.5, "only where the map is new");
        assert!(sort(&[], &[], corner).1.is_empty());
    }
}
