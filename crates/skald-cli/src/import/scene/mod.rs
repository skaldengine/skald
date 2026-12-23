//! `--scene`: die ganze Datei als Szene des Spiels. Jedes Ding steht, wo es in der Datei steht, gleiche teilen sich ein
//! Modell, dazu Lampen, Sonne und Kameras. Was sich in der Datei bewegt, bewegt sich auch im Spiel.
mod clips;
mod figures;
mod group;
mod keys;
mod made;
mod moves;
mod text;

use super::{
    Job, lamps,
    looks::free,
    merge::foreign,
    source::{Source, sentence},
    split::own_name,
};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use group::{Moved, Row, collect};
use made::Made;
use moves::{Ask, Moves, Track};
use skald_read::gltf::Camera;
use std::{collections::BTreeSet, fmt::Write, path::Path};
use text::{Sun, head, mark, place};

/// So viele Dinge zeichnet die Engine auf einmal
const SEEN: usize = 32_768;

pub fn run(j: &Job, scene: &str) -> Result<()> {
    let mut file = Source::new(&j.doc, &j.name, j.o)?;
    file.looks.avoid(foreign(&j.dir, &j.name)?, &mut file.notes);
    let mut notes = BTreeSet::new();
    let moves = if j.o.no_motions { Moves::default() } else { Moves::read(&file, &j.name, &mut notes) };
    let mut made = Made::new();
    let done = figures::bring(j, &file, &mut made);
    let groups = collect(&file, &moves, &done, &mut notes)?;
    for g in &groups {
        made.add(j, &mut file, g)?;
    }
    ensure!(made.models > 0, "The file contains no objects");
    notes.append(&mut made.notes);
    j.add_materials(&Vec::from_iter(std::mem::take(&mut made.materials)), &mut notes)?;
    let mut lamps = String::new();
    for l in lamps::all(&file, &mut notes) {
        if !moves.any(l.node) {
            lamps::lamp(&l, &file, &mut lamps)?;
            continue;
        }
        let own = free(own_name(&j.name, &l.name, made.taken.len()), &mut made.taken);
        let ask = bare(&file, own, l.node);
        let at = place(ask.row.pos).join(", ");
        let text = format!("\n[[entity]]\nname = \"{}\"\npos = [{at}]\n{}", ask.thing, lamps::carried(&l, &file)?);
        made.late.push((ask, text));
    }
    let mut cameras = file.doc.cameras(&file.nodes);
    let (mut marks, mut asks) = (String::new(), vec![]);
    for c in &mut cameras {
        c.pos = file.base.transform_point3(c.pos);
        c.dir = file.base.transform_vector3(c.dir).normalize_or(Vec3::NEG_Z);
        c.name = free(own_name(&j.name, &c.name, made.taken.len()), &mut made.taken);
        marks += &mark(&c.name, c);
        if moves.any(c.node) {
            asks.push(bare(&file, c.name.clone(), c.node));
        }
    }
    made.late.sort_by_key(|l| l.0.how.node);
    let (late, texts): (Vec<Ask>, Vec<String>) = std::mem::take(&mut made.late).into_iter().unzip();
    asks.extend(late);
    let (seen, tracks): (Vec<Track>, Vec<Track>) =
        moves.tracks(&file, &asks, &mut notes).into_iter().partition(|t| cameras.iter().any(|c| c.name == t.thing));
    let (parts, doors) = clips::parts(&format!("clips/{}", j.name), &tracks);
    for (a, text) in asks[asks.len() - texts.len()..].iter().zip(&texts) {
        made.text += text;
        made.text += parts.get(&a.thing).map_or("", String::as_str);
    }
    if !tracks.is_empty() {
        save(&j.dir, &format!("clips/{}.toml", j.name), "Clips     ", &clips::file(&tracks), &mut notes)?;
        let wait = match doors {
            0 => String::new(),
            n => format!(". The player opens {n} of them (use = \"Open\")"),
        };
        let n = parts.len();
        notes.insert(format!("{n} of the things move{wait}. See skald docs building-blocks, part clip"));
    }
    let flights = fly(j, &file, &cameras, &seen, &mut notes)?;
    let things = format!("{}{lamps}{marks}", made.text);
    let sun = lamps::sun(&file);
    if sun.as_ref().is_some_and(|s| moves.any(s.node)) {
        notes.insert("The sun of the file moves, in the scene it stands still. A script can change world.env".into());
    }
    let sun = sun.map(|l| Sun { to: -file.base.transform_vector3(l.dir).normalize_or(Vec3::NEG_Y), color: l.color });
    save(&j.dir, &format!("scenes/{scene}/{}.toml", j.name), "Scene     ", &things, &mut notes)?;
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
    }
    script(&j.dir, scene, &flights, &mut notes)?;
    if made.things > SEEN {
        notes.insert(format!("{} things are more than the {SEEN} that are drawn at once", made.things));
    }
    let count = format!("made {} models for {} things", made.models, made.things);
    file.done.push(format!("{count}, each with what it needs to collide"));
    println!("  Prepared   {}", sentence(&file.done));
    notes.iter().for_each(|n| println!("  Note: {n}"));
    println!("Done, the files are in {}. See it with: skald play --scene {scene}", j.dir.display());
    Ok(())
}
/// Etwas ohne Netz, das sich mit seinem Knoten bewegt: Lampe oder Kamera
fn bare(file: &Source, thing: String, node: usize) -> Ask {
    let by = file.base.inverse();
    let rest = file.base * file.nodes[node].global * by;
    let row = Row { pos: rest.w_axis.truncate(), turn: Quat::IDENTITY, scale: Vec3::ONE };
    Ask { thing, row, how: Moved { node, by, rest } }
}
/// Je bewegte Kamera ein Flug in `cutscenes/`. Rückgabe: ihre Namen
fn fly(
    j: &Job,
    file: &Source,
    cameras: &[Camera],
    seen: &[Track],
    notes: &mut BTreeSet<String>,
) -> Result<Vec<String>> {
    let mut out = vec![];
    for c in cameras {
        let own = seen.iter().filter(|t| t.thing == c.name).max_by(|a, b| a.secs.total_cmp(&b.secs));
        let Some(t) = own.filter(|t| t.secs > 0.1) else { continue };
        let up = file.nodes[c.node].global.transform_vector3(Vec3::Y);
        let up = file.base.transform_vector3(up).normalize_or(Vec3::Y);
        let text = clips::flight(t, c.pos, c.dir, up, c.fov);
        save(&j.dir, &format!("cutscenes/{}.toml", c.name), "Flight    ", &text, notes)?;
        out.push(c.name.clone());
    }
    Ok(out)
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
/// Eine Datei des Spiels neu schreiben, solange niemand von Hand daran war
fn save(dir: &Path, own: &str, what: &str, text: &str, notes: &mut BTreeSet<String>) -> Result<()> {
    let p = dir.join(own);
    if p.exists() && changed(&std::fs::read_to_string(&p)?) {
        notes
            .insert(format!("{own} has changes of yours and stays as it is. Delete it and import again for a new one"));
        return Ok(());
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut t = String::new();
    writeln!(t, "{HEAD}{}. The next import replaces it, unless you change anything here", sum(text))?;
    skald_edit::write(&p, &(t + text))?;
    println!("  {what} {own}");
    Ok(())
}
/// Jede Szene braucht ein Skript, auch ein leeres. Bewegt sich eine Kamera, fliegt sie los
fn script(dir: &Path, scene: &str, flights: &[String], notes: &mut BTreeSet<String>) -> Result<()> {
    let p = dir.join("scripts").join(format!("{scene}.luau"));
    if p.exists() {
        if let Some(f) = flights.first().filter(|_| !std::fs::read_to_string(&p).unwrap_or_default().contains("story"))
        {
            notes.insert(format!(
                "A camera of the file moves. Play its flight from scripts/{scene}.luau with story.play(\"{f}\"), see \
                 skald docs cutscenes"
            ));
        }
        return Ok(());
    }
    let mut s = format!("-- Belongs to scenes/{scene}.toml, see skald docs scripting\n");
    if let [first, rest @ ..] = flights {
        s += "local story = require(\"skald/story\")\n\n";
        rest.iter().for_each(|f| s += &format!("-- There is also: story.play(\"{f}\")\n"));
        s += &format!("go(function() story.play(\"{first}\") end)\n\n");
        s += "function tick(dt) story.update(time.real_dt) end\nfunction draw() story.draw() end\n";
    }
    std::fs::create_dir_all(dir.join("scripts"))?;
    std::fs::write(p, s)?;
    println!("  Script     scripts/{scene}.luau");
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
