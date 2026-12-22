//! Netze: Rohdaten aus Blender (`.skraw`) werden zu Cluster-Hierarchien (`.skm`) verarbeitet.
//! Jeder Cluster kennt seinen eigenen Fehler und den seiner gröberen Eltern. Dadurch kann die GPU
//! pro Cluster entscheiden, welche Stufe sie zeichnet, ohne Risse und ohne Umschalt-Ruckler.
use anyhow::{Context, Result, bail, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3};
use meshopt::{SimplifyOptions, VertexDataAdapter};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
};

const MAX_V: usize = 64;
const MAX_T: usize = 124;
/// Bei Formatänderung erhöhen, dann wird alles neu verarbeitet.
pub const MESH_VERSION: u32 = 31;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, PartialEq, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Oktaeder-kodiert, 2×16 Bit.
    pub normal: u32,
    /// Oktaeder-kodiert 2×15 Bit, unterstes Bit = Händigkeit.
    pub tangent: u32,
    pub uv: [f32; 2],
    /// r: Umgebungsverdeckung, g: Schnee-/Nässemaske, b: Variation, a: Wind-/Stoffgewicht
    pub color: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Cluster {
    pub sphere: [f32; 4],
    /// Kegel zum Aussortieren abgewandter Cluster (Achse, Grenzwert).
    pub cone: [i8; 4],
    pub vert_off: u32,
    pub tri_off: u32,
    /// Bits 0–7 Ecken, 8–15 Dreiecke, 16–31 Material
    pub counts: u32,
    pub lod_sphere: [f32; 4],
    pub parent_sphere: [f32; 4],
    pub lod_error: f32,
    pub parent_error: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Skin {
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    /// Ruhelage relativ zum Elternknochen.
    pub pos: Vec3,
    pub rot: Quat,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct MeshInfo {
    pub version: u32,
    pub materials: Vec<String>,
    pub center: Vec3,
    pub radius: f32,
    pub min: Vec3,
    pub max: Vec3,
    pub bones: Vec<Bone>,
    pub source_tris: usize,
    pub rt_error: f32,
    /// Hat ausgeschnittene Blätter
    #[serde(default)]
    pub cards: bool,
    /// Ab diesem Dreieck beginnt das grobe Raytracing-Netz für ferne Figuren, 0 = keins
    pub rt_far: u32,
    /// Figuren: (Fehler, Eckenzahl). Wer höchstens so genau gezeichnet wird, braucht nur die ersten Ecken.
    pub need: Vec<(f32, u32)>,
    lens: [usize; 7],
}

/// Fertig verarbeitetes Netz, bereit für die GPU.
#[derive(Default, Clone)]
pub struct Mesh {
    pub info: MeshInfo,
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub clusters: Vec<Cluster>,
    pub cluster_verts: Vec<u32>,
    pub cluster_tris: Vec<u32>,
    /// Vereinfachtes Netz für Raytracing.
    pub rt_indices: Vec<u32>,
    /// Material je Raytracing-Dreieck.
    pub rt_materials: Vec<u32>,
}

pub fn oct_encode(n: Vec3) -> Vec2 {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs()).max(1e-9);
    if n.z >= 0.0 {
        Vec2::new(n.x, n.y)
    } else {
        Vec2::new((1.0 - n.y.abs()) * n.x.signum(), (1.0 - n.x.abs()) * n.y.signum())
    }
}
pub fn oct_decode(e: Vec2) -> Vec3 {
    let mut n = Vec3::new(e.x, e.y, 1.0 - e.x.abs() - e.y.abs());
    if n.z < 0.0 {
        let (x, y) = (n.x, n.y);
        n.x = (1.0 - y.abs()) * if x >= 0.0 { 1.0 } else { -1.0 };
        n.y = (1.0 - x.abs()) * if y >= 0.0 { 1.0 } else { -1.0 };
    }
    n.normalize_or_zero()
}
pub fn pack_normal(n: Vec3) -> u32 {
    let e = (oct_encode(n) * 0.5 + 0.5) * 65535.0;
    (e.x.round() as u32) | (e.y.round() as u32) << 16
}
pub fn unpack_normal(p: u32) -> Vec3 {
    oct_decode(Vec2::new((p & 0xffff) as f32, (p >> 16) as f32) / 65535.0 * 2.0 - 1.0)
}
pub fn pack_tangent(t: Vec3, sign: f32) -> u32 {
    (pack_normal(t) & !1) | (sign < 0.0) as u32
}

#[derive(Deserialize)]
struct RawHead {
    verts: usize,
    tris: usize,
    materials: Vec<String>,
    #[serde(default)]
    bones: Vec<Bone>,
    #[serde(default)]
    skinned: bool,
    #[serde(default)]
    tangents: bool,
}

/// Unverarbeitetes, indiziertes Netz.
#[derive(Default, Clone)]
pub struct RawMesh {
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub indices: Vec<u32>,
    pub tri_material: Vec<u32>,
    pub materials: Vec<String>,
    pub bones: Vec<Bone>,
    /// Tangenten stehen schon fest (Import), sonst entstehen sie aus den UV
    pub tangents: bool,
}

impl RawMesh {
    /// Datei aus `tools/blender/export.py`: "SKRW", Länge, JSON-Kopf, dann die Datenfelder.
    pub fn load(path: &Path) -> Result<Self> {
        let b = std::fs::read(path).with_context(|| format!("{} is missing", path.display()))?;
        ensure!(b.len() > 8 && &b[..4] == b"SKRW", "{}: not a .skraw file", path.display());
        let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
        let h: RawHead = serde_json::from_slice(
            b.get(8..8 + n).with_context(|| format!("{}: the file is incomplete", path.display()))?,
        )
        .with_context(|| format!("{}: the header cannot be read", path.display()))?;
        let mut at = 8 + n;
        let mut take = |bytes: usize| -> Result<&[u8]> {
            ensure!(at + bytes <= b.len(), "{}: the file is incomplete", path.display());
            at += bytes;
            Ok(&b[at - bytes..at])
        };
        let f =
            |s: &[u8]| -> Vec<f32> { s.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
        let u =
            |s: &[u8]| -> Vec<u32> { s.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect() };
        let pos = f(take(h.verts * 12)?);
        let nrm = f(take(h.verts * 12)?);
        let uv = f(take(h.verts * 8)?);
        let col = take(h.verts * 4)?.to_vec();
        let (jn, wt) =
            if h.skinned { (take(h.verts * 4)?.to_vec(), take(h.verts * 4)?.to_vec()) } else { (vec![], vec![]) };
        let indices = u(take(h.tris * 12)?);
        let tri_material = u(take(h.tris * 4)?);
        ensure!(pos.iter().all(|v| v.is_finite()), "{}: invalid positions (NaN)", path.display());
        ensure!(
            indices.iter().all(|i| (*i as usize) < h.verts),
            "{}: an index points outside the mesh",
            path.display()
        );
        ensure!(
            tri_material.iter().all(|m| (*m as usize) < h.materials.len()),
            "{}: a triangle has an unknown material",
            path.display()
        );
        let v3 = |a: &[f32], i: usize| Vec3::new(a[i * 3], a[i * 3 + 1], a[i * 3 + 2]);
        let mut vertices: Vec<Vertex> = (0..h.verts)
            .map(|i| Vertex {
                pos: v3(&pos, i).into(),
                normal: pack_normal(v3(&nrm, i)),
                tangent: 0,
                uv: [uv[i * 2], uv[i * 2 + 1]],
                color: col[i * 4..i * 4 + 4].try_into().unwrap(),
            })
            .collect();
        if h.tangents {
            let t = f(take(h.verts * 16)?);
            vertices
                .iter_mut()
                .zip(t.chunks_exact(4))
                .for_each(|(v, t)| v.tangent = pack_tangent(Vec3::new(t[0], t[1], t[2]), t[3]));
        }
        let skin = if h.skinned {
            (0..h.verts)
                .map(|i| Skin {
                    joints: jn[i * 4..i * 4 + 4].try_into().unwrap(),
                    weights: wt[i * 4..i * 4 + 4].try_into().unwrap(),
                })
                .collect()
        } else {
            vec![]
        };
        Ok(Self { vertices, skin, indices, tri_material, materials: h.materials, bones: h.bones, tangents: h.tangents })
    }

    /// Doppelte Ecken verschmelzen, kaputte Dreiecke entfernen, Tangenten berechnen.
    fn clean(&mut self) {
        let n = self.vertices.len();
        let (count, remap) = if self.skin.is_empty() {
            meshopt::generate_vertex_remap(&self.vertices, Some(&self.indices))
        } else {
            let z: Vec<[u32; 10]> = self
                .vertices
                .iter()
                .zip(&self.skin)
                .map(|(v, s)| {
                    let mut o = [0u32; 10];
                    o[..8].copy_from_slice(bytemuck::cast_slice(std::slice::from_ref(v)));
                    o[8..].copy_from_slice(&[u32::from_ne_bytes(s.joints), u32::from_ne_bytes(s.weights)]);
                    o
                })
                .collect();
            meshopt::generate_vertex_remap(&z, Some(&self.indices))
        };
        let mut nv = vec![Vertex::default(); count];
        let mut ns = vec![Skin::default(); if self.skin.is_empty() { 0 } else { count }];
        for i in 0..n {
            let r = remap[i];
            if r != u32::MAX {
                nv[r as usize] = self.vertices[i];
                if !ns.is_empty() {
                    ns[r as usize] = self.skin[i];
                }
            }
        }
        for i in &mut self.indices {
            *i = remap[*i as usize];
        }
        self.vertices = nv;
        self.skin = ns;
        let mut idx = Vec::with_capacity(self.indices.len());
        let mut mat = Vec::with_capacity(self.tri_material.len());
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            let p = [0, 1, 2].map(|k| Vec3::from(self.vertices[t[k] as usize].pos));
            if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] && (p[1] - p[0]).cross(p[2] - p[0]).length_squared() > 1e-20
            {
                idx.extend_from_slice(t);
                mat.push(*m);
            }
        }
        self.indices = idx;
        self.tri_material = mat;
        if self.tangents {
            return;
        }

        let mut tan = vec![Vec3::ZERO; count];
        let mut bit = vec![Vec3::ZERO; count];
        for t in self.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|k| self.vertices[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            let w = v.map(|v| Vec2::from(v.uv));
            let (e1, e2, d1, d2) = (p[1] - p[0], p[2] - p[0], w[1] - w[0], w[2] - w[0]);
            let det = d1.x * d2.y - d2.x * d1.y;
            if det.abs() > 1e-16 {
                let (a, b) = ((e1 * d2.y - e2 * d1.y) / det, (e2 * d1.x - e1 * d2.x) / det);
                // Nach Dreiecksfläche gewichtet, Richtung zählt, nicht die UV-Größe.
                let area = e1.cross(e2).length();
                for &k in t {
                    tan[k as usize] += a.normalize_or_zero() * area;
                    bit[k as usize] += b.normalize_or_zero() * area;
                }
            }
        }
        for (i, v) in self.vertices.iter_mut().enumerate() {
            let nn = unpack_normal(v.normal);
            let t = (tan[i] - nn * nn.dot(tan[i])).try_normalize().unwrap_or_else(|| nn.any_orthonormal_vector());
            v.tangent = pack_tangent(t, nn.cross(t).dot(bit[i]));
        }
    }

    /// Materialnamen aus dem Kopf der Datei, ohne sie ganz zu lesen
    pub fn materials(path: &Path) -> Result<Vec<String>> {
        let mut f = std::fs::File::open(path)?;
        let mut n = [0; 8];
        f.read_exact(&mut n)?;
        let mut h = vec![0; u32::from_le_bytes(n[4..].try_into()?) as usize];
        f.read_exact(&mut h)?;
        Ok(serde_json::from_slice::<RawHead>(&h)?.materials)
    }
    /// `cut`: Materialien, deren Umriss die Textur ausschneidet. Ihre Blätter bleiben auch in der Ferne Karten.
    pub fn cook(mut self, cut: &[String]) -> Result<Mesh> {
        self.clean();
        if self.indices.is_empty() {
            bail!("the mesh contains no triangles");
        }
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for v in &self.vertices {
            lo = lo.min(v.pos.into());
            hi = hi.max(v.pos.into());
        }
        let center = (lo + hi) * 0.5;
        let radius = self.vertices.iter().map(|v| Vec3::from(v.pos).distance(center)).fold(0.0, f32::max);

        let adapter = VertexDataAdapter::new(bytemuck::cast_slice(&self.vertices), size_of::<Vertex>(), 0)?;
        let pos_id = meshopt::generate_position_remap(&adapter);
        // Ecken an Materialgrenzen bleiben auf allen Stufen fest, sonst entstehen Risse.
        let mut owner = vec![u32::MAX; self.vertices.len()];
        let mut fixed = vec![false; self.vertices.len()];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            for i in t {
                let p = pos_id[*i as usize] as usize;
                if owner[p] == u32::MAX {
                    owner[p] = *m;
                } else if owner[p] != *m {
                    fixed[p] = true;
                }
            }
        }
        // Normale, UV und Maske beeinflussen den Fehler, damit Kanten und Übergänge erhalten bleiben.
        // Jeder Knochen bekommt eine eigene Richtung. In Ruhe ist ein langer Körper gerade und ließe sich zu Dreiecken
        // über viele Wirbel vereinfachen, die in jeder Kurve herausstechen. So kostet das Überspringen von Knochen Fehler.
        let bone = |i: usize| -> [f32; 2] {
            let Some(s) = self.skin.get(i) else { return [0.0; 2] };
            (0..4).fold([0.0; 2], |a, k| {
                let (t, w) = (s.joints[k] as f32 * 2.399, s.weights[k] as f32 / 255.0);
                [a[0] + t.cos() * w, a[1] + t.sin() * w]
            })
        };
        let limb = {
            let mut l: Vec<f32> =
                self.bones.iter().filter(|b| b.parent >= 0).map(|b| b.pos.length()).filter(|l| *l > 0.01).collect();
            l.sort_by(f32::total_cmp);
            l.get(l.len() / 2).copied().unwrap_or(0.0)
        };
        let weight = [0.35, 0.35, 0.35, 0.15, 0.15, limb * 0.15, limb * 0.15];
        let attrs: Vec<f32> = self
            .vertices
            .iter()
            .enumerate()
            .flat_map(|(i, v)| {
                let (n, b) = (unpack_normal(v.normal), bone(i));
                [n.x, n.y, n.z, v.color[0] as f32 / 255.0, v.color[1] as f32 / 255.0, b[0], b[1]]
            })
            .collect();

        let mut out =
            Mesh { vertices: self.vertices.clone(), skin: std::mem::take(&mut self.skin), ..Default::default() };
        // Halme hängen neue Ecken an, deshalb kommen sie nach allen geschlossenen Flächen.
        let mut loose = vec![];
        let leafy = self.materials.iter().any(|m| cut.contains(m)) && out.skin.is_empty();
        for m in 0..self.materials.len() as u32 {
            let idx: Vec<u32> = self
                .indices
                .chunks_exact(3)
                .zip(&self.tri_material)
                .filter(|(_, k)| **k == m)
                .flat_map(|(t, _)| t.iter().copied())
                .collect();
            if idx.is_empty() {
                continue;
            }
            if let Some(parts) = tufts(&idx, &pos_id) {
                loose.push((parts, m));
            } else {
                // Eine Normale zählt als Fehler in Metern. An einem Zweig darf sie nicht so viel wiegen wie an einer Felswand.
                // Nur bei Pflanzen: Eiszapfen an einem Dach wären sonst schon auf der Straße davor verschwunden
                let thin =
                    if leafy { (part_size(&idx, &self.vertices, &pos_id) * 0.1 / 0.35).clamp(0.06, 1.0) } else { 1.0 };
                let weight = std::array::from_fn::<f32, 7, _>(|k| if k < 5 { weight[k] * thin } else { weight[k] });
                let first = out.clusters.len();
                hierarchy(&idx, m, &adapter, &attrs, &weight, &pos_id, &fixed, &mut out)?;
                if leafy {
                    // Zweige stecken im Laub. Was dort fehlt, fällt viel später auf als sein Maß in Metern sagt
                    let less = if part_size(&idx, &self.vertices, &pos_id) < 1.5 { 0.2 } else { 0.5 };
                    for c in &mut out.clusters[first..] {
                        c.lod_error *= less;
                        c.parent_error = if c.parent_error < f32::MAX { c.parent_error * less } else { f32::MAX };
                    }
                }
            }
        }
        // Kleine Felsen und Dinge behalten im Strahlennetz ihre Form, sonst liegt der Schatten auf der eigenen Oberfläche
        let floor = if loose.is_empty() { 14_000 } else { 2_000 };
        for (parts, m) in loose {
            let cards = cut.contains(&self.materials[m as usize]);
            out.info.cards |= cards;
            foliage(parts, m, cards, &mut out);
        }

        prune(&mut out, 1.5e-4);

        // Raytracing-Netz: ein Schnitt durch die Hierarchie mit begrenzter Dreieckszahl.
        let total = self.indices.len() / 3;
        // Gelände trägt weiche Streifschatten, dort fällt ein grobes Netz sofort auf.
        let target = if radius > 9.0 && !out.skin.is_empty() {
            180_000
        } else if radius > 150.0 {
            (total / 2).clamp(2_000, 1_600_000)
        } else if radius > 9.0 {
            (total / 2).clamp(2_000, 900_000)
        } else {
            (total / 4).clamp(floor, if out.skin.is_empty() { 160_000 } else { 60_000 })
        };
        let mut errs: Vec<f32> = out.clusters.iter().map(|c| c.lod_error).collect();
        errs.sort_by(f32::total_cmp);
        errs.dedup();
        let cut = rt_mesh(&mut out, &errs, target);
        let near = out.rt_materials.len() as u32;
        // Figuren in der Ferne: eigenes grobes Netz, das sich fast umsonst mitbewegen lässt
        let far = if out.skin.is_empty() { 0 } else { near };
        if far > 0 {
            rt_mesh(&mut out, &errs, if radius > 9.0 { 24_000 } else { 3_500 });
        }
        let need = if out.skin.is_empty() { vec![] } else { sort_by_need(&mut out, far as usize) };
        out.info = MeshInfo {
            version: MESH_VERSION,
            materials: self.materials,
            center,
            radius,
            min: lo,
            max: hi,
            bones: self.bones,
            source_tris: total,
            rt_error: cut,
            rt_far: far,
            need,
            lens: [0; 7],
            cards: out.info.cards,
        };
        Ok(out)
    }
}

/// Stufen weglassen, deren gröberer Ersatz höchstens `eps` Meter abweicht. Das sieht man auch aus 20 cm nicht,
/// spart bei Millionen-Netzen aber den größten Teil des Speichers.
fn prune(out: &mut Mesh, eps: f32) {
    let old = std::mem::take(&mut out.clusters);
    let (verts, tris) = (std::mem::take(&mut out.cluster_verts), std::mem::take(&mut out.cluster_tris));
    let mut at = vec![u32::MAX; out.vertices.len()];
    let (mut nv, mut ns) = (vec![], vec![]);
    for mut c in old.into_iter().filter(|c| c.parent_error > eps) {
        let (v, t) = (c.vert_off as usize, c.tri_off as usize);
        let (n, m) = ((c.counts & 0xff) as usize, (c.counts >> 8 & 0xff) as usize);
        (c.vert_off, c.tri_off) = (out.cluster_verts.len() as u32, out.cluster_tris.len() as u32);
        for i in &verts[v..v + n] {
            let slot = &mut at[*i as usize];
            if *slot == u32::MAX {
                *slot = nv.len() as u32;
                nv.push(out.vertices[*i as usize]);
                if !out.skin.is_empty() {
                    ns.push(out.skin[*i as usize]);
                }
            }
            out.cluster_verts.push(*slot);
        }
        out.cluster_tris.extend_from_slice(&tris[t..t + m]);
        if c.lod_error <= eps {
            c.lod_error = 0.0;
        }
        out.clusters.push(c);
    }
    (out.vertices, out.skin) = (nv, ns);
}

/// Raytracing-Netz als Schnitt durch die Hierarchie mit höchstens `target` Dreiecken anhängen. Liefert den Fehler.
fn rt_mesh(out: &mut Mesh, errs: &[f32], target: usize) -> f32 {
    let tris_at = |e: f32| {
        out.clusters
            .iter()
            .filter(|c| c.lod_error <= e && c.parent_error > e)
            .map(|c| (c.counts >> 8 & 0xff) as usize)
            .sum::<usize>()
    };
    let (mut a, mut b) = (0, errs.len() - 1);
    while a < b {
        let mid = (a + b) / 2;
        if tris_at(errs[mid]) <= target { b = mid } else { a = mid + 1 }
    }
    let cut = errs[a];
    for c in out.clusters.iter().filter(|c| c.lod_error <= cut && c.parent_error > cut) {
        for t in 0..(c.counts >> 8 & 0xff) {
            let w = out.cluster_tris[(c.tri_off + t) as usize];
            for k in 0..3 {
                out.rt_indices.push(out.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize]);
            }
            out.rt_materials.push(c.counts >> 16);
        }
    }
    cut
}

/// Ecken so ordnen, dass jede gröbere Stufe mit einem kürzeren Anfang auskommt. Ganz vorne steht das grobe
/// Raytracing-Netz. Eine ferne Figur verformt dadurch ein paar tausend Ecken statt aller.
fn sort_by_need(out: &mut Mesh, far: usize) -> Vec<(f32, u32)> {
    let mut need = vec![0f32; out.vertices.len()];
    for c in &out.clusters {
        for v in &out.cluster_verts[c.vert_off as usize..(c.vert_off + (c.counts & 0xff)) as usize] {
            need[*v as usize] = need[*v as usize].max(c.parent_error);
        }
    }
    for v in &out.rt_indices[far * 3..] {
        need[*v as usize] = f32::INFINITY;
    }
    let mut order: Vec<u32> = (0..need.len() as u32).collect();
    order.sort_by(|a, b| need[*b as usize].total_cmp(&need[*a as usize]).then(a.cmp(b)));
    let mut at = vec![0u32; order.len()];
    order.iter().enumerate().for_each(|(i, o)| at[*o as usize] = i as u32);
    out.vertices = order.iter().map(|o| out.vertices[*o as usize]).collect();
    out.skin = order.iter().map(|o| out.skin[*o as usize]).collect();
    out.cluster_verts.iter_mut().chain(&mut out.rt_indices).for_each(|v| *v = at[*v as usize]);
    // Stützstellen: 40 Fehlergrenzen von fein nach grob
    let mut table = vec![(0.0, order.len() as u32)];
    for k in 0..40 {
        let e = 2e-5 * 1.35f32.powi(k);
        table.push((e, order.partition_point(|o| need[*o as usize] > e) as u32));
    }
    table
}

/// Halbmesser der zusammenhängenden Teile, nach Zahl der Dreiecke gemittelt
fn part_size(idx: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let (parts, mut sum) = (loose(idx, pos_id), 0.0);
    for p in &parts {
        let (lo, hi) = p
            .iter()
            .map(|i| Vec3::from(verts[*i as usize].pos))
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        sum += lo.distance(hi) * 0.5 * p.len() as f32;
    }
    sum / idx.len().max(1) as f32
}

/// Nadeln, Gras und Haare bestehen aus tausenden losen Halmen. Normale Vereinfachung löscht sie
/// einfach, der Baum wäre in der Ferne kahl. Solche Netze werden in ihre Halme zerlegt.
fn tufts(idx: &[u32], pos_id: &[u32]) -> Option<Vec<Vec<u32>>> {
    let parts = loose(idx, pos_id);
    let small = parts.iter().all(|p| p.len() / 3 <= 60);
    (parts.len() > 200 && small).then_some(parts)
}

/// In zusammenhängende Teile zerlegen
fn loose(idx: &[u32], pos_id: &[u32]) -> Vec<Vec<u32>> {
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    let mut up: Vec<u32> = (0..pos_id.len() as u32).collect();
    for t in idx.chunks_exact(3) {
        let a = root(&mut up, pos_id[t[0] as usize]);
        for k in [1, 2] {
            let b = root(&mut up, pos_id[t[k] as usize]);
            up[b as usize] = a;
        }
    }
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut parts: Vec<Vec<u32>> = vec![];
    for t in idx.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        let s = *slot.entry(r).or_insert_with(|| {
            parts.push(vec![]);
            parts.len() - 1
        });
        parts[s].extend_from_slice(t);
    }
    parts
}

/// Ein Halm als flaches Dreieck: breite Wurzel, spitzes Ende.
#[derive(Clone, Copy)]
struct Blade {
    root: Vec3,
    tip: Vec3,
    side: Vec3,
    width: f32,
    /// Abweichung vom ursprünglichen Halm.
    err: f32,
    normal: Vec3,
    ends: [u32; 2],
    color: [[f32; 4]; 2],
    /// Mitte des Halms in der Textur. Ausgeschnittene Blätter sind dort sicher nicht durchsichtig
    uv: Option<Vec2>,
    /// Blattkarte mit eigenem Texturausschnitt: bleibt ein Viereck, dessen Umriss die Textur ausschneidet
    card: Option<[Vec2; 4]>,
}

fn blade(part: &[u32], verts: &[Vertex], cards: bool) -> Blade {
    let p = |i: u32| Vec3::from(verts[i as usize].pos);
    let far = |o: Vec3| {
        part.iter().copied().max_by(|a, b| p(*a).distance_squared(o).total_cmp(&p(*b).distance_squared(o))).unwrap()
    };
    let mid = part.iter().map(|i| p(*i)).sum::<Vec3>() / part.len() as f32;
    let a = far(mid);
    let b = far(p(a));
    let axis = (p(b) - p(a)).normalize_or(Vec3::Y);
    let len = p(a).distance(p(b)).max(1e-5);
    let (mut spread, mut n, mut wide, mut err, mut area) = ([0.0f32; 2], Vec3::ZERO, Vec3::ZERO, 0.0f32, 0.0f32);
    for i in part {
        let d = p(*i) - p(a);
        let t = d.dot(axis);
        let off = d - axis * t;
        let h = (t > len * 0.5) as usize;
        spread[h] = spread[h].max(off.length());
        err = err.max(off.length());
        wide = if off.length_squared() > wide.length_squared() { off } else { wide };
        n += unpack_normal(verts[*i as usize].normal);
    }
    for t in part.chunks_exact(3) {
        area += (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).length() * 0.5;
    }
    let (r, e) = if spread[0] >= spread[1] { (a, b) } else { (b, a) };
    let col = |i: u32| verts[i as usize].color.map(|c| c as f32);
    if cards && let Some(c) = card(part, verts, p(a), axis, len, wide, (r, e), n) {
        return c;
    }
    Blade {
        root: p(r),
        tip: p(e),
        side: wide.try_normalize().unwrap_or_else(|| axis.any_orthonormal_vector()),
        // Von allen Seiten betrachtet zeigt ein Halm im Mittel ein Viertel seiner Oberfläche,
        // ein flaches Dreieck die Hälfte seiner Fläche.
        width: area / len,
        // Beeren und andere Knubbel würden als ein einziges Dreieck viel zu breit.
        err: err.max((area / len * 0.5 - err) * 0.7),
        normal: n.normalize_or(Vec3::Y),
        ends: [r, e],
        color: [col(r), col(e)],
        uv: cards.then(|| part.iter().map(|i| Vec2::from(verts[*i as usize].uv)).sum::<Vec2>() / part.len() as f32),
        card: None,
    }
}

/// Blätter und Halme mit Textur: ein Viereck um den ganzen Teil, die UV folgen der Fläche als lineare Abbildung.
#[allow(clippy::too_many_arguments)]
fn card(
    part: &[u32],
    verts: &[Vertex],
    a: Vec3,
    axis: Vec3,
    len: f32,
    wide: Vec3,
    (root, tip): (u32, u32),
    n: Vec3,
) -> Option<Blade> {
    let side = wide.try_normalize()?;
    let uv = |i: u32| Vec2::from(verts[i as usize].uv);
    let used: f32 = part.chunks_exact(3).map(|t| (uv(t[1]) - uv(t[0])).perp_dot(uv(t[2]) - uv(t[0])).abs()).sum();
    if used < 1e-7 {
        return None;
    }
    let (mut lo, mut hi, mut flat) = (Vec2::MAX, Vec2::MIN, 0.0f32);
    let up = axis.cross(side);
    // Kleinste Quadrate: uv = c + s * längs + q * quer
    let (mut m, mut r) = (glam::Mat3::ZERO, [Vec3::ZERO; 2]);
    for i in part {
        let d = Vec3::from(verts[*i as usize].pos) - a;
        let c = Vec2::new(d.dot(axis) / len, d.dot(side) / len);
        (lo, hi, flat) = (lo.min(c), hi.max(c), flat.max(d.dot(up).abs()));
        let k = Vec3::new(1.0, c.x, c.y);
        m += glam::Mat3::from_cols(k * k.x, k * k.y, k * k.z);
        let t = uv(*i);
        (r[0], r[1]) = (r[0] + k * t.x, r[1] + k * t.y);
    }
    if m.determinant().abs() < 1e-9 || hi.y - lo.y < 1e-4 {
        return None;
    }
    let (u, v) = (m.inverse() * r[0], m.inverse() * r[1]);
    let at = |s: f32, q: f32| Vec2::new(u.dot(Vec3::new(1.0, s, q)), v.dot(Vec3::new(1.0, s, q)));
    // Gebogene Halme liegen gerade in der Textur. Ein Viereck darum zeigte fremde Stücke, sie bleiben ein schmales Dreieck
    let diag = at(lo.x, lo.y).distance(at(hi.x, hi.y)).max(1e-6);
    let off = part
        .iter()
        .map(|i| {
            let d = Vec3::from(verts[*i as usize].pos) - a;
            at(d.dot(axis) / len, d.dot(side) / len).distance(uv(*i)) / diag
        })
        .fold(0.0, f32::max);
    let cross = at(0.0, lo.y).distance(at(0.0, hi.y)) / diag;
    if off > 0.10 || off > cross * 0.2 {
        return None;
    }
    // `a` ist das eine Ende. Die Wurzel kann auch das andere sein, dann nur die Farben tauschen
    let base = a + side * (lo.y + hi.y) * 0.5 * len;
    let col = |i: u32| verts[i as usize].color.map(|c| c as f32);
    let near = Vec3::from(verts[root as usize].pos).distance_squared(a)
        < Vec3::from(verts[tip as usize].pos).distance_squared(a);
    let ends = if near { [root, tip] } else { [tip, root] };
    Some(Blade {
        root: base + axis * lo.x * len,
        tip: base + axis * hi.x * len,
        side,
        width: (hi.y - lo.y) * len,
        err: (flat * 0.35).max(off * len * 0.6),
        normal: n.normalize_or(Vec3::Y),
        ends,
        color: ends.map(col),
        uv: Some(at(0.5, 0.0)),
        card: Some([at(lo.x, lo.y), at(lo.x, hi.y), at(hi.x, hi.y), at(hi.x, lo.y)]),
    })
}

/// Reihenfolge, in der benachbarte Halme beieinander liegen (rekursive Halbierung).
fn by_place(ids: &mut [u32], at: &[Vec3]) {
    if ids.len() <= 8 {
        return;
    }
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for i in ids.iter() {
        lo = lo.min(at[*i as usize]);
        hi = hi.max(at[*i as usize]);
    }
    let d = hi - lo;
    let k = if d.x >= d.y && d.x >= d.z {
        0
    } else if d.y >= d.z {
        1
    } else {
        2
    };
    let m = ids.len() / 2;
    ids.select_nth_unstable_by(m, |a, b| at[*a as usize][k].total_cmp(&at[*b as usize][k]));
    let (l, r) = ids.split_at_mut(m);
    rayon::join(|| by_place(l, at), || by_place(r, at));
}

/// Detailstufen für Halme: jede Stufe hat halb so viele, dafür doppelt so breite Halme.
/// Fläche, Farbe und Umriss bleiben dadurch gleich, die Zahl der Dreiecke sinkt.
fn foliage(parts: Vec<Vec<u32>>, mat: u32, cards: bool, out: &mut Mesh) {
    const PER: usize = MAX_V / 3;
    const GROUP: usize = 4;
    let base: Vec<Blade> = parts.par_iter().map(|p| blade(p, &out.vertices, cards)).collect();
    let at: Vec<Vec3> = base.iter().map(|b| (b.root + b.tip) * 0.5).collect();
    let mut order: Vec<u32> = (0..parts.len() as u32).collect();
    by_place(&mut order, &at);

    let hull = |pts: &[Vec3]| -> [f32; 4] {
        let (lo, hi) = pts.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let c = (lo + hi) * 0.5;
        let r = pts.iter().map(|p| p.distance(c)).fold(0.0, f32::max);
        [c.x, c.y, c.z, r]
    };
    let put = |out: &mut Mesh, idx: &[u32], lod: Option<([f32; 4], f32)>| -> usize {
        let mut v: Vec<u32> = vec![];
        let (vo, to) = (out.cluster_verts.len() as u32, out.cluster_tris.len() as u32);
        for t in idx.chunks_exact(3) {
            let k = [0, 1, 2].map(|k| {
                v.iter().position(|x| *x == t[k]).unwrap_or_else(|| {
                    v.push(t[k]);
                    v.len() - 1
                }) as u32
            });
            out.cluster_tris.push(k[0] | k[1] << 8 | k[2] << 16);
        }
        let pts: Vec<Vec3> = v.iter().map(|i| out.vertices[*i as usize].pos.into()).collect();
        let own = hull(&pts);
        let (s, e) = lod.unwrap_or((own, 0.0));
        let counts = v.len() as u32 | ((idx.len() / 3) as u32) << 8 | mat << 16;
        out.cluster_verts.extend(v);
        out.clusters.push(Cluster {
            sphere: own,
            cone: [0, 0, 0, 127],
            vert_off: vo,
            tri_off: to,
            counts,
            lod_sphere: s,
            parent_sphere: s,
            lod_error: e,
            parent_error: f32::MAX,
        });
        out.clusters.len() - 1
    };

    // Stufe 0: die unveränderten Halme, zu vollen Clustern gepackt.
    struct Pack {
        slot: usize,
        blades: Vec<Blade>,
        sphere: [f32; 4],
        err: f32,
    }
    let mut level: Vec<Pack> = vec![];
    let (mut idx, mut mine, mut nv) = (vec![], vec![], 0);
    for (n, i) in order.iter().enumerate() {
        let part = &parts[*i as usize];
        let mut u = part.clone();
        u.sort_unstable();
        u.dedup();
        if !mine.is_empty() && (nv + u.len() > MAX_V || (idx.len() + part.len()) / 3 > MAX_T) {
            let slot = put(out, &idx, None);
            level.push(Pack { slot, blades: std::mem::take(&mut mine), sphere: out.clusters[slot].sphere, err: 0.0 });
            idx.clear();
            nv = 0;
        }
        idx.extend_from_slice(part);
        mine.push(base[*i as usize]);
        nv += u.len();
        if n + 1 == order.len() {
            let slot = put(out, &idx, None);
            level.push(Pack { slot, blades: std::mem::take(&mut mine), sphere: out.clusters[slot].sphere, err: 0.0 });
        }
    }
    let skinned = !out.skin.is_empty();
    let mut first = true;
    let mut seed = 0x9e37_79b9u32;
    while level.len() > 1 {
        let mut next = vec![];
        // Große Blätter füllen allein einen Cluster. Als Karten passen viele zusammen
        let per = level.iter().map(|p| p.blades.len()).sum::<usize>().div_ceil(level.len());
        for g in level.chunks(if first { (MAX_V / per).clamp(GROUP, 16) } else { GROUP }) {
            let all: Vec<Blade> = g.iter().flat_map(|p| p.blades.iter().copied()).collect();
            // Die erste Stufe macht nur flach, danach verschmelzen je zwei Nachbarn.
            let made: Vec<Blade> = if first {
                all
            } else {
                all.chunks(2)
                    .map(|c| {
                        let [a, b] = c else { return c[0] };
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        let (k, o) = if seed & 1 == 0 { (a, b) } else { (b, a) };
                        let mut m = *k;
                        let len = k.root.distance(k.tip);
                        if k.card.is_some() {
                            // Die verschwundene Karte geht als Größe in die andere ein
                            let g =
                                (1.0 + (o.width * o.root.distance(o.tip) / (k.width * len).max(1e-9)).min(1.6)).sqrt();
                            let c = (k.root + k.tip) * 0.5;
                            (m.root, m.tip, m.width) = (c + (k.root - c) * g, c + (k.tip - c) * g, k.width * g);
                            m.err = a.err.max(b.err).max((m.width * len * g).sqrt() * 0.5);
                            for e in 0..2 {
                                for c in 0..3 {
                                    m.color[e][c] = (a.color[e][c] + b.color[e][c]) * 0.5;
                                }
                            }
                            return m;
                        }
                        let mut w = k.width + o.width * o.root.distance(o.tip) / len.max(1e-5);
                        // Sehr breite Halme wachsen auch in die Länge, damit sie Halme bleiben.
                        let (limit, mut grown) = (len * 0.4, 0.0);
                        if w > limit {
                            let s = (w / limit).sqrt();
                            m.tip = m.root + (m.tip - m.root) * s;
                            w /= s;
                            grown = len * (s - 1.0);
                        }
                        m.width = w;
                        // Pelzkragen würden sonst in der Ferne stachelig. Bäume dürfen etwas mehr ausfransen.
                        // Stehen die beiden weit auseinander, ist die Pflanze licht: dort fiele ein breiter Halm als Pfeilspitze auf.
                        let gap = (a.root + a.tip).distance(b.root + b.tip) * 0.5;
                        m.err = a.err.max(b.err).max(w * 0.5).max((gap - len * 0.5) * 0.3)
                            + if skinned { grown * 0.5 } else { 0.0 };
                        m.normal = (a.normal + b.normal).normalize_or(k.normal);
                        for e in 0..2 {
                            for c in 0..3 {
                                m.color[e][c] = (a.color[e][c] + b.color[e][c]) * 0.5;
                            }
                        }
                        m
                    })
                    .collect()
            };
            let mut c = Vec3::ZERO;
            for p in g {
                c += Vec3::new(p.sphere[0], p.sphere[1], p.sphere[2]) / g.len() as f32;
            }
            let r = g
                .iter()
                .map(|p| c.distance(Vec3::new(p.sphere[0], p.sphere[1], p.sphere[2])) + p.sphere[3])
                .fold(0.0, f32::max);
            let sphere = [c.x, c.y, c.z, r];
            let mean = made.iter().map(|b| b.err).sum::<f32>() / made.len() as f32;
            let err = g.iter().map(|p| p.err).fold(mean, f32::max) * 1.0001 + 1e-7;
            for p in g {
                out.clusters[p.slot].parent_sphere = sphere;
                out.clusters[p.slot].parent_error = err;
            }
            for part in made.chunks(if made.iter().any(|b| b.card.is_some()) { MAX_V / 4 } else { PER }) {
                let mut idx = vec![];
                for b in part {
                    let n = out.vertices.len() as u32;
                    let axis = (b.tip - b.root).normalize_or(Vec3::Y);
                    let half = b.side * b.width * 0.5;
                    let quad = [(b.root - half, 0), (b.root + half, 0), (b.tip + half, 1), (b.tip - half, 1)];
                    let corners = if b.card.is_some() { &quad[..] } else { &[quad[0], quad[1], (b.tip, 1)] };
                    for (k, (p, e)) in corners.iter().copied().enumerate() {
                        let src = out.vertices[b.ends[e] as usize].uv;
                        out.vertices.push(Vertex {
                            pos: p.into(),
                            normal: pack_normal(b.normal),
                            tangent: pack_tangent(axis, 1.0),
                            uv: b.card.map(|c| c[k]).or(b.uv).map_or(src, |u| u.into()),
                            color: b.color[e].map(|c| c.round() as u8),
                        });
                        if skinned {
                            let s = out.skin[b.ends[e] as usize];
                            out.skin.push(s);
                        }
                    }
                    idx.extend([n, n + 1, n + 2]);
                    if b.card.is_some() {
                        idx.extend([n, n + 2, n + 3]);
                    }
                }
                let slot = put(out, &idx, Some((sphere, err)));
                next.push(Pack { slot, blades: part.to_vec(), sphere, err });
            }
        }
        let stuck = !first && next.len() >= level.len();
        first = false;
        level = next;
        if stuck {
            break;
        }
    }
}

/// Schuppen, Federn, Ringe: Fallen kleine lose Teile beim Vereinfachen weg, meldet der Vereinfacher kaum Fehler, obwohl
/// ein Loch bleibt. Hier zählt deshalb die verlorene Fläche als Fehler, gemessen an der Größe der Teile.
fn missing(from: &[u32], to: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let area = |t: &[u32]| -> f32 {
        t.chunks_exact(3)
            .map(|t| {
                let v = [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].pos));
                (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5
            })
            .sum()
    };
    let (a, b) = (area(from), area(to));
    if b > a * 0.85 {
        return 0.0;
    }
    let mut up: HashMap<u32, u32> = HashMap::new();
    fn root(up: &mut HashMap<u32, u32>, mut i: u32) -> u32 {
        while let Some(&n) = up.get(&i).filter(|n| **n != i) {
            i = n;
        }
        up.insert(i, i);
        i
    }
    for t in from.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        for k in 1..3 {
            let q = root(&mut up, pos_id[t[k] as usize]);
            up.insert(q, r);
        }
    }
    let parts = up.iter().filter(|(a, b)| a == b).count().max(1);
    ((a - b) / parts as f32).sqrt() * 0.5
}

struct Node {
    idx: Vec<u32>,
    slot: usize,
}

fn hierarchy(
    idx: &[u32],
    mat: u32,
    vd: &VertexDataAdapter,
    attrs: &[f32],
    weight: &[f32],
    pos_id: &[u32],
    fixed: &[bool],
    out: &mut Mesh,
) -> Result<()> {
    let verts = &out.vertices.clone();
    let lost = !out.skin.is_empty();
    let split = |idx: &[u32]| -> Vec<(Vec<u32>, Vec<u8>)> {
        let ms = meshopt::build_meshlets(idx, vd, MAX_V, MAX_T, 0.4);
        ms.iter().map(|m| (m.vertices.to_vec(), m.triangles.to_vec())).collect()
    };
    let mut emit = |parts: Vec<(Vec<u32>, Vec<u8>)>, sphere: Option<([f32; 4], f32)>| -> Vec<Node> {
        parts
            .into_iter()
            .map(|(v, t)| {
                let idx: Vec<u32> = t.iter().map(|k| v[*k as usize]).collect();
                let b = meshopt::compute_cluster_bounds(&idx, vd);
                let own = [b.center[0], b.center[1], b.center[2], b.radius];
                let (ls, le) = sphere.unwrap_or((own, 0.0));
                let c = Cluster {
                    sphere: own,
                    cone: [b.cone_axis_s8[0], b.cone_axis_s8[1], b.cone_axis_s8[2], b.cone_cutoff_s8],
                    vert_off: out.cluster_verts.len() as u32,
                    tri_off: out.cluster_tris.len() as u32,
                    counts: v.len() as u32 | ((t.len() / 3) as u32) << 8 | mat << 16,
                    lod_sphere: ls,
                    parent_sphere: ls,
                    lod_error: le,
                    parent_error: f32::MAX,
                };
                out.cluster_verts.extend_from_slice(&v);
                out.cluster_tris
                    .extend(t.chunks_exact(3).map(|t| t[0] as u32 | (t[1] as u32) << 8 | (t[2] as u32) << 16));
                out.clusters.push(c);
                Node { idx, slot: out.clusters.len() - 1 }
            })
            .collect()
    };
    // Die Schließung `emit` hält `out`, deshalb werden Eltern-Angaben gesammelt und am Ende eingetragen.
    let mut lod: HashMap<usize, ([f32; 4], f32)> = HashMap::new();
    let mut parents: Vec<(usize, [f32; 4], f32)> = vec![];
    let mut level = emit(split(idx), None);
    for n in &level {
        let b = meshopt::compute_cluster_bounds(&n.idx, vd);
        lod.insert(n.slot, ([b.center[0], b.center[1], b.center[2], b.radius], 0.0));
    }
    while level.len() > 1 {
        let flat: Vec<u32> = level.iter().flat_map(|n| n.idx.iter().map(|i| pos_id[*i as usize])).collect();
        let counts: Vec<u32> = level.iter().map(|n| n.idx.len() as u32).collect();
        let mut part = vec![0u32; level.len()];
        // Lose Teile wie Zweige haben keine gemeinsamen Ecken, sie finden über ihre Lage zusammen
        let np = meshopt::partition_clusters_with_positions(&mut part, &flat, &counts, vd, 8);
        let mut groups: Vec<Vec<usize>> = vec![vec![]; np];
        for (i, g) in part.iter().enumerate() {
            groups[*g as usize].push(i);
        }
        // Ecken, die sich mehrere Gruppen teilen, dürfen sich nicht bewegen.
        let mut seen = vec![u32::MAX; verts.len()];
        let mut lock = fixed.to_vec();
        for (g, ms) in groups.iter().enumerate() {
            for m in ms {
                for i in &level[*m].idx {
                    let q = pos_id[*i as usize] as usize;
                    if seen[q] == u32::MAX {
                        seen[q] = g as u32;
                    } else if seen[q] != g as u32 {
                        lock[q] = true;
                    }
                }
            }
        }
        let locks: Vec<bool> = (0..verts.len()).map(|i| lock[pos_id[i] as usize]).collect();
        type Made = Option<(Vec<(Vec<u32>, Vec<u8>)>, [f32; 4], f32)>;
        let made: Vec<Made> = groups
            .par_iter()
            .map(|ms| {
                let merged: Vec<u32> = ms.iter().flat_map(|m| level[*m].idx.iter().copied()).collect();
                let target = merged.len() / 3 / 2 * 3;
                let mut err = 0.0;
                let base = SimplifyOptions::Sparse | SimplifyOptions::ErrorAbsolute;
                let mut less = |how| {
                    meshopt::simplify_with_attributes_and_locks(
                        &merged,
                        vd,
                        attrs,
                        weight,
                        weight.len() * 4,
                        &locks,
                        target,
                        f32::MAX,
                        how,
                        Some(&mut err),
                    )
                };
                let enough = |r: &[u32]| !r.is_empty() && r.len() as f32 <= merged.len() as f32 * 0.85;
                // Was kleiner ist als der Fehler, darf in der Ferne ganz verschwinden
                let mut r = less(if lost { base } else { base | SimplifyOptions::Prune });
                if !enough(&r) && !lost {
                    // Zu viele Texturnähte: darüber hinweg vereinfachen. Der Fehler zählt dafür mehr, so kommt es erst weit weg vor
                    r = less(base | SimplifyOptions::Prune | SimplifyOptions::Permissive);
                    let size = lod[&level[ms[0]].slot].0[3];
                    err = err.max(size * 0.012);
                }
                if !enough(&r) {
                    return None;
                }
                // Hülle und Fehler wachsen nach oben immer an, so ist der Schnitt eindeutig.
                let sph: Vec<[f32; 4]> = ms.iter().map(|m| lod[&level[*m].slot].0).collect();
                let c = sph.iter().map(|s| Vec3::new(s[0], s[1], s[2])).sum::<Vec3>() / sph.len() as f32;
                let rad = sph.iter().map(|s| c.distance(Vec3::new(s[0], s[1], s[2])) + s[3]).fold(0.0, f32::max);
                if lost {
                    err = err.max(missing(&merged, &r, verts, pos_id));
                }
                let e = ms.iter().map(|m| lod[&level[*m].slot].1).fold(err, f32::max);
                Some((split(&r), [c.x, c.y, c.z, rad], e * 1.0001 + 1e-7))
            })
            .collect();
        let size = |l: &[Node]| l.iter().map(|n| n.idx.len()).sum::<usize>();
        let before = size(&level);
        let mut next = vec![];
        for (ms, r) in groups.iter().zip(made) {
            let Some((parts, sph, e)) = r else {
                // Diese Gruppe sperrt sich. In der nächsten Runde bekommt sie andere Nachbarn
                next.extend(ms.iter().map(|m| Node { idx: level[*m].idx.clone(), slot: level[*m].slot }));
                continue;
            };
            for m in ms {
                parents.push((level[*m].slot, sph, e));
            }
            let nodes = emit(parts, Some((sph, e)));
            for n in &nodes {
                lod.insert(n.slot, (sph, e));
            }
            next.extend(nodes);
        }
        // Kein Fortschritt mehr: diese Stufe bleibt die gröbste.
        let stuck = size(&next) * 100 > before * 97;
        level = next;
        if stuck {
            break;
        }
    }
    for (slot, s, e) in parents {
        out.clusters[slot].parent_sphere = s;
        out.clusters[slot].parent_error = e;
    }
    Ok(())
}

impl Mesh {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut info = self.info.clone();
        let parts: [&[u8]; 7] = [
            bytemuck::cast_slice(&self.vertices),
            bytemuck::cast_slice(&self.skin),
            bytemuck::cast_slice(&self.clusters),
            bytemuck::cast_slice(&self.cluster_verts),
            bytemuck::cast_slice(&self.cluster_tris),
            bytemuck::cast_slice(&self.rt_indices),
            bytemuck::cast_slice(&self.rt_materials),
        ];
        info.lens = parts.map(|p| p.len());
        let head = serde_json::to_vec(&info)?;
        let tmp = path.with_extension("tmp");
        let mut z = zstd::Encoder::new(std::fs::File::create(&tmp)?, 3)?;
        z.multithread(4).ok();
        z.write_all(&(head.len() as u32).to_le_bytes())?;
        z.write_all(&head)?;
        for p in parts {
            z.write_all(p)?;
        }
        z.finish()?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }
    /// Nur die Kopfdaten: Maße, Materialien, Knochen
    pub fn info(path: &Path) -> Result<MeshInfo> {
        let mut z =
            zstd::Decoder::new(std::fs::File::open(path).with_context(|| format!("{} is missing", path.display()))?)?;
        let mut n = [0; 4];
        z.read_exact(&mut n)?;
        let mut head = vec![0; u32::from_le_bytes(n) as usize];
        z.read_exact(&mut head)?;
        let info: MeshInfo = serde_json::from_slice(&head)?;
        ensure!(
            info.version == MESH_VERSION,
            "{}: outdated format, version {} instead of {MESH_VERSION}",
            path.display(),
            info.version
        );
        Ok(info)
    }
    pub fn load(path: &Path) -> Result<Self> {
        let mut z =
            zstd::Decoder::new(std::fs::File::open(path).with_context(|| format!("{} is missing", path.display()))?)?;
        let mut n = [0; 4];
        z.read_exact(&mut n)?;
        let mut head = vec![0; u32::from_le_bytes(n) as usize];
        z.read_exact(&mut head)?;
        let info: MeshInfo = serde_json::from_slice(&head)?;
        ensure!(
            info.version == MESH_VERSION,
            "{}: outdated format, version {} instead of {MESH_VERSION}",
            path.display(),
            info.version
        );
        fn get<T: Pod + Zeroable>(z: &mut impl Read, bytes: usize) -> Result<Vec<T>> {
            let mut v = vec![T::zeroed(); bytes / size_of::<T>()];
            z.read_exact(bytemuck::cast_slice_mut(&mut v))?;
            Ok(v)
        }
        let l = info.lens;
        Ok(Self {
            vertices: get(&mut z, l[0])?,
            skin: get(&mut z, l[1])?,
            clusters: get(&mut z, l[2])?,
            cluster_verts: get(&mut z, l[3])?,
            cluster_tris: get(&mut z, l[4])?,
            rt_indices: get(&mut z, l[5])?,
            rt_materials: get(&mut z, l[6])?,
            info,
        })
    }
    /// Ecken, die eine Darstellung mit höchstens diesem Fehler braucht
    pub fn need(info: &MeshInfo, error: f32) -> u32 {
        info.need.iter().rev().find(|n| n.0 <= error).map_or(u32::MAX, |n| n.1)
    }
    /// Inverse Bindematrizen der Knochen.
    pub fn inverse_bind(&self) -> Vec<Mat4> {
        let mut w: Vec<Mat4> = vec![];
        for b in &self.info.bones {
            let l = Mat4::from_rotation_translation(b.rot, b.pos);
            w.push(if b.parent < 0 { l } else { w[b.parent as usize] * l });
        }
        w.iter().map(|m| m.inverse()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bumpy(n: u32) -> RawMesh {
        let mut m = RawMesh { materials: vec!["a".into(), "b".into()], ..Default::default() };
        for y in 0..=n {
            for x in 0..=n {
                let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
                m.vertices.push(Vertex {
                    pos: [u * 10.0, (u * 30.0).sin() * (v * 25.0).cos() * 0.2, v * 10.0],
                    normal: pack_normal(Vec3::Y),
                    uv: [u, v],
                    color: [255; 4],
                    ..Default::default()
                });
            }
        }
        for y in 0..n {
            for x in 0..n {
                let i = y * (n + 1) + x;
                m.indices.extend([i, i + n + 1, i + 1, i + 1, i + n + 1, i + n + 2]);
                let mat = (x > n / 2) as u32;
                m.tri_material.extend([mat, mat]);
            }
        }
        m
    }

    /// Jeder Schnitt durch die Hierarchie muss die Fläche genau einmal und ohne Risse abdecken.
    #[test]
    fn every_lod_cut_is_watertight() {
        let m = bumpy(160).cook(&[]).unwrap();
        let mut errs: Vec<f32> = m.clusters.iter().map(|c| c.lod_error).collect();
        errs.sort_by(f32::total_cmp);
        let mut last = usize::MAX;
        for q in [0.0, 0.3, 0.6, 0.8, 0.95, 1.0] {
            let e = errs[((errs.len() - 1) as f32 * q) as usize];
            let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
            let mut tris = 0;
            for c in m.clusters.iter().filter(|c| c.lod_error <= e && c.parent_error > e) {
                for t in 0..(c.counts >> 8 & 0xff) {
                    let w = m.cluster_tris[(c.tri_off + t) as usize];
                    let v = [0, 1, 2].map(|k| {
                        m.vertices[m.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize] as usize]
                            .pos
                            .map(f32::to_bits)
                    });
                    for k in 0..3 {
                        let (a, b) = (v[k], v[(k + 1) % 3]);
                        *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += 1;
                    }
                    tris += 1;
                }
            }
            // Randkanten dürfen nur am Außenrand des Gitters liegen.
            for ((a, b), n) in &edges {
                if *n == 1 {
                    let on = |p: &[u32; 3]| {
                        let (x, z) = (f32::from_bits(p[0]), f32::from_bits(p[2]));
                        x == 0.0 || x == 10.0 || z == 0.0 || z == 10.0
                    };
                    assert!(on(a) && on(b), "crack at error {e}");
                }
                assert!(*n <= 2, "duplicate surface at error {e}");
            }
            assert!(tris <= last);
            last = tris;
        }
        assert!(last < 160 * 160 * 2 / 20, "the coarsest level still has {last} triangles");
    }

    /// Halme dürfen in der Ferne weniger werden, aber nicht verschwinden: die Fläche bleibt gleich.
    #[test]
    fn needles_keep_their_area() {
        let mut m = RawMesh { materials: vec!["a".into()], ..Default::default() };
        let mut s = 1u32;
        let mut rnd = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 8) as f32 / (1 << 24) as f32
        };
        for _ in 0..4000 {
            let o = Vec3::new(rnd(), rnd(), rnd()) * 3.0;
            let d = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize() * 0.1;
            let w = d.any_orthonormal_vector() * 0.004;
            let q = d.normalize().cross(w);
            let n = m.vertices.len() as u32;
            for p in [o - w, o + w, o + q, o + d] {
                m.vertices.push(Vertex {
                    pos: p.into(),
                    normal: pack_normal(Vec3::Y),
                    color: [255; 4],
                    ..Default::default()
                });
            }
            m.indices.extend([n, n + 1, n + 3, n + 1, n + 2, n + 3, n + 2, n, n + 3]);
            m.tri_material.extend([0; 3]);
        }
        let m = m.cook(&[]).unwrap();
        let mut errs: Vec<f32> = m.clusters.iter().map(|c| c.lod_error).filter(|e| *e > 0.0).collect();
        errs.sort_by(f32::total_cmp);
        let cut = |e: f32| {
            let (mut area, mut n) = (0.0, 0);
            for c in m.clusters.iter().filter(|c| c.lod_error <= e && c.parent_error > e) {
                for t in 0..(c.counts >> 8 & 0xff) {
                    let w = m.cluster_tris[(c.tri_off + t) as usize];
                    let v = [0, 1, 2].map(|k| {
                        Vec3::from(
                            m.vertices[m.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize] as usize].pos,
                        )
                    });
                    area += (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5;
                    n += 1;
                }
            }
            (area, n)
        };
        let full = cut(0.0);
        for q in [0.7, 0.9, 1.0] {
            let c = cut(errs[((errs.len() - 1) as f32 * q) as usize]);
            // Flaches Dreieck: halbe Oberfläche bei gleicher Wirkung.
            assert!((c.0 / full.0 - 0.5).abs() < 0.12, "area {} instead of {}", c.0, full.0 * 0.5);
        }
        assert!(cut(f32::MAX * 0.5).1 < 60);
    }

    #[test]
    fn roundtrip() {
        let m = bumpy(40).cook(&[]).unwrap();
        let p = std::env::temp_dir().join("skald_mesh_test.skm");
        m.save(&p).unwrap();
        let k = Mesh::load(&p).unwrap();
        assert_eq!(k.vertices, m.vertices);
        assert_eq!(k.rt_indices, m.rt_indices);
        let _ = std::fs::remove_file(p);
    }
}
#[cfg(test)]
mod stufen {
    #[test]
    #[ignore]
    fn stufen() {
        for n in [
            "wand0",
            "wand7",
            "wand9",
            "jacaranda_tree",
            "island_tree_01",
            "island_tree_02",
            "tree_small_02",
            "shrub_01",
            "shrub_04",
            "hoch0",
        ] {
            let Ok(m) = super::Mesh::load(std::path::Path::new(&format!("../../cache/cooked/klamm/{n}.skm"))) else {
                println!("{n} fehlt");
                continue;
            };
            for (k, name) in m.info.materials.iter().enumerate() {
                print!("{n:16} {name:26}|");
                for e in [0.0, 0.01, 0.03, 0.1, 0.3, 1.0, 1e20] {
                    let c: Vec<_> = m
                        .clusters
                        .iter()
                        .filter(|c| c.counts >> 16 == k as u32 && c.lod_error <= e && c.parent_error > e)
                        .collect();
                    print!(
                        " {}:{}/{}",
                        if e > 1e10 { -1.0 } else { e },
                        c.iter().map(|c| c.counts >> 8 & 255).sum::<u32>(),
                        c.len()
                    );
                }
                println!();
            }
        }
    }
}
