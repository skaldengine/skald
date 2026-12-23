//! Welche Teile der Strahlennetze dieses Bild benutzt. Das erste gehört zur Zeile des Dings selbst, jedes weitere
//! bekommt eine eigene am Ende der Tabelle.
use super::{bend::Movable, eye::Eye, figures::Skins};
use crate::{
    I_TERRAIN, I_WIND, Instance,
    fields::Near,
    gpu_types::{InstanceGpu, rows},
    res::{
        Resources,
        rays::{choose, error_of},
    },
    view::{I_CLEAR, I_GLASS, I_MOVED, I_PIERCED, I_UNSEEN},
};
use glam::{Mat4, Vec3};
use skald_gpu::TlasInstance;

/// So viele Einträge fasst die Raytracing-Welt
pub const MAX_RAYS: usize = 65_536;
/// So viele durchsichtige passen in ihre eigene
pub const MAX_CLEAR: usize = 4096;
/// Durchbrochene Blätter prüft der Strahl nur bis hierhin genau
const EXACT: f32 = 14.0;
/// Ab diesem Fehler in Metern gilt ein Netz als Landschaft
const COARSE: f32 = 0.4;
/// Glas zeichnen allein die Strahlen: Sein Netz muss um so viel genauer sein als eines für Schatten
const FINE: f32 = 0.2;

/// Einträge beider Welten
#[derive(Default)]
pub struct Rays {
    pub all: Vec<TlasInstance>,
    /// Noch einmal nur, was Licht durchlässt. Die Maske sagt, welche Arten daran vorkommen, 128: wirft keinen Schatten
    pub clear: Vec<TlasInstance>,
    /// Was davon ein Shader des Spiels verschiebt, siehe `bend.rs`
    pub movable: Vec<Movable>,
}
/// Was für alle Teile eines Dings gilt
struct See {
    /// Seine Schalter in der Tabelle
    flags: u32,
    /// Steht im Raytracing / und ist nicht dabei, sich aufzulösen
    rt: bool,
    casts: bool,
    far: bool,
}
impl Rays {
    /// 1: alles Undurchsichtige, 8: steht dem Wasser im Weg, 16: Figuren, 32: hält Regen ab, 64: Gelände, 128: etwas
    /// daran ist durchsichtig
    fn put(&mut self, x: &Mat4, row: u32, mask: u8, blas: u64, s: &See) {
        let x = bytemuck::cast(rows(x));
        let new = |mask, far| TlasInstance::new(x, row, mask, blas, far);
        if s.flags & I_GLASS == 0 {
            // Nach Löchern, die ein Shader des Spiels macht, sieht der Strahl auch in der Ferne
            let pierced = s.flags & I_PIERCED != 0;
            self.all.push(if pierced { new(mask, false).open() } else { new(mask, s.far) });
            return;
        }
        let (pure, kinds) = (s.flags & I_CLEAR != 0, (s.flags >> 8 & 7) as u8);
        self.all.push(if pure || !s.casts {
            // Nur für Strahlen durch Glas. Das hält auch Regen ab, ein Schleier nicht
            new(if s.rt && kinds & 3 != 0 { 128 | 32 } else { 128 }, false)
        } else {
            new(mask | 128, false).open()
        });
        if self.clear.len() < MAX_CLEAR {
            let t = new(if s.rt { kinds } else { 128 }, false);
            self.clear.push(if pure { t } else { t.open() });
        }
    }
}

/// Einträge der Raytracing-Welt für alle Dinge
pub fn things(
    res: &mut Resources,
    eye: &Eye,
    things: &[Instance],
    skins: &Skins,
    table: &mut Vec<InstanceGpu>,
    n: u64,
) -> Rays {
    let mut out = Rays { all: Vec::with_capacity(things.len()), ..Default::default() };
    let mut find = Finder::default();
    for (k, i) in things.iter().enumerate() {
        let scale = table[k].scale;
        let (flags, casts) = (table[k].flags, i.rt && i.dissolve < 0.5);
        // Durchsichtiges zeichnen Strahlen auch dann, wenn es keinen Schatten wirft oder gerade vergeht
        if !(casts || flags & I_GLASS != 0 && i.dissolve < 1.0) || out.all.len() >= MAX_RAYS {
            continue;
        }
        let see = See { flags, rt: i.rt, casts, far: is_far(res, i.mesh, &i.xform, scale, eye) };
        if let Some(s) = i.skinned {
            let f = &res.skinned[s as usize];
            let blas = if skins[&s].near { f.near.as_ref() } else { f.far.as_ref() };
            let Some(blas) = blas else { continue };
            if flags & I_MOVED != 0 {
                let (m, near) = (&res.meshes[i.mesh as usize], skins[&s].near);
                let first = m.info.rt_far;
                let (part, tris) = if near { (u32::MAX, first) } else { (u32::MAX - 1, m.rt_all - first) };
                let (anchor, at) = (i.origin.map_or(Vec3::ZERO, |o| o.0), out.all.len());
                let (row, who, mesh) = (k as u32, i.id, i.mesh);
                out.movable.push(Movable { at, row, who, mesh, part, tris, anchor, place: anchor });
            }
            out.put(&i.xform, k as u32, 1 | 16, blas.addr, &see);
            continue;
        }
        let m = &res.meshes[i.mesh as usize];
        if let Some(b) = &m.blas {
            // Boden einer Landschaft: ein Netz über den eigenen Ecken, um seinen Fehler abgesenkt wie anderes Gelände
            let mut x = i.xform;
            x.w_axis.y -= m.gpu.rt_error;
            let far = is_far(res, i.mesh, &x, scale, eye);
            out.all.push(TlasInstance::new(bytemuck::cast(rows(&x)), k as u32, 1 | 8 | 32 | 64, b.addr, far));
            continue;
        }
        // Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
        let size = res.meshes[i.mesh as usize].gpu.sphere[3] * scale;
        if size <= 0.004 * (i.xform.w_axis.truncate().distance(eye.pos) - 4.0) {
            continue;
        }
        let part = One { mesh: i.mesh, x: i.xform, scale, row: k as u32, who: i.id, see };
        find.parts(res, eye, &part, table, &mut out);
    }
    find.mark(res, n);
    out.all.truncate(MAX_RAYS);
    out
}

/// Dazu die nahen Kopien aus Feldern. Ihre Liste gilt, bis sich etwas ändert
pub fn copies(res: &mut Resources, eye: &Eye, near: &mut Near, table: &mut Vec<InstanceGpu>, out: &mut Rays, n: u64) {
    if near.stale {
        (near.stale, near.rows, near.rays) = (false, vec![], Rays::default());
        let mut find = Finder::default();
        for c in &near.list {
            let row = near.rows.len() as u32;
            near.rows.push(InstanceGpu {
                m: rows(&c.xform),
                p: rows(&c.xform),
                mesh: c.mesh,
                flags: c.flags | I_UNSEEN,
                channels: 1,
                scale: c.scale,
                snow: c.snow,
                glow: 1.0,
                variation: c.variation,
                tint: [1.0, 1.0, 1.0, 0.0],
                lod_bias: 1.0,
                materials: res.meshes[c.mesh as usize].gpu.materials,
                ..bytemuck::Zeroable::zeroed()
            });
            let see = See { flags: c.flags, rt: c.rt, casts: c.rt, far: is_far(res, c.mesh, &c.xform, c.scale, eye) };
            // Kopien verschieben ihre Ecken nur im Bild
            let one = One { mesh: c.mesh, x: c.xform, scale: c.scale, row, who: 0, see };
            find.parts(res, eye, &one, &mut near.rows, &mut near.rays);
        }
        near.find = find;
    }
    near.find.mark(res, n);
    let first = table.len() as u32;
    table.extend_from_slice(&near.rows);
    let add = |to: &mut Vec<TlasInstance>, from: &[TlasInstance], most: usize| {
        let room = most.saturating_sub(to.len());
        to.extend(from.iter().take(room).map(|r| r.moved(first)));
    };
    add(&mut out.all, &near.rays.all, MAX_RAYS);
    add(&mut out.clear, &near.rays.clear, MAX_CLEAR);
}

struct One {
    mesh: u32,
    x: Mat4,
    scale: f32,
    row: u32,
    who: u32,
    see: See,
}
/// Gefundene und fehlende Teile
#[derive(Default)]
pub struct Finder {
    used: Vec<(u32, u32)>,
    wants: Vec<(u32, u32, f32)>,
}
impl Finder {
    fn parts(&mut self, res: &Resources, eye: &Eye, o: &One, table: &mut Vec<InstanceGpu>, out: &mut Rays) {
        let m = &res.meshes[o.mesh as usize];
        let from = self.used.len();
        let wants = &mut self.wants;
        let used = &mut self.used;
        let rough = res.stream.rough() * if o.see.flags & I_GLASS != 0 { FINE } else { 1.0 };
        choose(m, &o.x, o.scale, eye.pos, rough, &mut |p| used.push((o.mesh, p)), &mut |p, w| {
            wants.push((o.mesh, p, w));
        });
        let (wind, terrain) = (o.see.flags & I_WIND != 0, o.see.flags & I_TERRAIN != 0);
        let mask = 1 | 32 | if wind { 0 } else { 8 } | if terrain { 64 } else { 0 };
        for (_, p) in &self.used[from..] {
            let Some(r) = &m.rays[*p as usize].ray else { continue };
            let mut row = o.row;
            if table[row as usize].rays != 0 {
                let more = table[row as usize];
                row = table.len() as u32;
                table.push(InstanceGpu { flags: more.flags | I_UNSEEN, ..more });
            }
            // Wer durch Glas verfolgt, muss die Teile eines Körpers als denselben erkennen
            (table[row as usize].rays, table[row as usize].rt_first) = (r.data.addr, row - o.row);
            let mut x = o.x;
            // Das Strahlennetz des Geländes ist gröber als das sichtbare. Um den größten Fehler abgesenkt, ragt es
            // nirgends heraus und wirft keine falschen Schattenflecken in Mulden. Berge in der Ferne ebenso.
            let error = m.model.as_ref().map_or(0.0, |m| error_of(m, *p));
            if terrain || error > COARSE {
                x.w_axis.y -= error;
            }
            if o.see.flags & I_MOVED != 0 {
                let tris = m.model.as_ref().map_or(0, |m| m.parts[*p as usize].tris);
                let (anchor, place) = (o.x.w_axis.truncate(), x.w_axis.truncate());
                let (at, who, mesh, part) = (out.all.len(), o.who, o.mesh, *p);
                out.movable.push(Movable { at, row, who, mesh, part, tris, anchor, place });
            }
            out.put(&x, row, mask, r.blas.addr, &o.see);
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
