use super::{
    convert::Import,
    material::{list, num},
    source::Source,
};
use anyhow::Result;
use glam::Vec3;
use skald_read::gltf::{Lamp, Shape};
use std::{collections::BTreeSet, fmt::Write};

const MOST: usize = 4096;

pub fn sun(file: &Source) -> Option<Lamp> {
    let all = file.doc.lamps(&file.nodes).into_iter().filter(|l| l.shape == Shape::Far);
    all.max_by(|a, b| a.power.total_cmp(&b.power))
}
pub fn text(file: &Source, notes: &mut BTreeSet<String>) -> Result<String> {
    let mut t = String::new();
    all(file, notes).iter().try_for_each(|l| lamp(l, file, &mut t))?;
    Ok(t)
}
pub fn all(file: &Source, notes: &mut BTreeSet<String>) -> Vec<Lamp> {
    let mut all = file.doc.lamps(&file.nodes);
    all.retain(|l| l.shape != Shape::Far);
    if all.len() > MOST {
        notes.insert(format!("Only the first {MOST} of {} lamps are taken", all.len()));
        all.truncate(MOST);
    }
    all
}
pub fn name(l: &Lamp) -> String {
    Some(super::slug(&l.name)).filter(|n| !n.is_empty()).unwrap_or("lamp".into())
}
pub fn carried(l: &Lamp, i: &Source) -> Result<String> {
    let mut t = String::new();
    keys(&Lamp { pos: Vec3::ZERO, ..l.clone() }, i, &mut t)?;
    Ok(format!("light = {{ {} }}\n", t.trim_end().replace('\n', ", ")))
}
pub fn leave(file: &Source, i: &mut Import) {
    if !file.doc.lamps(&file.nodes).is_empty() {
        i.notes.insert("The lamps of the file are left out. Hang a lamp on the character in the scene instead".into());
    }
}
pub fn lamp(l: &Lamp, i: &Source, t: &mut String) -> Result<()> {
    named(&name(l), l, i, t)
}
pub fn named(name: &str, l: &Lamp, i: &Source, t: &mut String) -> Result<()> {
    writeln!(t, "\n[[light]]\nname = \"{name}\"")?;
    keys(l, i, t)
}
fn keys(l: &Lamp, i: &Source, t: &mut String) -> Result<()> {
    let spot = if let Shape::Spot(cone) = l.shape { Some(cone) } else { None };
    let at = |v: Vec3| list(&v.to_array());
    if spot.is_some() {
        writeln!(t, "kind = \"spot\"\ndir = {}", at(i.base.transform_vector3(l.dir).normalize_or(Vec3::NEG_Y)))?;
    }
    writeln!(t, "pos = {}", at(i.base.transform_point3(l.pos)))?;
    writeln!(t, "color = {}\nunit = \"cd\"\npower = {}", at(l.color), num(l.power))?;
    let range = l.range.map_or((l.power / 0.02).sqrt().clamp(4.0, 60.0), |r| r * i.scale);
    writeln!(t, "radius = 0.05\nrange = {}", num(range.max(0.1)))?;
    if let Some([inner, outer]) = spot {
        writeln!(t, "inner = {}\nouter = {}", num(inner.min(outer - 0.5).max(0.0)), num(outer.max(1.0)))?;
    }
    Ok(())
}
