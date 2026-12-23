//! `--scene`: die ganze Datei als Szene des Spiels. Jedes Ding steht, wo es in der Datei steht, gleiche teilen sich ein
//! Modell, dazu Lampen, Sonne und Kameras.
mod group;
mod text;

use super::{
    Job,
    convert::{Cut, Import},
    lamps,
    looks::free,
    merge::foreign,
    prefab::{body, keys},
    roles::label,
    solid::{Solid, fit},
    source::{Source, sentence},
    split::{center, own_name},
    store::bounds,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use group::{Group, collect};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};
use text::{Sun, Thing, fits, head, mark, thing};

/// So viele Dinge zeichnet die Engine auf einmal
const SEEN: usize = 32_768;

pub fn run(j: &Job, scene: &str) -> Result<()> {
    let mut file = Source::new(&j.doc, &j.name, j.o)?;
    file.looks.avoid(foreign(&j.dir, &j.name)?, &mut file.notes);
    let mut notes = BTreeSet::new();
    let groups = collect(&file, &mut notes)?;
    let mut made = Made { ends: [Vec3::MAX, Vec3::MIN], ..Default::default() };
    for g in &groups {
        made.add(j, &mut file, g)?;
    }
    ensure!(made.models > 0, "The file contains no objects");
    notes.append(&mut made.notes);
    j.add_materials(&Vec::from_iter(std::mem::take(&mut made.materials)), &mut notes)?;
    let lamps = lamps::text(&file, &mut notes)?;
    let mut cameras = file.doc.cameras(&file.nodes);
    let mut marks = String::new();
    for c in &mut cameras {
        c.pos = file.base.transform_point3(c.pos);
        c.dir = file.base.transform_vector3(c.dir).normalize_or(Vec3::NEG_Z);
        let own = own_name(&j.name, &c.name, made.taken.len());
        marks += &mark(&free(own, &mut made.taken), c);
    }
    let things = format!("{}{lamps}{marks}", made.text);
    let sun = lamps::sun(&file)
        .map(|l| Sun { to: -file.base.transform_vector3(l.dir).normalize_or(Vec3::NEG_Y), color: l.color });
    save(&j.dir, scene, &j.name, &things, &mut notes)?;
    let day = Sun { to: Vec3::new(-0.6, 0.6, 0.5).normalize(), color: Vec3::new(1.0, 0.9, 0.78) };
    let main = head(scene, sun.as_ref().unwrap_or(&day), cameras.first(), made.ends);
    if j.dir.join("scenes").join(format!("{scene}.toml")).exists() {
        if let Some(s) = &sun {
            let [turn, height] = s.angles();
            notes.insert(format!(
                "scenes/{scene}.toml keeps its light. The sun of the file would be sun_angle = {turn}, sun_height = \
                 {height}"
            ));
        }
    } else {
        j.keep("Scene     ", "scenes", scene, &main)?;
        script(&j.dir, scene)?;
    }
    if made.things > SEEN {
        notes.insert(format!("{} things are more than the {SEEN} that are drawn at once", made.things));
    }
    if !j.doc.list("animations").is_empty() {
        notes.insert("The animations of the file are left out with --scene".into());
    }
    let count = format!("made {} models for {} things", made.models, made.things);
    file.done.push(format!("{count}, each with what it needs to collide"));
    println!("  Prepared   {}", sentence(&file.done));
    notes.iter().for_each(|n| println!("  Note: {n}"));
    println!("Done, the files are in {}. See it with: skald play --scene {scene}", j.dir.display());
    Ok(())
}

/// Was bisher in der Szene steht
#[derive(Default)]
struct Made {
    text: String,
    models: usize,
    things: usize,
    /// Kleinste und größte Ecke von allem
    ends: [Vec3; 2],
    taken: BTreeSet<String>,
    sets: BTreeSet<String>,
    materials: BTreeMap<String, String>,
    notes: BTreeSet<String>,
    /// Irgendein Material, für unsichtbare Körper
    look: Option<String>,
}
impl Made {
    /// Ein Modell mit allen seinen Plätzen
    fn add(&mut self, j: &Job, file: &mut Source, g: &Group) -> Result<()> {
        let name = label(file.doc, &file.nodes[g.node]);
        let own = free(own_name(&j.name, name.trim_end_matches("_lod0"), self.taken.len()), &mut self.taken);
        let cut = match g.posed {
            true => Cut::One(g.node),
            false => Cut::At(g.node, file.base.inverse() * g.form * file.base),
        };
        if let Some(look) = self.look.clone().filter(|_| g.solid) {
            let m = file.bare(cut, &look)?;
            let body = Some(fit(&m, |_| false)).filter(|b| fits(b, &g.rows)).unwrap_or(Solid::MESH);
            let model = body == Solid::MESH;
            if model {
                j.save_model(&m, &own)?;
            }
            println!("  Body       {own}  {}, {} in the scene", body.shape, g.rows.len());
            self.text += &thing(&Thing { name: &own, model, visible: false, keys: String::new(), body, rows: &g.rows });
            return Ok(());
        }
        let mut i = file.convert(cut)?;
        let mut rows = g.rows.clone();
        if g.posed {
            rows[0].pos = center(&mut i.mesh).0;
        }
        j.write_sets(&i, |s| self.sets.contains(s))?;
        self.sets.extend(i.sets.iter().map(|s| s.name.clone()));
        j.save_model(&i.mesh, &own)?;
        let body = if g.covered { Solid::NONE } else { body(&i) };
        let body = if fits(&body, &rows) { body } else { Solid::MESH };
        let ends = self.reach(&i, &rows);
        println!(
            "  Model      models/{own}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m, {} in the scene",
            i.mesh.tri_material.len(),
            ends.x,
            ends.y,
            ends.z,
            rows.len()
        );
        self.text += &thing(&Thing { name: &own, model: true, visible: true, keys: keys(&i), body, rows: &rows });
        self.models += 1;
        self.things += rows.len();
        self.look = self.look.take().or(i.mesh.materials.first().cloned());
        self.materials.extend(i.materials);
        self.notes.append(&mut i.notes);
        Ok(())
    }
    /// Ecken der Szene mitwachsen lassen. Rückgabe: Größe des Modells
    fn reach(&mut self, i: &Import, rows: &[group::Row]) -> Vec3 {
        let (lo, hi) = bounds(&i.mesh);
        for r in rows {
            for k in 0..8 {
                let corner = Vec3::select(glam::BVec3::new(k & 1 > 0, k & 2 > 0, k & 4 > 0), lo, hi);
                let p = r.pos + r.turn * (corner * r.scale);
                self.ends = [self.ends[0].min(p), self.ends[1].max(p)];
            }
        }
        hi - lo
    }
}

const HEAD: &str = "# Written by `skald import`, check ";

/// Prüfsumme (FNV-1a). Zeilenenden zählen nicht, die ändert auch Git
fn sum(text: &str) -> String {
    let bytes = text.bytes().filter(|b| *b != b'\r');
    let h = bytes.fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}
/// Hat seit dem letzten Import jemand etwas geändert?
fn changed(old: &str) -> bool {
    let Some((first, rest)) = old.split_once('\n') else { return !old.is_empty() };
    first.strip_prefix(HEAD).and_then(|f| f.get(..16)).is_none_or(|s| s != sum(rest))
}
/// `scenes/<scene>/<name>.toml`, solange niemand von Hand daran war
fn save(dir: &Path, scene: &str, name: &str, things: &str, notes: &mut BTreeSet<String>) -> Result<()> {
    let own = format!("scenes/{scene}/{name}.toml");
    let p = dir.join(&own);
    if p.exists() && changed(&std::fs::read_to_string(&p)?) {
        notes
            .insert(format!("{own} has changes of yours and stays as it is. Delete it and import again for a new one"));
        return Ok(());
    }
    let mut t = String::new();
    writeln!(t, "{HEAD}{}. The next import replaces it, unless you change anything here", sum(things))?;
    skald_edit::write(&p, &(t + things))?;
    println!("  Scene      {own}");
    Ok(())
}
/// Jede Szene braucht ein Skript, auch ein leeres
fn script(dir: &Path, scene: &str) -> Result<()> {
    let p = dir.join("scripts").join(format!("{scene}.luau"));
    if !p.exists() {
        std::fs::create_dir_all(dir.join("scripts"))?;
        std::fs::write(p, format!("-- Belongs to scenes/{scene}.toml, see skald docs scripting\n"))?;
        println!("  Script     scripts/{scene}.luau");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_change_by_hand_is_noticed() {
        let things = "\n[[entity]]\nname = \"a\"\n";
        let old = format!("{HEAD}{}. More\n{things}", sum(things));
        assert!(!changed(&old) && !changed(&old.replace('\n', "\r\n")) && !changed(""));
        assert!(changed(&old.replace("\"a\"", "\"b\"")) && changed(things) && changed("# mine"));
    }
}
