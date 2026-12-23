//! Die ganze Datei als ein Modell, mit Hinweisen und bei Menschen und Tieren mit einer spielbaren Figur.
use super::{
    Job,
    convert::{Import, convert},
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
    remarks(j, &mut i, hi - lo);
    if i.human {
        write_character(j, hi.y)?;
    }
    if let Some(b) = &i.beast {
        b.write(j, hi - lo)?;
    }
    i.notes.iter().for_each(|n| println!("  Note: {n}"));
    let kind = if i.human || i.beast.is_some() { "character" } else { "model" };
    println!(
        "Done, the files are in games/{}/. Add this to a scene:\n\
         [[entity]]\nname = \"{name}\"\n{kind} = \"{name}\"\npos = [0, 0, 0]",
        j.game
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
/// Hinweise zu Größe und Animationen
fn remarks(j: &Job, i: &mut Import, s: Vec3) {
    let long = s.max_element();
    if !(0.02..=200.0).contains(&long) {
        i.notes.insert(format!("The model is {long:.3} m large. If the unit is wrong, import again with --scale"));
    }
    let clips: Vec<&str> = j.doc.list("animations").iter().map(|a| a["name"].as_str().unwrap_or("unnamed")).collect();
    if !clips.is_empty() {
        i.notes.insert(format!(
            "Animation clips are not imported ({}). \
             anims/*.toml describes targets for hands and feet, not bone curves",
            clips.join(", ")
        ));
    }
}
/// Gehen und Stehen rechnet die Engine, dafür genügt eine Grundhaltung. Vorhandene Dateien bleiben.
fn write_character(j: &Job, tall: f32) -> Result<()> {
    let name = &j.name;
    let character = include_str!("../../template/character.toml")
        .replace("\"wanderer\"", &format!("\"{name}\""))
        .replace("anims/wanderer", &format!("anims/{name}"))
        .replace("radius = 0.30", &format!("radius = {:.2}", 0.3 * (tall / 1.8)))
        .replace("height = 1.8", &format!("height = {tall:.2}"));
    for (d, t) in [("characters", character), ("anims", include_str!("../../template/anims.toml").into())] {
        let p = j.dir.join(d).join(format!("{name}.toml"));
        if !p.exists() {
            std::fs::create_dir_all(j.dir.join(d))?;
            std::fs::write(p, t.replace("\r\n", "\n"))?;
            println!("  Character  {d}/{name}.toml");
        }
    }
    Ok(())
}
