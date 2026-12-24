//! Was die Strahlen sehen: Einträge der Raytracing-Welt für alle Dinge. Das erste Teil eines Strahlennetzes gehört zur
//! Zeile des Dings selbst, jedes weitere bekommt eine eigene am Ende der Tabelle.
mod parts;

pub use parts::{Found, Look, One, mark};

use super::{bend::Movable, eye::Eye, figures::Skins, instances::Lists};
use crate::{
    Instance,
    gpu_types::{InstanceGpu, rows},
    res::{Resources, Skinned},
    view::{I_CLEAR, I_GLASS, I_MOVED, I_PIERCED},
};
use glam::{Mat4, Vec3};
use skald_gpu::TlasInstance;
use skald_work::each_with;

/// So viele Einträge fasst die Raytracing-Welt
pub const MAX_RAYS: usize = 65_536;
/// So viele durchsichtige passen in ihre eigene
pub const MAX_CLEAR: usize = 4096;
/// So viele Dinge sieht ein Kern am Stück durch
const GRAIN: usize = 128;

/// Einträge beider Welten
#[derive(Default)]
pub struct Rays {
    pub all: Vec<TlasInstance>,
    /// Noch einmal nur, was Licht durchlässt. Die Maske sagt, welche Arten daran vorkommen, 128: wirft keinen Schatten
    pub clear: Vec<TlasInstance>,
    /// Was davon ein Shader des Spiels verschiebt, siehe `bend.rs`. Kopien verschieben ihre Ecken nur im Bild
    pub movable: Vec<Movable>,
}
/// Was für alle Teile eines Dings gilt
pub struct See {
    /// Seine Schalter in der Tabelle
    pub flags: u32,
    /// Steht im Raytracing / und ist nicht dabei, sich aufzulösen
    pub rt: bool,
    pub casts: bool,
    pub far: bool,
    /// So viel gröber als nötig dürfen die Netze sein, siehe [`rough`]
    pub rough: f32,
    /// Scheint gleichmäßig durch: Jeder Strahl fragt, ob er vorbeikommt, siehe `slips` in shaders/rays.slang
    pub thin: bool,
}
impl Rays {
    /// 1: alles Undurchsichtige, 8: steht dem Wasser im Weg, 16: Figuren, 32: hält Regen ab, 64: Gelände, 128: etwas
    /// daran ist durchsichtig
    fn put(&mut self, x: &Mat4, row: u32, mask: u8, blas: u64, s: &See) {
        let x = bytemuck::cast(rows(x));
        let new = |mask, far| TlasInstance::new(x, row, mask, blas, far);
        if s.flags & I_GLASS == 0 {
            // Nach Löchern, die ein Shader des Spiels macht, sieht der Strahl auch in der Ferne
            let open = s.thin || s.flags & I_PIERCED != 0;
            self.all.push(if open { new(mask, false).open() } else { new(mask, s.far) });
            return;
        }
        let (pure, kinds) = (s.flags & I_CLEAR != 0, (s.flags >> 8 & 7) as u8);
        self.all.push(if pure || !s.casts {
            // Nur für Strahlen durch Glas. Das hält auch Regen ab, ein Schleier nicht
            new(if s.rt && kinds & 3 != 0 { 128 | 32 } else { 128 }, false)
        } else {
            new(mask | 128, false).open()
        });
        let t = new(if s.rt { kinds } else { 128 }, false);
        self.clear.push(if pure { t } else { t.open() });
    }
    /// Einträge für Zeilen, die um `by` weiter hinten liegen. Was nicht mehr hineinpasst, bleibt weg
    pub fn add(&mut self, from: &Self, by: u32) {
        let base = self.all.len();
        self.movable.extend(from.movable.iter().map(|m| Movable { at: m.at + base, row: m.row + by, ..*m }));
        let add = |to: &mut Vec<TlasInstance>, from: &[TlasInstance], most: usize| {
            let room = most.saturating_sub(to.len());
            to.extend(from.iter().take(room).map(|r| r.moved(by)));
        };
        add(&mut self.all, &from.all, MAX_RAYS);
        add(&mut self.clear, &from.clear, MAX_CLEAR);
    }
    pub fn clear(&mut self) {
        self.all.clear();
        self.clear.clear();
        self.movable.clear();
    }
}

/// Einträge der Raytracing-Welt für alle Dinge. In `lists` steht ihre Tabelle
pub fn things(res: &mut Resources, eye: &Eye, things: &[Instance], skins: &Skins, lists: &mut Lists, n: u64) {
    let Lists { table, rays: out, found, .. } = lists;
    out.clear();
    found.resize_with(things.len().div_ceil(GRAIN), Found::default);
    let (look, skinned) = (Look::new(res, eye.pos), &res.skinned[..]);
    let mut work: Vec<(&mut Found, &mut [InstanceGpu])> = found.iter_mut().zip(table.chunks_mut(GRAIN)).collect();
    each_with(&mut work, 1, |c, (found, table)| {
        let from = c * GRAIN;
        for (k, (i, own)) in things[from..].iter().zip(table.iter_mut()).enumerate() {
            thing(&look, i, (from + k) as u32, own, (skins, skinned), found);
        }
        found.tidy();
    });
    drop(work);
    for f in found {
        f.pour(table, out);
        mark(res, &f.used, &f.wants, n);
        f.used.clear();
        f.wants.clear();
    }
}

/// Aus `rt_detail` einer Szene: 1 = so fein wie nötig, 0.05 = zwanzigmal so weit daneben. Feiner als nötig gibt es nicht
fn rough(detail: f32) -> f32 {
    if detail.is_finite() { 1.0 / detail.clamp(0.01, 1.0) } else { 1.0 }
}
/// Ein Ding. `k`: seine Zeile
fn thing(l: &Look, i: &Instance, k: u32, own: &mut InstanceGpu, figures: (&Skins, &[Skinned]), out: &mut Found) {
    let (scale, flags, casts) = (own.scale, own.flags, i.rt && i.dissolve < 0.5);
    // Durchsichtiges zeichnen Strahlen auch dann, wenn es keinen Schatten wirft oder gerade vergeht
    if !(casts || flags & I_GLASS != 0 && i.dissolve < 1.0) {
        return;
    }
    // Auf nichts geschrumpft: Eine Matrix ohne Umkehrung darf nicht in die Welt, und jeder Abstand darin wäre NaN
    if scale <= 1e-6 {
        return;
    }
    // Die Ecken einer Figur stehen schon in der Welt, ihre Matrix sagt nicht, wo sie ist
    let at = i.spot(l.eye).map_or(i.xform.w_axis.truncate(), |o| o.0);
    let (far, rough) = (l.is_far(i.mesh, at, scale), rough(i.rt_detail));
    let see = See { flags, rt: i.rt, casts, far, rough, thin: i.dissolve < 0.0 };
    if let Some(s) = i.skinned {
        let f = &figures.1[s as usize];
        if figures.0[&s].count == 0 {
            return;
        }
        let blas = if figures.0[&s].near { f.near.as_ref() } else { f.far.as_ref() };
        if let Some(blas) = blas {
            if flags & I_MOVED != 0 {
                let (m, near) = (&l.meshes[i.mesh as usize], figures.0[&s].near);
                let first = m.info.rt_far;
                let (part, tris) = if near { (u32::MAX, first) } else { (u32::MAX - 1, m.rt_all - first) };
                let (anchor, at) = (i.origin.map_or(Vec3::ZERO, |o| o.0), out.own.all.len());
                out.own.movable.push(Movable {
                    at,
                    row: k,
                    who: i.id,
                    mesh: i.mesh,
                    part,
                    tris,
                    anchor,
                    place: anchor,
                });
            }
            out.own.put(&i.xform, k, 1 | 16, blas.addr, &see);
        }
        return;
    }
    let m = &l.meshes[i.mesh as usize];
    if let Some(b) = &m.blas {
        // Boden einer Landschaft: ein Netz über den eigenen Ecken, um seinen Fehler abgesenkt wie anderes Gelände
        let mut x = i.xform;
        x.w_axis.y -= m.gpu.rt_error;
        let far = l.is_far(i.mesh, x.w_axis.truncate(), scale);
        out.own.all.push(TlasInstance::new(bytemuck::cast(rows(&x)), k, 1 | 8 | 32 | 64, b.addr, far));
        return;
    }
    // Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
    if m.gpu.sphere[3] * scale > 0.004 * (i.xform.w_axis.truncate().distance(l.eye) - 4.0) {
        out.parts(l, &One { mesh: i.mesh, x: i.xform, scale, row: k, who: i.id, see }, own);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_coarser_thing_may_be_that_much_further_off() {
        assert_eq!([1.0, 0.05, 0.1].map(super::rough), [1.0, 20.0, 10.0]);
        // Feiner als nötig gibt es nicht, und eine kaputte Zahl ändert nichts
        assert_eq!([3.0, 0.0, -1.0, f32::NAN].map(super::rough), [1.0, 100.0, 100.0, 1.0]);
    }
}
