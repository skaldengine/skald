//! Ecken eines Netzteils in Skald-Lage: Ort, Normale, Tangente, UV.
use super::{fields::Fields, refs::Way};
use anyhow::Result;
use glam::{Mat2, Mat3, Mat4, Vec2, Vec3};
use skald_asset::{Skin, Vertex, pack_normal, pack_tangent};

pub struct Corners {
    pub v: Vec<Vertex>,
    /// Brachte die Datei Normalen und Tangenten mit?
    pub normals: bool,
    pub tangents: bool,
}
/// `way`: welcher UV-Satz, wie verschoben, gedreht und gestreckt. `twist`: so liegt die Normalmap darin gedreht. Die
/// Tangenten der Datei gehören zu ihr und drehen sich mit
pub fn corners(
    f: &Fields,
    place: &[Mat4],
    mirror: bool,
    (way, twist): (&Way, Option<Mat2>),
    color: &[[u8; 4]],
) -> Result<Corners> {
    let uv = f.read(&format!("TEXCOORD_{}", way.set))?;
    let (nrm, tan) = (f.read("NORMAL")?, f.read("TANGENT")?.filter(|t| t.width == 4));
    let corner = |i: usize| {
        let q: Vec2 = uv.as_ref().map_or(Vec3::ZERO, |f| f.vec(i)).truncate();
        let turn = Mat3::from_mat4(place[i]);
        let n = nrm.as_ref().map_or(Vec3::Y, |f| f.vec(i));
        let n = (turn.inverse().transpose() * n).normalize_or(Vec3::Y);
        Vertex {
            pos: place[i].transform_point3(f.pos[i].into()).into(),
            normal: pack_normal(n),
            // Skald zählt die zweite Richtung mit dem Bild nach unten, glTF nach oben: Vorzeichen dreht sich um
            tangent: tan.as_ref().map_or(0, |t| {
                let side = if mirror { 1.0 } else { -1.0 } * t.v[i * 4 + 3] as f32;
                let t = (turn * t.vec(i)).normalize_or(Vec3::X);
                let Some(m) = twist else { return pack_tangent(t, side) };
                let down = n.cross(t) * side.signum();
                pack_tangent((t * m.x_axis.x + down * m.x_axis.y).normalize_or(t), side * m.determinant())
            }),
            uv: way.by.transform_point2(q).into(),
            color: color[i],
        }
    };
    let v = (0..f.n).map(corner).collect();
    Ok(Corners { v, normals: nrm.is_some(), tangents: tan.is_some() })
}
/// Ohne Normalen ist jedes Dreieck flach und bekommt eigene Ecken. `source`: Ecke der Datei
pub fn flatten(v: &mut Vec<Vertex>, skin: &mut Vec<Skin>, source: &mut Vec<u32>, idx: &mut Vec<u32>) {
    *source = idx.iter().map(|i| source[*i as usize]).collect();
    *v = idx.iter().map(|i| v[*i as usize]).collect();
    if !skin.is_empty() {
        *skin = idx.iter().map(|i| skin[*i as usize]).collect();
    }
    *idx = (0..idx.len() as u32).collect();
    for t in v.chunks_exact_mut(3) {
        let p = [0, 1, 2].map(|k| Vec3::from(t[k].pos));
        let n = pack_normal((p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y));
        t.iter_mut().for_each(|v| v.normal = n);
    }
}
