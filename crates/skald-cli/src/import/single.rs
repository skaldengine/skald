//! Die ganze Datei als ein Modell, mit Hinweisen und bei Menschen und Tieren mit einer spielbaren Figur.
use super::{
    Job,
    convert::{Cut, Import},
    lamps,
    merge::foreign,
    motion, ours, prefab,
    source::{Source, sentence},
    store::bounds,
};
use anyhow::Result;
use glam::Vec3;
use std::collections::BTreeSet;

/// Was dabei herauskam
pub struct Brought {
    /// So kommt es in eine Szene
    place: String,
    pub notes: BTreeSet<String>,
    done: Vec<String>,
}
pub fn run(j: &Job) -> Result<()> {
    let b = bring(j)?;
    println!("  Prepared   {}", sentence(&b.done));
    b.notes.iter().for_each(|n| println!("  Note: {n}"));
    println!("Done, the files are in {}. Add this to a scene:\n{}", j.dir.display(), b.place);
    Ok(())
}
/// Modell, Materialien, Figur und Bewegungen schreiben
pub fn bring(j: &Job) -> Result<Brought> {
    let name = &j.name;
    let mut file = Source::new(&j.doc, name, j.o)?;
    file.looks.avoid(foreign(&j.dir, &j.whole().name)?, &mut file.notes);
    let mut i = file.convert(Cut::All)?;
    j.write_sets(&i, |_| false)?;
    j.add_materials(&i.materials, &mut i.notes)?;
    println!("  Materials  {}", i.mesh.materials.join(", "));
    let (lo, hi) = bounds(&i.mesh);
    j.save_model(&i.mesh, name)?;
    report(name, &i, hi - lo);
    remarks(&mut i, hi - lo);
    let figure = i.human || i.beast.is_some() || i.puppet;
    let place = if figure || !i.mesh.bones.is_empty() {
        lamps::leave(&file, &mut i);
        if i.glows {
            i.notes.insert("It only glows if its entity has `glow = 1` in the scene".into());
        }
        let what = if figure { "character" } else { "model" };
        format!("[[entity]]\nname = \"{name}\"\n{what} = \"{name}\"\npos = [0, 0, 0]")
    } else {
        prefab::snippet(name, prefab::write(j, &mut file, &mut i)?)
    };
    if i.human {
        write_character(j, hi.y, &mut i)?;
    }
    if let Some(b) = &i.beast {
        b.write(j, hi - lo)?;
    }
    if i.puppet {
        write_puppet(j, hi - lo)?;
        i.notes.insert(format!("Its shapes move with `e:face{{ name = 0.5 }}`, see characters/{name}.toml"));
    }
    animations(j, &mut i);
    file.done.push("gets its levels of detail from Skald".into());
    Ok(Brought { place, notes: i.notes, done: file.done })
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
        i.notes.insert(
            "The animations move objects without a skeleton and are left out. With --scene NAME they come along".into(),
        );
        return;
    }
    let done = match i.beast {
        Some(_) => motion::bring_animal(&j.dir, &j.name, j.o, &j.doc),
        None => motion::bring(&j.dir, &j.name, j.o, Some(&j.doc)),
    };
    if let Err(e) = done {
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
    j.keep("Character ", "characters", name, &text)
}
/// Gehen und Stehen rechnet die Engine, dafür genügt eine Grundhaltung. Vorhandene Dateien bleiben.
fn write_character(j: &Job, tall: f32, i: &mut Import) -> Result<()> {
    let name = &j.name;
    let mut face = String::new();
    if let Some(text) = &i.face {
        let own = format!("faces/{name}.toml");
        if !ours::write(&j.dir, &own, "Face      ", &format!("# The face of {name}: skald docs faces\n{text}"))? {
            i.notes.insert(format!("{own} was changed by hand and stays as it is"));
        }
        face = format!("face = \"{name}\"\n");
        let old = std::fs::read_to_string(j.dir.join(format!("characters/{name}.toml"))).unwrap_or_default();
        if !old.is_empty() && !old.lines().any(|l| l.starts_with("face")) {
            let line = face.trim();
            i.notes.insert(format!("characters/{name}.toml does not use its face yet. Write `{line}` at the top"));
        }
    }
    let credit = i.credit.as_ref().map_or(String::new(), |c| format!("# {c}\n"));
    let character = skald_start::FIGURE[0]
        .replace("\r\n", "\n")
        .replace("anims = \"", &format!("{face}anims = \""))
        .replace("\"wanderer\"", &format!("\"{name}\""))
        .replace("anims/wanderer", &format!("anims/{name}"))
        .replace("radius = 0.30", &format!("radius = {:.2}", 0.3 * (tall / 1.8)))
        .replace("height = 1.8", &format!("height = {tall:.2}"));
    j.keep("Character ", "characters", name, &(credit + &character + &i.springs))?;
    j.keep("Character ", "anims", name, skald_start::FIGURE[1])
}
