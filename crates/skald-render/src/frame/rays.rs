//! Welche Teile der Strahlennetze dieses Bild benutzt. Das erste gehört zur Zeile des Dings selbst, jedes weitere
//! bekommt eine eigene am Ende der Tabelle.
use super::{eye::Eye, figures::Skins};
use crate::{
    I_TERRAIN, I_WIND, Instance,
    fields::Near,
    gpu_types::{InstanceGpu, rows},
    res::{
        Resources,
        rays::{choose, error_of},
    },
    view::I_UNSEEN,
};
use glam::Mat4;
use skald_gpu::TlasInstance;

/// So viele Einträge fasst die Raytracing-Welt
pub const MAX_RAYS: usize = 65_536;
/// Durchbrochene Blätter prüft der Strahl nur bis hierhin genau
const EXACT: f32 = 14.0;
/// Ab diesem Fehler in Metern gilt ein Netz als Landschaft
const COARSE: f32 = 0.4;

/// Einträge der Raytracing-Welt für alle Dinge
pub fn things(
    res: &mut Resources,
    eye: &Eye,
    things: &[Instance],
    skins: &Skins,
    table: &mut Vec<InstanceGpu>,
    n: u64,
) -> Vec<TlasInstance> {
    let mut out = Vec::with_capacity(things.len());
    let mut find = Finder::default();
    for (k, i) in things.iter().enumerate() {
        let scale = table[k].scale;
        if !i.rt || i.dissolve >= 0.5 || out.len() >= MAX_RAYS {
            continue;
        }
        if let Some(s) = i.skinned {
            let f = &res.skinned[s as usize];
            let blas = if skins[&s].near { f.near.as_ref() } else { f.far.as_ref() };
            let Some(blas) = blas else { continue };
            let far = is_far(res, i.mesh, &i.xform, scale, eye);
            // 16: Figuren
            out.push(TlasInstance::new(bytemuck::cast(rows(&i.xform)), k as u32, 1 | 16, blas.addr, far));
            continue;
        }
        let m = &res.meshes[i.mesh as usize];
        if let Some(b) = &m.blas {
            // Boden einer Landschaft: ein Netz über den eigenen Ecken, um seinen Fehler abgesenkt wie anderes Gelände
            let mut x = i.xform;
            x.w_axis.y -= m.gpu.rt_error;
            let far = is_far(res, i.mesh, &x, scale, eye);
            out.push(TlasInstance::new(bytemuck::cast(rows(&x)), k as u32, 1 | 8 | 32 | 64, b.addr, far));
            continue;
        }
        // Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
        let size = res.meshes[i.mesh as usize].gpu.sphere[3] * scale;
        if size <= 0.004 * (i.xform.w_axis.truncate().distance(eye.pos) - 4.0) {
            continue;
        }
        let part = One { mesh: i.mesh, x: i.xform, scale, flags: i.flags, row: k as u32 };
        find.parts(res, eye, &part, table, &mut out);
    }
    find.mark(res, n);
    out
}

/// Dazu die nahen Kopien aus Feldern. Ihre Liste gilt, bis sich etwas ändert
pub fn copies(
    res: &mut Resources,
    eye: &Eye,
    near: &mut Near,
    table: &mut Vec<InstanceGpu>,
    out: &mut Vec<TlasInstance>,
    n: u64,
) {
    if near.stale {
        (near.stale, near.rows, near.rays) = (false, vec![], vec![]);
        let mut find = Finder::default();
        for c in &near.list {
            let row = near.rows.len() as u32;
            near.rows.push(InstanceGpu {
                m: rows(&c.xform),
                p: rows(&c.xform),
                mesh: c.mesh,
                flags: c.flags | I_UNSEEN,
                scale: c.scale,
                snow: c.snow,
                glow: 1.0,
                variation: c.variation,
                tint: [1.0, 1.0, 1.0, 0.0],
                lod_bias: 1.0,
                materials: res.meshes[c.mesh as usize].gpu.materials,
                ..bytemuck::Zeroable::zeroed()
            });
            let one = One { mesh: c.mesh, x: c.xform, scale: c.scale, flags: c.flags, row };
            find.parts(res, eye, &one, &mut near.rows, &mut near.rays);
        }
        near.find = find;
    }
    near.find.mark(res, n);
    let first = table.len() as u32;
    table.extend_from_slice(&near.rows);
    let room = MAX_RAYS.saturating_sub(out.len());
    out.extend(near.rays.iter().take(room).map(|r| r.moved(first)));
}

struct One {
    mesh: u32,
    x: Mat4,
    scale: f32,
    flags: u32,
    row: u32,
}
/// Gefundene und fehlende Teile
#[derive(Default)]
pub struct Finder {
    used: Vec<(u32, u32)>,
    wants: Vec<(u32, u32, f32)>,
}
impl Finder {
    fn parts(
        &mut self,
        res: &Resources,
        eye: &Eye,
        o: &One,
        table: &mut Vec<InstanceGpu>,
        out: &mut Vec<TlasInstance>,
    ) {
        let m = &res.meshes[o.mesh as usize];
        let from = self.used.len();
        let wants = &mut self.wants;
        let used = &mut self.used;
        choose(m, &o.x, o.scale, eye.pos, res.stream.rough(), &mut |p| used.push((o.mesh, p)), &mut |p, w| {
            wants.push((o.mesh, p, w));
        });
        let far = is_far(res, o.mesh, &o.x, o.scale, eye);
        // 8: steht dem Wasser im Weg, 32: hält Regen ab, 64: Gelände
        let mask = 1 | 32 | if o.flags & I_WIND == 0 { 8 } else { 0 } | if o.flags & I_TERRAIN != 0 { 64 } else { 0 };
        for (_, p) in &self.used[from..] {
            let Some(r) = &m.rays[*p as usize].ray else { continue };
            let mut row = o.row;
            if table[row as usize].rays != 0 {
                let more = table[row as usize];
                row = table.len() as u32;
                table.push(InstanceGpu { flags: more.flags | I_UNSEEN, ..more });
            }
            table[row as usize].rays = r.data.addr;
            let mut x = o.x;
            // Das Strahlennetz des Geländes ist gröber als das sichtbare. Um den größten Fehler abgesenkt, ragt es
            // nirgends heraus und wirft keine falschen Schattenflecken in Mulden. Berge in der Ferne ebenso.
            let error = m.model.as_ref().map_or(0.0, |m| error_of(m, *p));
            if o.flags & I_TERRAIN != 0 || error > COARSE {
                x.w_axis.y -= error;
            }
            out.push(TlasInstance::new(bytemuck::cast(rows(&x)), row, mask, r.blas.addr, far));
        }
    }
    /// Benutztes bleibt, Fehlendes wird bestellt
    fn mark(&mut self, res: &mut Resources, n: u64) {
        for (m, p) in &self.used {
            res.meshes[*m as usize].rays[*p as usize].used = n;
        }
        for (m, p, w) in &self.wants {
            res.stream.want_ray(*m, *p, *w);
        }
    }
}
fn is_far(res: &Resources, mesh: u32, x: &Mat4, scale: f32, eye: &Eye) -> bool {
    x.w_axis.truncate().distance(eye.pos) - res.meshes[mesh as usize].gpu.sphere[3] * scale > EXACT
}
