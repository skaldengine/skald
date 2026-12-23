//! Pflanzen einer Landschaft für Strahlen. Jedes Stück merkt sich seine Zeilen und Einträge, bis die Kamera ein gutes
//! Stück weiter ist: Zwanzigtausend Bäume je Bild neu auszusuchen, kostet mehr als alles andere beim Aufschreiben.
use super::{
    eye::Eye,
    instances::see,
    rays::{Finder, MAX_CLEAR, MAX_RAYS, One, Rays, See, is_far},
};
use crate::{
    I_WIND,
    fields::{Bed, Growth},
    gpu_types::{InstanceGpu, rows},
    res::Resources,
    view::I_UNSEEN,
};
use glam::{Mat4, Vec3};
use skald_gpu::TlasInstance;
use std::collections::BTreeMap;

/// So viele Bilder bleibt, was außer Reichweite ist
const KEEP: u64 = 60;

#[derive(Default)]
pub struct Shade {
    beds: BTreeMap<u64, Patch>,
    /// Stand der geladenen Netze
    moves: u64,
}
/// Was von einem Stück im Raytracing steht
#[derive(Default)]
struct Patch {
    rows: Vec<InstanceGpu>,
    rays: Rays,
    find: Finder,
    /// Kugeln um Durchsichtiges
    balls: Vec<(Vec3, f32)>,
    /// Wofür es gilt: Ort der Kamera, Stück, Grenze und geladene Strahlenteile
    at: Vec3,
    version: u64,
    limit: f32,
    parts: u64,
    used: u64,
}
impl Shade {
    pub fn balls(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.beds.values().flat_map(|p| p.balls.iter().copied())
    }
    /// Zeilen und Einträge aller Stücke in Reichweite anhängen
    pub fn record(
        &mut self,
        res: &mut Resources,
        eye: &Eye,
        g: Option<&Growth>,
        table: &mut Vec<InstanceGpu>,
        out: &mut Rays,
        n: u64,
    ) {
        let Some(g) = g else {
            self.beds.clear();
            return;
        };
        if self.moves != res.moves() {
            // Andere Netze: Kein gemerktes Strahlenteil gilt mehr
            self.beds.clear();
            self.moves = res.moves();
        }
        let limit = g.limit[2];
        let far = g.sorts.iter().filter(|s| s.rt).map(|s| s.far * limit).fold(0.0, f32::max);
        let soil = g.soil();
        for (k, b) in soil.beds().iter().filter(|b| b.1.rt) {
            let away = b.mid.distance(eye.pos) - b.radius;
            if away > far {
                continue;
            }
            let p = self.beds.entry(*k).or_default();
            // Nicht alle sollen im selben Bild neu suchen
            let turn = (n + k % 7).is_multiple_of(8);
            let step = 1.0 + 0.03 * away.max(0.0);
            let old = p.version != b.version
                || p.at.distance_squared(eye.pos) > step * step
                || turn && (p.limit != limit || p.parts != res.parts());
            if old {
                (p.at, p.version, p.limit, p.parts) = (eye.pos, b.version, limit, res.parts());
                p.fill(res, eye, b, g);
            }
            p.used = n;
            p.find.mark(res, n);
            let first = table.len() as u32;
            table.extend_from_slice(&p.rows);
            add(&mut out.all, &p.rays.all, MAX_RAYS, first);
            add(&mut out.clear, &p.rays.clear, MAX_CLEAR, first);
        }
        drop(soil);
        self.beds.retain(|_, p| {
            p.used == n || {
                // Außer Reichweite hält niemand mehr seine Teile fest, deshalb gilt es beim Wiedersehen nicht
                (p.version, p.rows, p.balls) = (0, vec![], vec![]);
                (p.rays, p.find) = Default::default();
                p.used + KEEP > n
            }
        });
    }
}
impl Patch {
    fn fill(&mut self, res: &Resources, eye: &Eye, b: &Bed, g: &Growth) {
        self.rows.clear();
        self.balls.clear();
        (self.rays, self.find) = Default::default();
        for s in b.seeds.iter().filter(|s| s.scale > 0.0) {
            let sort = &g.sorts[s.kind as usize];
            let Some(&mesh) = res.mesh_ids.get(&sort.model) else { continue };
            let m = &res.meshes[mesh as usize];
            let clear = m.clear.kinds != 0;
            let (d, v) = (Vec3::from(s.pos).distance(eye.pos), s.variation());
            let gone = d / (sort.far * (0.7 + 0.3 * v) * self.limit);
            // Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
            let small = m.gpu.sphere[3] * s.stretch() <= 0.004 * (d - 4.0);
            if gone >= 1.0 || small || !(sort.rt || clear) {
                continue;
            }
            // Vor der Grenze wird sie auch im Bild kleiner, siehe `look` in shaders/fields.slang
            let size = ((1.0 - gone) * 7.0).clamp(0.02, 1.0);
            let (x, scale) = (s.xform() * Mat4::from_scale(Vec3::splat(size)), s.stretch() * size);
            let flags = see(m.clear) | if sort.wind { I_WIND } else { 0 };
            if clear {
                self.balls.push((x.transform_point3(Vec3::from_slice(&m.gpu.sphere[..3])), m.gpu.sphere[3] * scale));
            }
            let row = self.rows.len() as u32;
            self.rows.push(InstanceGpu {
                m: rows(&x),
                p: rows(&x),
                mesh,
                flags: flags | I_UNSEEN,
                channels: 1,
                scale,
                snow: g.snow * (0.55 + 0.6 * v),
                glow: 1.0,
                variation: v,
                tint: s.tint(),
                lod_bias: 1.0,
                materials: m.gpu.materials,
                ..bytemuck::Zeroable::zeroed()
            });
            let see = See { flags, rt: sort.rt, casts: sort.rt, far: is_far(res, mesh, &x, scale, eye) };
            self.find.parts(res, eye, &One { mesh, x, scale, row, see }, &mut self.rows, &mut self.rays);
        }
        self.find.tidy();
    }
}
/// Einträge anhängen, deren Zeilen erst bei `first` beginnen
pub(super) fn add(to: &mut Vec<TlasInstance>, from: &[TlasInstance], most: usize, first: u32) {
    let room = most.saturating_sub(to.len());
    to.extend(from.iter().take(room).map(|r| r.moved(first)));
}
