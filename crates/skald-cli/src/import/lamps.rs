//! Lampen der Datei: Aus dem Modell und seinen Lampen wird ein Prefab, denn ein Modell allein leuchtet nicht.
use super::{
    Job,
    convert::Import,
    material::{list, num},
};
use anyhow::Result;
use glam::Vec3;
use skald_read::gltf::{Lamp, Shape};
use std::fmt::Write;

/// Mehr nimmt der Import nicht mit
const MOST: usize = 256;

/// Rückgabe: Ist ein Prefab entstanden?
pub fn write(j: &Job, i: &mut Import) -> Result<bool> {
    let mut all = j.doc.lamps(&j.doc.nodes());
    if all.iter().any(|l| l.shape == Shape::Far) {
        i.notes
            .insert("The sun of the file is left out. The scene has its own: sun_angle and sun_height in [env]".into());
        all.retain(|l| l.shape != Shape::Far);
    }
    if all.is_empty() {
        return Ok(false);
    }
    if !i.mesh.bones.is_empty() {
        i.notes
            .insert("The lamps of the file are left out, a character carries an entity with a `light` instead".into());
        return Ok(false);
    }
    if all.len() > MOST {
        i.notes.insert(format!("Only the first {MOST} of {} lamps are taken", all.len()));
        all.truncate(MOST);
    }
    let name = &j.name;
    let mut text = format!("# {name} and its lamps\n[[entity]]\nname = \"{name}\"\nmodel = \"{name}\"\n");
    for l in &all {
        lamp(l, i, &mut text)?;
    }
    j.keep("Prefab    ", "prefabs", &text)?;
    Ok(true)
}
fn lamp(l: &Lamp, i: &Import, t: &mut String) -> Result<()> {
    let spot = if let Shape::Spot(cone) = l.shape { Some(cone) } else { None };
    let at = |v: Vec3| list(&v.to_array());
    let own = Some(super::slug(&l.name)).filter(|n| !n.is_empty()).unwrap_or("lamp".into());
    writeln!(t, "\n[[light]]\nname = \"{own}\"")?;
    if spot.is_some() {
        writeln!(t, "kind = \"spot\"\ndir = {}", at(i.base.transform_vector3(l.dir).normalize_or(Vec3::NEG_Y)))?;
    }
    writeln!(t, "pos = {}", at(i.base.transform_point3(l.pos)))?;
    writeln!(t, "color = {}\nunit = \"cd\"\npower = {}", at(l.color), num(l.power))?;
    // Ohne Angabe so weit, bis nur noch ein Fünfzigstel einer Kerze ankommt
    let range = l.range.map_or((l.power / 0.02).sqrt().clamp(4.0, 60.0), |r| r * i.scale);
    writeln!(t, "radius = 0.05\nrange = {}", num(range.max(0.1)))?;
    if let Some([inner, outer]) = spot {
        writeln!(t, "inner = {}\nouter = {}", num(inner.min(outer - 0.5).max(0.0)), num(outer.max(1.0)))?;
    }
    Ok(())
}
