//! Umrisse von Gelenken, Seilen, Tüchern, Wagen, Räumen und Aufklebern.
use super::Wire;
use crate::{
    pose::{self, Pose},
    theme::{ACCENT, GOOD, LINK},
    viewport::dots,
};
use egui::{Color32, Stroke};
use glam::{Mat4, Quat, Vec3};
use skald_core::world::World;
use skald_edit::{Item, Project, ThingKind};

pub fn draw(wire: &Wire, w: &World, p: &Project, i: Item, kind: ThingKind, at: Option<Pose>) {
    let line = |c: Color32| Wire { stroke: Stroke::new(1.3, c), ..*wire };
    let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let vec = |k: &str| p.value(i, k).as_ref().and_then(pose::vec3).unwrap_or_default();
    match kind {
        ThingKind::Volume => {
            let Some(at) = at else { return };
            let size = p.value(i, "size").unwrap_or_default();
            let n = |k: usize| size[k].as_f64().unwrap_or(1.0) as f32;
            let ball = word("shape") == "sphere";
            let half = if ball { Vec3::splat(n(0)) } else { Vec3::new(n(0), n(1), n(2)) };
            let x = Mat4::from_scale_rotation_translation(half, at.rot, at.pos);
            if ball {
                line(LINK).ball(x)
            } else {
                line(LINK).cube(x)
            }
            arrow(&line(ACCENT), at.pos, vec("wind") * 0.25);
        }
        ThingKind::Decal => {
            let Some(at) = at else { return };
            let half = vec("size") * 0.5;
            line(LINK).cube(Mat4::from_scale_rotation_translation(half, at.rot, at.pos));
            // Von vorn nach hinten geworfen, der Strich zeigt, wo im Bild oben ist
            let (front, up) = (at.pos + at.rot * Vec3::Z * half.z, at.rot * Vec3::Y * half.y);
            arrow(&line(ACCENT), front, at.rot * Vec3::NEG_Z * half.z * 2.0);
            line(GOOD).line(front, front + up);
        }
        ThingKind::Joint => {
            let Some(a) = dots::axes(w, &word("a")) else { return };
            let m = a.transform_point3(vec("at"));
            match &word("kind")[..] {
                k @ ("hinge" | "slider") => {
                    let axis = a.transform_vector3(vec("axis")).normalize_or(Vec3::Y);
                    line(ACCENT).line(m - axis * 0.5, m + axis * 0.5);
                    if k == "hinge" {
                        let (u, v) = dots::across(axis);
                        line(GOOD).circle(m, u * 0.25, v * 0.25);
                    }
                }
                "spring" | "rope" => {
                    if let (Some(b), Some(to)) =
                        (dots::axes(w, &word("b")), p.get(i, "to").as_ref().and_then(pose::vec3))
                    {
                        line(ACCENT).line(m, b.transform_point3(to));
                    }
                }
                _ => line(GOOD).ball(Mat4::from_translation(m) * Mat4::from_scale(Vec3::splat(0.12))),
            }
            if let Some(b) = dots::axes(w, &word("b")).filter(|_| !word("b").is_empty()) {
                line(LINK).line(m, b.translation.into());
            }
        }
        ThingKind::Rope => {
            let end = |of: &str, k: &str| Some(dots::axes(w, &word(of))?.transform_point3(vec(k)));
            if let (Some(a), Some(b)) = (end("a", "from"), end("b", "to")) {
                line(ACCENT.gamma_multiply(0.5)).line(a, b);
            }
        }
        ThingKind::Vehicle => {
            let Some(body) = dots::axes(w, &word("body")) else { return };
            let q = Quat::from_mat3a(&body.matrix3);
            for v in p.get(i, "wheel").iter().flat_map(|v| v.as_array().into_iter().flatten()) {
                let r = v["radius"].as_f64().unwrap_or(0.35) as f32;
                let m = body.transform_point3(pose::vec3(&v["at"]).unwrap_or_default());
                line(GOOD).circle(m, q * Vec3::Y * r, q * Vec3::Z * r);
            }
        }
        ThingKind::Cloth => {
            let Some(own) = at.map(|x| x.matrix()) else { return };
            for v in p.get(i, "pin").iter().flat_map(|v| v.as_array().into_iter().flatten()) {
                if v["edge"].as_str().is_none_or(str::is_empty) {
                    let r = v["radius"].as_f64().unwrap_or(0.05) as f32;
                    let m = own.transform_point3(pose::vec3(&v["at"]).unwrap_or_default());
                    line(GOOD).ball(Mat4::from_translation(m) * Mat4::from_scale(Vec3::splat(r)));
                }
            }
        }
        _ => {}
    }
}
fn arrow(w: &Wire, a: Vec3, by: Vec3) {
    if by.length() < 0.05 {
        return;
    }
    let (u, v) = dots::across(by);
    let (b, k) = (a + by, by.length() * 0.15);
    w.line(a, b);
    [u, -u, v, -v].iter().for_each(|s| w.line(b, b - by * 0.25 + *s * k));
}
