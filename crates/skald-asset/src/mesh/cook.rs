//! Der Weg vom Rohnetz zum fertigen Netz, Schritt für Schritt.
use super::{
    MESH_VERSION, Mesh, MeshInfo, RawMesh, Vertex,
    foliage::{Sort, foliage},
    hierarchy::{Rules, Surface, hierarchy},
    oct_decode,
    parts::{part_size, tufts},
    ray::add_ray_meshes,
    shrink::{prune, sort_by_need},
    unpack_normal,
};
use anyhow::{Result, bail};
use glam::{Vec2, Vec3};
use meshopt::VertexDataAdapter;

/// Eigenschaften je Ecke, die beim Vereinfachen zählen: Normale, zwei Masken, Knochen, Variation, Faserrichtung
const ATTRS: usize = 11;
/// Davon die beiden für Knochen
const BONES: std::ops::Range<usize> = 5..7;
/// Radius der engsten Falten in Stoff, m
const FOLD: f32 = 0.07;
/// Dazu kommen so viele Zahlen, die für die Bewegung durch Formziele stehen
const MORPHS: usize = 6;

struct Bounds {
    min: Vec3,
    max: Vec3,
    center: Vec3,
    radius: f32,
}
impl Bounds {
    fn of(verts: &[Vertex]) -> Self {
        let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
        for v in verts {
            min = min.min(v.pos.into());
            max = max.max(v.pos.into());
        }
        let center = (min + max) * 0.5;
        let radius = verts.iter().map(|v| Vec3::from(v.pos).distance(center)).fold(0.0, f32::max);
        Self { min, max, center, radius }
    }
}

impl RawMesh {
    /// `cut`: Materialien, deren Umriss die Textur ausschneidet. Ihre Blätter bleiben auch in der Ferne Karten.
    /// `fur`: Fell. Durch einzelne Haare gehen Strahlen hindurch bis zur Haut, die Schatten wirft und empfängt.
    pub fn cook(mut self, cut: &[String], fur: &[String]) -> Result<Mesh> {
        self.clean();
        if self.indices.is_empty() {
            bail!("the mesh contains no triangles");
        }
        let bounds = Bounds::of(&self.vertices);
        let (attrs, weight) = self.surface();
        let mut out =
            Mesh { vertices: self.vertices.clone(), skin: std::mem::take(&mut self.skin), ..Default::default() };
        let morph = out.take_morphs(&mut self);

        let loose = self.solids(cut, attrs, &weight, &mut out)?;
        let floor = if loose.is_empty() { 14_000 } else { 2_000 };
        // Glattes Haarkleid auf geschlossener Haut bleibt für Strahlen sichtbar, nur einzelne Haare nicht
        let hair: Vec<u32> = loose.iter().map(|l| l.1).filter(|m| fur.contains(&self.materials[*m as usize])).collect();
        out.cut = self.materials.iter().map(|m| cut.contains(m)).collect();
        out.airy = (0..self.materials.len() as u32).map(|m| hair.contains(&m)).collect();
        out.leafy = !loose.is_empty() || out.cut.contains(&true);
        for (parts, m) in loose {
            let cards = cut.contains(&self.materials[m as usize]);
            out.info.cards |= cards;
            let sort = if cards {
                Sort::Cards
            } else if hair.contains(&m) {
                Sort::Hair
            } else {
                Sort::Blades
            };
            foliage(parts, m, sort, &mut out);
        }
        prune(&mut out, 1.5e-4);

        let (mut rt_error, mut rt_far, mut need) = (0.0, 0, vec![]);
        if !out.skin.is_empty() {
            let total = self.tri_material.iter().filter(|m| !hair.contains(m)).count();
            let cards = out.cut.clone();
            (rt_error, rt_far) = add_ray_meshes(&mut out, bounds.radius, total, floor, &hair, &cards);
            need = sort_by_need(&mut out, rt_far as usize, !hair.is_empty());
        }
        out.info = MeshInfo {
            version: MESH_VERSION,
            materials: self.materials,
            center: bounds.center,
            radius: bounds.radius,
            min: bounds.min,
            max: bounds.max,
            bones: self.bones,
            source_tris: self.tri_material.len(),
            rt_error,
            rt_far,
            need,
            morph,
            cards: out.info.cards,
            ground: false,
        };
        Ok(out)
    }

    /// Alle geschlossenen Flächen verarbeiten. Liefert, was aus losen Halmen besteht, mit seinem Material:
    /// Halme hängen neue Ecken an, deshalb kommen sie nach allen geschlossenen Flächen.
    fn solids(
        &self,
        cut: &[String],
        attrs: Vec<f32>,
        weight: &[f32],
        out: &mut Mesh,
    ) -> Result<Vec<(Vec<Vec<u32>>, u32)>> {
        let vd = VertexDataAdapter::new(bytemuck::cast_slice(&self.vertices), size_of::<Vertex>(), 0)?;
        let pos_id = meshopt::generate_position_remap(&vd);
        let fixed = self.material_borders(&pos_id);
        let mut s = Surface { verts: std::mem::take(&mut out.vertices), attrs, pos_id, fixed };
        // Knochen und Formziele kennen jede Ecke: Dort kommen beim Vergröbern keine neuen dazu
        let (figure, free) = (!out.skin.is_empty(), out.skin.is_empty() && out.morph_of.is_empty());
        let mut loose = vec![];
        let leafy = self.materials.iter().any(|m| cut.contains(m)) && out.skin.is_empty();
        for m in 0..self.materials.len() as u32 {
            let idx = self.of_material(m);
            if idx.is_empty() {
                continue;
            }
            if let Some(parts) = tufts(&idx, &s.pos_id) {
                loose.push((parts, m));
                continue;
            }
            let size = if leafy { part_size(&idx, &self.vertices, &s.pos_id) } else { f32::MAX };
            // Eine Normale zählt als Fehler in Metern. An einem Zweig darf sie nicht so viel wiegen wie an einer
            // Felswand. Nur bei Pflanzen: Eiszapfen an einem Dach wären sonst schon auf der Straße davor verschwunden
            let thin = if leafy { (size * 0.1 / 0.35).clamp(0.06, 1.0) } else { 1.0 };
            let thinner = |(k, w): (usize, &f32)| if k < ATTRS && !BONES.contains(&k) { w * thin } else { *w };
            let weight: Vec<f32> = weight.iter().enumerate().map(thinner).collect();
            let first = out.clusters.len();
            let mapped = self.mapped.contains(&self.materials[m as usize]);
            hierarchy(&idx, &Rules { mat: m, weight: &weight, mapped, figure, free }, &mut s, out);
            if leafy {
                // Zweige stecken im Laub. Was dort fehlt, fällt viel später auf als sein Maß in Metern sagt
                let less = if size < 1.5 { 0.2 } else { 0.5 };
                for c in &mut out.clusters[first..] {
                    c.lod_error *= less;
                    c.parent_error = if c.parent_error < f32::MAX { c.parent_error * less } else { f32::MAX };
                }
            }
        }
        out.vertices = s.verts;
        Ok(loose)
    }

    pub(super) fn of_material(&self, m: u32) -> Vec<u32> {
        self.indices
            .chunks_exact(3)
            .zip(&self.tri_material)
            .filter(|(_, k)| **k == m)
            .flat_map(|(t, _)| t.iter().copied())
            .collect()
    }

    /// Ecken an Materialgrenzen bleiben auf allen Stufen fest, sonst entstehen Risse.
    pub(super) fn material_borders(&self, pos_id: &[u32]) -> Vec<bool> {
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
        fixed
    }

    /// Eigenschaften und ihre Gewichte. Formziele kommen nur bei Netzen dazu, die welche haben.
    fn surface(&self) -> (Vec<f32>, Vec<f32>) {
        let (attrs, weight) = (self.attributes(), self.weights().to_vec());
        if self.morphs.targets.is_empty() {
            return (attrs, weight);
        }
        let more = self.morphs.features::<MORPHS>();
        let all = attrs.chunks_exact(ATTRS).zip(&more).flat_map(|(a, m)| a.iter().chain(m).copied()).collect();
        (all, [weight, vec![0.5; MORPHS]].concat())
    }

    /// Normale, Masken und Knochen beeinflussen den Fehler, damit Kanten und Übergänge erhalten bleiben.
    pub(super) fn attributes(&self) -> Vec<f32> {
        // Jeder Knochen bekommt eine eigene Richtung. In Ruhe ist ein langer Körper gerade und ließe sich zu Dreiecken
        // über viele Wirbel vereinfachen, die in jeder Kurve herausstechen. So kostet das Überspringen von Knochen
        // Fehler.
        let bone = |i: usize| -> [f32; 2] {
            let Some(s) = self.skin.get(i) else { return [0.0; 2] };
            (0..4).fold([0.0; 2], |a, k| {
                let (t, w) = (s.joints[k] as f32 * 2.399, s.weights[k] as f32 / 255.0);
                [a[0] + t.cos() * w, a[1] + t.sin() * w]
            })
        };
        // Stoff liegt in Ruhe flach und ließe sich zu wenigen Dreiecken vereinfachen, dann könnte er keine Falten werfen.
        // Eine Welle über die Fläche macht das Weglassen so teuer wie an einer Falte mit diesem Radius
        let (soft, wood) = (self.made_of(&self.cloth), self.made_of(&self.wood));
        let wave = FOLD / self.weights()[BONES.start].max(1e-6);
        let fold = |p: Vec3| {
            let on = |x, y, z| p.dot(Vec3::new(x, y, z)) / FOLD;
            [on(0.9, 0.45, 0.0).sin() * wave, on(0.0, 0.45, 0.9).cos() * wave]
        };
        self.vertices
            .iter()
            .enumerate()
            .flat_map(|(i, v)| -> [f32; ATTRS] {
                let n = unpack_normal(v.normal);
                let b = if soft.get(i) == Some(&true) { fold(v.pos.into()) } else { bone(i) };
                let c = v.color.map(|c| c as f32 / 255.0);
                let g = if wood.get(i) == Some(&true) { fibre(v.uv) } else { Vec3::ZERO };
                [n.x, n.y, n.z, c[0], c[1], b[0], b[1], c[2], g.x, g.y, g.z]
            })
            .collect()
    }
    /// Welche Ecken zu einem dieser Materialien gehören. Leer, wenn es keine sind
    fn made_of(&self, names: &[String]) -> Vec<bool> {
        let mut on = vec![false; if names.is_empty() { 0 } else { self.vertices.len() }];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            if names.contains(&self.materials[*m as usize]) {
                t.iter().for_each(|i| on[*i as usize] = true);
            }
        }
        on
    }

    /// Gewicht jeder Eigenschaft als Fehler in Metern. Knochen zählen nach ihrer üblichen Länge.
    pub(super) fn weights(&self) -> [f32; ATTRS] {
        let mut l: Vec<f32> =
            self.bones.iter().filter(|b| b.parent >= 0).map(|b| b.pos.length()).filter(|l| *l > 0.01).collect();
        l.sort_by(f32::total_cmp);
        let limb = l.get(l.len() / 2).copied().unwrap_or(if self.cloth.is_empty() { 0.0 } else { FOLD / 0.15 });
        // Körper bleiben, wie sie sind: Dort trägt die Variation kaum etwas und kostete Dreiecke
        let vary = if self.skin.is_empty() { 0.1 } else { 0.0 };
        let grain = if self.wood.is_empty() { 0.0 } else { 0.12 };
        [0.35, 0.35, 0.35, 0.15, 0.15, limb * 0.15, limb * 0.15, vary, grain, grain, grain]
    }
}
/// Richtung der Holzfasern aus den UV, wie `project` in shaders/material_layers.slang sie liest. Ob sie vor oder zurück
/// zeigt, ist gleich
fn fibre(uv: [f32; 2]) -> Vec3 {
    if uv[0] <= 1.5 {
        return Vec3::ZERO;
    }
    let g = oct_decode(Vec2::from(uv) - 3.0);
    let side = [g.y, g.x, g.z].into_iter().find(|k| k.abs() > 0.05).unwrap_or(1.0);
    g * side.signum()
}
