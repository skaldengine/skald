//! Die ganze Datei als ein Modell, mit Hinweisen und bei Menschen und Tieren mit einer spielbaren Figur.
use super::{
    Job,
    convert::{Import, convert},
    lamps, motion,
    store::{bounds, materials},
};
use anyhow::Result;
use glam::Vec3;

pub fn run(j: &Job) -> Result<()> {
    let name = &j.name;
    let mut i = convert(&j.doc, name, j.o, None)?;
    j.write_sets(&i, |_| false)?;
    let known = materials(&j.list())?;
    for (n, _) in i.materials.iter().filter(|m| known.contains_key(&m.0)) {
        i.notes.insert(format!(
            "Material '{n}' is already in materials.toml and stays as it is. \
             Delete its section and import again to get a new one"
        ));
    }
    j.add_materials(&i.materials)?;
    println!("  Materials  {}", i.mesh.materials.join(", "));
    let (lo, hi) = bounds(&i.mesh);
    j.save_model(&i.mesh, name)?;
    report(name, &i, hi - lo);
    remarks(&mut i, hi - lo);
    let group = lamps::write(j, &mut i)?;
    if i.human {
        write_character(j, hi.y, &i.springs)?;
    }
    if let Some(b) = &i.beast {
        b.write(j, hi - lo)?;
    }
    if i.puppet {
        write_puppet(j, hi - lo)?;
        i.notes.insert(format!("Its shapes move with `e:face{{ name = 0.5 }}`, see characters/{name}.toml"));
    }
    animations(j, &mut i);
    i.notes.iter().for_each(|n| println!("  Note: {n}"));
    let (kind, what) = match (i.human || i.beast.is_some() || i.puppet, group) {
        (true, _) => ("entity", "character"),
        (_, true) => ("prefab", "prefab"),
        _ => ("entity", "model"),
    };
    println!(
        "Done, the files are in {}. Add this to a scene:\n\
         [[{kind}]]\nname = \"{name}\"\n{what} = \"{name}\"\npos = [0, 0, 0]",
        j.dir.display()
    );
    Ok(())
}
fn report(name: &str, i: &Import, s: Vec3) {
    let bones = if i.mesh.bones.is_empty() { String::new() } else { format!(", {} bones", i.mesh.bones.len()) };
    println!(
        "  Model      models/{name}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m (width, height, depth){bones}",
        i.mesh.tri_material.len(),
        s.x,
        s.y,
        s.z
    );
}
fn remarks(i: &mut Import, s: Vec3) {
    let long = s.max_element();
    if !(0.02..=200.0).contains(&long) {
        i.notes.insert(format!("The model is {long:.3} m large. If the unit is wrong, import again with --scale"));
    }
}
/// Die Animationen der Datei gleich mitnehmen. Gehen sie nicht, ist das Modell trotzdem da
fn animations(j: &Job, i: &mut Import) {
    if j.doc.list("animations").is_empty() || j.o.no_motions {
        return;
    }
    if i.mesh.bones.is_empty() || i.puppet {
        i.notes
            .insert("The animations move objects without a skeleton and are left out. Move them from a script".into());
    } else if let Err(e) = motion::bring(&j.dir, &j.name, j.o, Some(&j.doc)) {
        i.notes.insert(format!("The animations are left out: {e:#}"));
    }
}
/// Ein Ding mit Formzielen, aber ohne Gelenke. Vorhandene Dateien bleiben.
fn write_puppet(j: &Job, size: Vec3) -> Result<()> {
    let name = &j.name;
    let text = format!(
        "# Stands still and changes its shape: e:face{{ name = 0.5 }}, see skald docs faces\n\
         model = \"{name}\"\nbody = \"body\"\nradius = {:.2}\nheight = {:.2}\n",
        (size.x.max(size.z) * 0.5).max(0.05),
        size.y.max(0.1)
    );
    j.keep("Character ", "characters", &text)
}
/// Gehen und Stehen rechnet die Engine, dafür genügt eine Grundhaltung. Vorhandene Dateien bleiben.
fn write_character(j: &Job, tall: f32, springs: &str) -> Result<()> {
    let name = &j.name;
    let character = skald_start::FIGURE[0]
        .replace("\"wanderer\"", &format!("\"{name}\""))
        .replace("anims/wanderer", &format!("anims/{name}"))
        .replace("radius = 0.30", &format!("radius = {:.2}", 0.3 * (tall / 1.8)))
        .replace("height = 1.8", &format!("height = {tall:.2}"));
    j.keep("Character ", "characters", &(character + springs))?;
    j.keep("Character ", "anims", skald_start::FIGURE[1])
}
