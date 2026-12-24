//! Woran das Studio Materialien und Shader zeigt: Kugel, Würfel, ein Stück Boden, und worauf alles steht.
use anyhow::Result;
use glam::Vec3;
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_editor::preview::{BALL, CUBE, GROUND};
use std::{
    f32::consts::{PI, TAU},
    path::Path,
};

pub const FLOOR: &str = "editor_studio_floor";

/// Alle, einmal geschrieben. Sie liegen bei den Grundtexturen, wo jedes Spiel sie findet
pub fn models(made: &Path) -> Result<()> {
    for (n, make) in [(BALL, ball as fn() -> RawMesh), (FLOOR, floor), (CUBE, cube), (GROUND, ground)] {
        let p = made.join("models").join(format!("{n}.skraw"));
        if !p.is_file() {
            std::fs::create_dir_all(p.parent().unwrap())?;
            make().save(&p)?;
        }
    }
    Ok(())
}
/// Drehkörper aus einem Umriss: Halbmesser und Höhe von oben nach unten
fn lathe(name: &str, line: &[(f32, f32)], sides: u32, mask: impl Fn(f32) -> f32) -> RawMesh {
    let mut m = RawMesh::default();
    let mat = m.material(name);
    let mut down = 0.0;
    for (k, (r, y)) in line.iter().enumerate() {
        if k > 0 {
            down += ((r - line[k - 1].0).powi(2) + (y - line[k - 1].1).powi(2)).sqrt();
        }
        for i in 0..=sides {
            let a = i as f32 / sides as f32 * TAU;
            m.vertices.push(Vertex {
                pos: [a.sin() * r, *y, a.cos() * r],
                normal: pack_normal(Vec3::Y),
                tangent: 0,
                uv: [a, down],
                color: [255, 128, 128, (mask(*y).clamp(0.0, 1.0) * 255.0) as u8],
            });
        }
    }
    let row = sides + 1;
    for k in 0..line.len() as u32 - 1 {
        for i in 0..sides {
            let (a, b) = (k * row + i, (k + 1) * row + i);
            for t in [[a, b, a + 1], [a + 1, b, b + 1]] {
                let p = t.map(|v| Vec3::from(m.vertices[v as usize].pos));
                if (p[1] - p[0]).cross(p[2] - p[0]).length() > 1e-9 {
                    m.indices.extend(t);
                    m.tri_material.push(mat);
                }
            }
        }
    }
    m.smooth(0);
    m
}
/// Kugel mit einer Kehle: Dort zeigen sich Kanten, Schmutz und Schatten. Oben liegt die zweite Lage
fn ball() -> RawMesh {
    let line: Vec<(f32, f32)> = (0..=96)
        .map(|i| {
            let a = i as f32 / 96.0 * PI;
            let groove = 0.055 * (-((a - PI * 0.68) / 0.055).powi(2)).exp();
            let r = 1.0 - groove;
            (a.sin() * r, 1.0 + a.cos() * r)
        })
        .collect();
    lathe(BALL, &line, 144, |y| (y - 1.45) / 0.35)
}
fn floor() -> RawMesh {
    let line: Vec<(f32, f32)> = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 40.0].map(|r| (r, 0.0)).to_vec();
    lathe(FLOOR, &line, 64, |_| 0.0)
}
/// Ebene Flächen aus vielen kleinen Vierecken, damit ein Shader ihre Punkte bewegen kann. Je Fläche eine Ecke und die
/// beiden Kanten, ihr Kreuzprodukt zeigt nach außen
fn faces(name: &str, all: &[[Vec3; 3]], n: u32) -> RawMesh {
    let mut m = RawMesh::default();
    let mat = m.material(name);
    for [o, u, v] in all {
        let (first, normal) = (m.vertices.len() as u32, pack_normal(u.cross(*v).normalize()));
        for j in 0..=n {
            for i in 0..=n {
                let [a, b] = [i, j].map(|k| k as f32 / n as f32);
                m.vertices.push(Vertex {
                    pos: (*o + *u * a + *v * b).to_array(),
                    normal,
                    tangent: 0,
                    uv: [a, 1.0 - b],
                    color: [255, 128, 128, 0],
                });
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = first + j * (n + 1) + i;
                let b = a + n + 1;
                for t in [[a, a + 1, b], [a + 1, b + 1, b]] {
                    m.indices.extend(t);
                    m.tri_material.push(mat);
                }
            }
        }
    }
    m
}
fn cube() -> RawMesh {
    let (h, up) = (0.8, Vec3::Y * 0.8);
    let sides = [(Vec3::X, Vec3::Y), (Vec3::Z, Vec3::X), (Vec3::Y, Vec3::Z)];
    // Jede Achse nach vorn und nach hinten, andersherum gelesen zeigt dieselbe Fläche in die andere Richtung
    let all = sides.iter().flat_map(|(u, v)| [(*u, *v), (*v, *u)]);
    let all: Vec<_> = all.map(|(u, v)| [up + (u.cross(v) - u - v) * h, u * h * 2.0, v * h * 2.0]).collect();
    faces(CUBE, &all, 24)
}
/// Drei Meter im Quadrat
fn ground() -> RawMesh {
    faces(GROUND, &[[Vec3::new(-1.5, 0.0, 1.5), Vec3::X * 3.0, Vec3::NEG_Z * 3.0]], 96)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ball_faces_outwards() {
        let m = ball();
        for t in m.indices.chunks_exact(3).step_by(97) {
            let p = t.iter().map(|v| Vec3::from(m.vertices[*v as usize].pos)).collect::<Vec<_>>();
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(n.dot(p[0] - Vec3::Y) > 0.0);
        }
        let f = floor();
        let p = [0, 1, 2].map(|k| Vec3::from(f.vertices[f.indices[k] as usize].pos));
        assert!((p[1] - p[0]).cross(p[2] - p[0]).y > 0.0);
    }
    #[test]
    fn a_cube_has_six_sides_that_face_outwards() {
        let m = cube();
        let mut seen = std::collections::HashSet::new();
        for t in m.indices.chunks_exact(3) {
            let p = [0, 1, 2].map(|k| Vec3::from(m.vertices[t[k] as usize].pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
            assert!((n.dot(p[0] - Vec3::Y * 0.8) - 0.8).abs() < 1e-3);
            seen.insert(n.round().as_ivec3());
        }
        assert_eq!(seen.len(), 6);
        assert!(m.vertices.iter().all(|v| v.pos[1] > -1e-3));
        let g = ground();
        let p = [0, 1, 2].map(|k| Vec3::from(g.vertices[g.indices[k] as usize].pos));
        assert!((p[1] - p[0]).cross(p[2] - p[0]).y > 0.0);
    }
}
