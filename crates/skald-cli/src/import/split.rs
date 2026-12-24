//! `--split`: jeder Gegenstand der Datei wird ein eigenes Modell auf seinem eigenen Ursprung.
use super::{
    Job,
    convert::{Cut, has_faces},
    looks::free,
    lost::Lost,
    merge::foreign,
    prefab::{body, text},
    slug,
    source::{Source, sentence},
    store::bounds,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_asset::RawMesh;
use std::collections::{BTreeMap, BTreeSet};

/// So viele Modelle aus einer Datei will niemand mehr einzeln haben
const MOST: usize = 5000;

pub fn run(j: &Job) -> Result<()> {
    let mut file = Source::new(&j.doc, &j.name, j.o)?;
    file.looks.avoid(foreign(&j.dir, &j.name)?, &mut file.notes);
    let things: Vec<usize> =
        (0..file.nodes.len()).filter(|k| has_faces(&j.doc, &file.nodes[*k]) && file.roles[*k].seen()).collect();
    let count = things.len();
    ensure!(count <= MOST, "{count} objects are too many for --split, the limit is {MOST}");
    let (mut done, mut taken) = (BTreeSet::new(), BTreeSet::new());
    let (mut names, mut notes) = (vec![], BTreeSet::new());
    let mut materials: BTreeMap<String, String> = BTreeMap::new();
    let mut lost = Lost::default();
    for k in things {
        let own = free(own_name(&j.name, &file.nodes[k].name, names.len()), &mut taken);
        let mut i = match file.convert(Cut::One(k)) {
            Ok(i) => i,
            Err(e) => {
                lost.add(&own, &e);
                continue;
            }
        };
        let (_, s) = center(&mut i.mesh);
        j.write_sets(&i, |s| done.contains(s))?;
        done.extend(i.sets.iter().map(|s| s.name.clone()));
        j.save_model(&i.mesh, &own)?;
        let solid = body(&i);
        println!(
            "  Model      models/{own}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m, {solid}",
            i.mesh.tri_material.len(),
            s.x,
            s.y,
            s.z
        );
        let head = format!("# {own}, ready to be placed. Yours to change: an import does not touch it again\n");
        j.keep("Prefab    ", "prefabs", &own, &(head + &text(&own, &i, &solid)))?;
        materials.extend(i.materials);
        names.push(own);
        notes.append(&mut i.notes);
    }
    lost.check(!names.is_empty())?;
    notes.extend(lost.notes());
    j.add_materials(&Vec::from_iter(materials), &mut notes)?;
    if !j.doc.lamps(&file.nodes).is_empty() {
        notes.insert("The lamps of the file are left out with --split".into());
    }
    if file.roles.iter().any(|r| !r.seen() && r.solid()) {
        notes.insert(
            "The collision bodies of the file are left out with --split, each object has one of its own".into(),
        );
    }
    file.done.push("put the origin of every object in the middle of its foot".into());
    println!("  Prepared   {}", sentence(&file.done));
    notes.iter().for_each(|n| println!("  Note: {n}"));
    println!("Done: {}", names.join(", "));
    Ok(())
}
/// Name der Sammlung und des Gegenstands, namenlose bekommen ihre Nummer
pub fn own_name(name: &str, node: &str, number: usize) -> String {
    let own = slug(node.trim_end_matches("_LOD0"));
    let own = own.strip_prefix(&format!("{name}_")).unwrap_or(&own);
    if own.is_empty() || own == name { format!("{name}_{number}") } else { format!("{name}_{own}") }
}
/// Mitte über den Ursprung, Unterkante auf den Boden. Rückgabe: wo diese Stelle vorher war, und die Größe
pub fn center(m: &mut RawMesh) -> (Vec3, Vec3) {
    let (lo, hi) = bounds(m);
    let mid = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
    m.vertices.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) - mid).into());
    // Das Skelett kommt mit, alle anderen Knochen zählen von ihren Eltern aus
    m.bones.iter_mut().filter(|b| b.parent < 0).for_each(|b| b.pos -= mid);
    (mid, hi - lo)
}
