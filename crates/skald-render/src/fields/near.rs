//! Kopien, die Strahlen treffen können: nur die nahen, denn ferne werfen keinen sichtbaren Schatten. Gesucht wird erst
//! wieder, wenn sich die Kamera ein Stück bewegt hat.
use super::{BLOCK, Field, store};
use crate::{I_WIND, View, frame::Finder, gpu_types::InstanceGpu, res::Resources};
use glam::{Mat4, Vec3};
use skald_gpu::TlasInstance;
use std::sync::Arc;

/// So viele nahe Kopien kommen höchstens in die Raytracing-Welt, die nächsten Blöcke zuerst
const MOST: usize = 24_000;
/// So weit darf sich die Kamera bewegen, bis neu gesucht wird
const STEP: f32 = 1.0;

/// Eine nahe Kopie
#[derive(Clone, Copy, Debug)]
pub struct Copy {
    pub mesh: u32,
    pub xform: Mat4,
    pub scale: f32,
    pub flags: u32,
    pub snow: f32,
    pub variation: f32,
}
#[derive(Default)]
pub struct Near {
    at: Vec3,
    /// Wofür gesucht wurde: Felder und geladene Netze
    key: Vec<u64>,
    parts: u64,
    pub list: Vec<Copy>,
    /// Zeilen und Einträge dazu müssen neu entstehen, siehe `frame/rays.rs`
    pub(crate) stale: bool,
    pub(crate) rows: Vec<InstanceGpu>,
    pub(crate) rays: Vec<TlasInstance>,
    pub(crate) find: Finder,
}
impl Near {
    pub fn refresh(&mut self, res: &Resources, v: &View) {
        let fields = || v.fields.iter().filter(|f| f.looks.rt);
        let key: Vec<u64> = fields().flat_map(|f| [f.key, f.version]).chain([res.moves()]).collect();
        if key == self.key && self.at.distance(v.cam.pos) < STEP {
            // Neue Teile sind da oder alte gegangen
            self.stale |= self.parts != res.parts();
            self.parts = res.parts();
            return;
        }
        (self.key, self.at) = (key, v.cam.pos);
        self.list.clear();
        self.stale = true;
        let mut blocks: Vec<(f32, &Arc<Field>, usize)> = vec![];
        for f in fields() {
            let size =
                f.looks.models.iter().filter_map(|m| res.mesh_ids.get(m)).map(|i| res.meshes[*i as usize].radius);
            let size = size.fold(0.0, f32::max);
            for (k, b) in f.blocks.iter().enumerate() {
                let d = v.cam.pos.distance(Vec3::from_slice(b)) - b[3];
                let most = f.seeds[k * BLOCK..].iter().take(BLOCK).map(|s| s.scale).fold(0.0, f32::max) * size;
                if d < reach(most) && (f.looks.far <= 0.0 || d < f.looks.far) {
                    blocks.push((d, f, k));
                }
            }
        }
        blocks.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, f, k) in blocks {
            if self.list.len() >= MOST {
                break;
            }
            for s in f.seeds[k * BLOCK..].iter().take(BLOCK).filter(|s| s.scale > 0.0) {
                let Some(&mesh) = res.mesh_ids.get(&f.looks.models[s.kind as usize]) else { continue };
                let d = v.cam.pos.distance(s.pos.into());
                let far = f.looks.far * (0.4 + 0.6 * s.variation());
                if d < reach(res.meshes[mesh as usize].gpu.sphere[3] * s.scale) && (far <= 0.0 || d < far) {
                    self.list.push(Copy {
                        mesh,
                        xform: s.xform(),
                        scale: s.scale,
                        flags: if f.looks.wind { I_WIND } else { 0 },
                        snow: (store::snow(f, v) * (0.55 + 0.6 * s.variation())).max(v.snow_least),
                        variation: s.variation(),
                    });
                }
            }
        }
    }
}
/// Ab hier ist der Schatten eines so großen Dings kaum drei Pixel breit
fn reach(radius: f32) -> f32 {
    radius / 0.004 + 4.0 + STEP
}
