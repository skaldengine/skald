//! `--split`: jeder Gegenstand der Datei wird ein eigenes Modell auf seinem eigenen Ursprung.
use super::{
    Job,
    convert::convert_with,
    naming::{Names, free},
    slug,
    store::bounds,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_asset::RawMesh;
use std::collections::BTreeSet;

/// So viele Modelle aus einer Datei will niemand mehr einzeln haben
const MOST: usize = 5000;

pub fn run(j: &Job) -> Result<()> {
    let nodes = j.doc.nodes();
    let count = nodes.iter().filter(|n| n.mesh.is_some()).count();
    ensure!(count <= MOST, "{count} objects are too many for --split, the limit is {MOST}");
    let mut done = BTreeSet::new();
    let (mut names, mut notes) = (vec![], BTreeSet::new());
    let (mut taken, mut materials) = (BTreeSet::new(), Names::of_all(&j.doc));
    for (k, n) in nodes.iter().enumerate().filter(|n| n.1.mesh.is_some()) {
        // Zwei Gegenstände dürfen in der Datei gleich heißen, ihre Modelle nicht
        let own = free(own_name(&j.name, &n.name, names.len()), &mut taken);
        let mut i = convert_with(&j.doc, &j.name, j.o, Some(k), &mut materials)?;
        let s = center(&mut i.mesh);
        j.write_sets(&i, |s| done.contains(s))?;
        done.extend(i.sets.iter().map(|s| s.name.clone()));
        j.add_materials(&i.materials, &mut i.notes)?;
        j.save_model(&i.mesh, &own)?;
        println!(
            "  Model      models/{own}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m",
            i.mesh.tri_material.len(),
            s.x,
            s.y,
            s.z
        );
        names.push(own);
        notes.append(&mut i.notes);
    }
    ensure!(!names.is_empty(), "The file contains no objects");
    if !j.doc.lamps(&nodes).is_empty() {
        notes.insert("The lamps of the file are left out with --split".into());
    }
    notes.iter().for_each(|n| println!("  Note: {n}"));
    println!("Done: {}", names.join(", "));
    Ok(())
}
/// Name der Sammlung und des Gegenstands, namenlose bekommen ihre Nummer
fn own_name(name: &str, node: &str, number: usize) -> String {
    let own = slug(node.trim_end_matches("_LOD0"));
    let own = own.strip_prefix(&format!("{name}_")).unwrap_or(&own);
    if own.is_empty() || own == name { format!("{name}_{number}") } else { format!("{name}_{own}") }
}
/// Mitte über den Ursprung, Unterkante auf den Boden. Rückgabe: Größe.
fn center(m: &mut RawMesh) -> Vec3 {
    let (lo, hi) = bounds(m);
    let mid = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
    m.vertices.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) - mid).into());
    // Das Skelett kommt mit, alle anderen Knochen zählen von ihren Eltern aus
    m.bones.iter_mut().filter(|b| b.parent < 0).for_each(|b| b.pos -= mid);
    hi - lo
}
