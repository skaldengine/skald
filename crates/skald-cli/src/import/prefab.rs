//! Fertig zum Hinstellen: `prefabs/<name>.toml` mit dem Modell, seinem Festkörper, seinem Leuchten und seinen Lampen.
use super::{
    Job,
    convert::Import,
    lamps,
    material::num,
    solid::{Solid, fit},
    source::Source,
    store::bounds,
};
use anyhow::Result;

/// Festkörper zur Form eines Modells
pub fn body(i: &Import) -> Solid {
    let leaves: Vec<bool> =
        i.mesh.materials.iter().map(|n| i.materials.iter().any(|m| m.0 == *n && cut(&m.1))).collect();
    fit(&i.mesh, |t| i.plants && leaves.get(t as usize) == Some(&true))
}
fn cut(text: &str) -> bool {
    text.lines().any(|l| l == "cutout = true")
}
/// Ein Ding und der Körper dazu
pub fn text(name: &str, i: &Import, body: &Solid) -> String {
    format!("[[entity]]\nname = \"{name}\"\nmodel = \"{name}\"\n{}{}", keys(i), body.line())
}
/// Was das Ding braucht, damit sein Modell aussieht wie gedacht
pub fn keys(i: &Import) -> String {
    [("glow = 1\n", i.glows), ("wind = true\n", i.sways)].into_iter().filter(|k| k.1).map(|k| k.0).collect()
}
/// Für das ganze Modell. Rückgabe: so hoch muss es stehen, damit es den Boden berührt
pub fn write(j: &Job, file: &mut Source, i: &mut Import) -> Result<f32> {
    let name = &j.name;
    let (lo, _) = bounds(&i.mesh);
    let mut all = String::new();
    // Hat die Datei einen eigenen Körper, ist der besser als jeder geratene
    let own = i.mesh.materials.first().cloned().map(|m| file.solid(&m)).transpose()?.flatten();
    if let Some(m) = own {
        let solid = format!("{name}_solid");
        j.save_model(&m, &solid)?;
        println!("  Model      models/{solid}.skraw  {} triangles, only to collide with", m.tri_material.len());
        all += &text(name, i, &Solid::NONE);
        all +=
            &format!("\n[[entity]]\nname = \"{solid}\"\nmodel = \"{solid}\"\nvisible = false\n{}", Solid::MESH.line());
        file.done.push("uses the body of the file to collide with".into());
    } else {
        let b = body(i);
        all += &text(name, i, &b);
        file.done.push(format!("has {}", b.says()));
    }
    if lamps::sun(file).is_some() {
        i.notes
            .insert("The sun of the file is left out. The scene has its own: sun_angle and sun_height in [env]".into());
    }
    all += &lamps::text(file, &mut i.notes)?;
    let head = format!("# {name}, ready to be placed. Yours to change: an import does not touch it again\n");
    j.keep("Prefab    ", "prefabs", name, &(head + &all))?;
    Ok(if lo.y < -0.02 { -lo.y } else { 0.0 })
}
/// Der Hinweis darunter
pub fn snippet(name: &str, up: f32) -> String {
    format!("[[prefab]]\nname = \"{name}\"\nprefab = \"{name}\"\npos = [0, {}, 0]", num(up))
}
