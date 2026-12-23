//! Ein Netzteil der Datei an seinem Platz in der Szene an das gemeinsame Netz hängen.
use super::{
    corners::{corners, flatten},
    fields::Fields,
    morphs::{self, Part},
    pose::{Pose, Skins},
    refs::{lead, pick, textures, twist},
    shade::Shade,
    tangents::tangents,
    tones::paint,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec3};
use serde_json::Value;
use skald_asset::RawMesh;
use skald_read::gltf::{Doc, Node, index};
use std::collections::{BTreeSet, HashMap};

/// Was alle Netzteile gemeinsam haben
pub struct Scene<'a> {
    pub doc: &'a Doc,
    pub nodes: &'a [Node],
    pub skins: &'a Skins,
    /// Knoten → Knochen
    pub bone: &'a HashMap<usize, usize>,
    /// Hat das Modell ein Skelett?
    pub rigged: bool,
    /// Von der Datei zu Skald: Größe und Drehung
    pub base: Mat4,
    /// Lage aller Netze, statt der ihrer Knoten
    pub fixed: Option<Mat4>,
    /// Eckenfarben sind schon Skald-Masken
    pub masks: bool,
}
/// Das wachsende Netz
pub struct Shape {
    pub mesh: RawMesh,
    /// Je Dreieck: Material der Datei und Farbton aus den Ecken
    pub tint: Vec<(Option<usize>, Vec3)>,
    pub notes: BTreeSet<String>,
}

impl Scene<'_> {
    /// `at`: Knoten, `by`: Lage des Abzugs an ihm, `p`: ein Eintrag aus `primitives`
    pub fn add(
        &self,
        (at, by): (usize, &Mat4),
        mesh: &Value,
        p: &Value,
        shade: &mut Shade,
        out: &mut Shape,
    ) -> Result<()> {
        let f = Fields::open(self.doc, p)?;
        let Some(mut idx) = f.triangles(&mut out.notes)? else { return Ok(()) };
        let Pose { place, mut skin } = self.pose(at, by, &f)?;
        let mirror = place.first().is_some_and(|m| m.determinant() < 0.0);
        if mirror {
            idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
        let mut paint = paint(&f, &idx, self.masks, &mut out.notes)?;
        let mat = index(&p["material"]);
        let src = mat.and_then(|k| self.doc.list("materials").get(k)).unwrap_or(&Value::Null);
        let way = lead(src);
        if !self.masks {
            shade.paint((self.doc, src, &way), &f, &idx, &mut paint.color, &mut out.notes)?;
        } else if !textures(src)[3].is_null() && pick(textures(src)[3], &way).is_none() {
            out.notes.insert("With --masks an occlusion picture on UVs of its own is left out".into());
        }
        let bumps = pick(textures(src)[1], &way).and_then(|p| twist(&p.by?));
        let mut c = corners(&f, &place, mirror, (&way, bumps), &paint.color)?;
        ensure!(
            c.v.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())),
            "the mesh contains invalid numbers (NaN)"
        );
        let (faces, mut source) = (idx.clone(), (0..f.n as u32).collect());
        if !c.normals {
            flatten(&mut c.v, &mut skin, &mut source, &mut idx);
        }
        if !c.tangents || !c.normals {
            tangents(&mut c.v, &mut skin, &mut source, &mut idx);
        }
        let m = &mut out.mesh;
        let from = m.vertices.len() as u32;
        m.vertices.append(&mut c.v);
        m.skin.append(&mut skin);
        m.indices.extend(idx.iter().map(|i| i + from));
        out.tint.extend(paint.tones.into_iter().map(|t| (mat, t)));
        morphs::add(&Part { doc: self.doc, mesh, part: p, place: &place, source: &source, idx: &faces }, &f, out)
    }
}
