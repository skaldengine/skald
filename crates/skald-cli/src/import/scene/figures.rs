//! Figuren in einer ganzen Datei: Menschen und Tiere werden Figuren des Spiels und stehen, wo sie in der Datei stehen.
//! Jede geht dafür als eigene Datei durch denselben Weg wie ein Import ohne `--scene`.
use super::{
    made::Made,
    text::{digits, place as list},
};
use crate::import::{
    Job, Opts,
    convert::{Cut, has_faces},
    looks::free,
    roles::{Role, label},
    single,
    skeleton::Joint,
    source::Source,
    split::own_name,
    store::bounds,
};
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use skald_read::gltf::{Doc, place};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::Path,
};

/// So viele verschiedene Figuren nimmt eine Szene mit
const MOST: usize = 64;

/// Ein Skelett mit allem, was daran hängt
#[derive(Default)]
struct Body {
    /// Oberstes Gelenk
    root: usize,
    joints: BTreeSet<usize>,
    /// Knoten mit Netz
    parts: Vec<usize>,
}
/// Figur, die schon im Spiel ist
struct Known {
    name: String,
    line: String,
    /// Drehung, mit der sie eingelesen wurde
    turn: f32,
    /// Vom Boden zu ihrem obersten Gelenk
    high: f32,
    /// Bei einem Menschen linkes und rechtes Bein als Stellen in den Gelenken seiner Haut
    sides: Option<[usize; 2]>,
}
/// Welche Netze, wie groß, und was daraus wurde. `None`: weder Mensch noch Tier
type All = HashMap<Vec<usize>, Option<Known>>;

/// Rückgabe: Knoten, die damit erledigt sind
pub fn bring(j: &Job, file: &Source, made: &mut Made) -> HashSet<usize> {
    let mut done = HashSet::new();
    // Eine liegende Datei ist erst nach dem Lesen aufgerichtet, das weiß ein Teil von ihr nicht
    if j.o.rigid || j.o.up.as_deref() == Some("z") {
        return done;
    }
    let mut known = All::new();
    for b in bodies(file) {
        let own = title(file, &b);
        if known.values().flatten().count() >= MOST {
            made.notes.insert(format!("Only the first {MOST} different figures move, the others stand still"));
            break;
        }
        match figure(j, file, &b, &own, &mut known, made) {
            Ok(true) => done.extend(b.parts),
            Ok(false) => {}
            Err(e) => {
                made.notes.insert(format!("'{own}' stands still: {e:#}"));
            }
        }
    }
    done
}
fn bodies(file: &Source) -> Vec<Body> {
    let mut by: BTreeMap<usize, Body> = BTreeMap::new();
    let seen = |k: usize| file.roles[k] != Role::Coarse && has_faces(file.doc, &file.nodes[k]);
    for (k, n) in file.nodes.iter().enumerate().filter(|(k, _)| seen(*k)) {
        let Some((ids, _)) = n.skin.and_then(|s| file.skins.all.get(&s)) else { continue };
        let Some(first) = ids.first() else { continue };
        let above = std::iter::successors(Some(*first), |k| file.nodes[*k].parent);
        let root = above.filter(|k| file.skins.used.contains(k)).last().unwrap_or(*first);
        let b = by.entry(root).or_insert_with(|| Body { root, ..Default::default() });
        b.joints.extend(ids);
        b.parts.push(k);
    }
    // Was starr an einem Knochen hängt, gehört dazu: Schwert, Hut, Auge
    for (k, _) in file.nodes.iter().enumerate().filter(|(k, n)| n.skin.is_none() && seen(*k)) {
        let above = std::iter::successors(file.nodes[k].parent, |k| file.nodes[*k].parent);
        let hold = above.filter(|k| file.skins.used.contains(k)).last();
        if let Some(b) = hold.and_then(|r| by.get_mut(&r)) {
            b.parts.push(k);
        }
    }
    by.into_values().collect()
}
/// Name des Skeletts, wenn er etwas sagt, sonst der des ersten Netzes
fn title(file: &Source, b: &Body) -> String {
    let all = ["armature", "root", "rig", "skeleton", "metarig", "scene", "rootnode", "character"];
    let above = file.nodes[b.root].parent.map(|p| label(file.doc, &file.nodes[p]));
    let plain = |n: &String| n.trim_end_matches(|c: char| c.is_ascii_digit() || "._- ".contains(c)).to_string();
    let good = above.filter(|n| !n.is_empty() && !all.contains(&plain(n).as_str()));
    good.unwrap_or_else(|| label(file.doc, &file.nodes[b.parts[0]]))
}
/// `false`: weder Mensch noch Tier
fn figure(j: &Job, file: &Source, b: &Body, title: &str, known: &mut All, made: &mut Made) -> Result<bool> {
    let mut same: Vec<usize> = b.parts.iter().filter_map(|k| file.nodes[*k].mesh).collect();
    same.push((file.nodes[b.root].global.x_axis.truncate().length() * file.scale * 100.0).round() as usize);
    if !known.contains_key(&same) {
        // Geht etwas schief, soll es bei der nächsten Kopie nicht noch einmal versucht werden
        known.insert(same.clone(), None);
        let new = first(j, file, b, title, made)?;
        known.insert(same.clone(), new);
    }
    let Some(k) = &known[&same] else { return Ok(false) };
    let at = place(&file.nodes[b.root].global);
    let pos = file.base.transform_point3(Vec3::new(at.x, at.y - k.high, at.z));
    let turn = (about(&file.base) + yaw(file, b, k.sides) - k.turn).to_degrees();
    let turn = (turn + 180.0).rem_euclid(360.0) - 180.0;
    // Die erste heißt wie ihre Datei, jede weitere bekommt eine Nummer
    let first = !made.figures.contains(&k.name);
    let name = if first { k.name.clone() } else { free(k.name.clone(), &mut made.taken) };
    made.figures.insert(k.name.clone());
    made.text += &format!(
        "\n[[entity]]\nname = \"{name}\"\ncharacter = \"{}\"\npos = [{}]\nrot = [{}, 0, 0]\n{}",
        k.name,
        list(pos).join(", "),
        digits(turn, 2),
        k.line
    );
    made.ends = [made.ends[0].min(pos), made.ends[1].max(pos + Vec3::Y * 1.8)];
    made.things += 1;
    Ok(true)
}
/// Eine Figur, die noch nicht im Spiel ist, dorthin bringen
fn first(j: &Job, file: &Source, b: &Body, title: &str, made: &mut Made) -> Result<Option<Known>> {
    let index = |k: &usize| file.nodes[*k].index;
    let keep: HashSet<usize> = b.parts.iter().map(index).collect();
    let above = std::iter::successors(file.nodes[b.root].parent, |k| file.nodes[*k].parent);
    let moving: HashSet<usize> = b.joints.iter().copied().chain(above).map(|k| index(&k)).collect();
    let o = Opts {
        scene: None,
        file_scene: None,
        up: Some("y".into()),
        turn: None,
        scale: Some(file.scale),
        library: None,
        ..j.o.clone()
    };
    let part = |top: Mat4| file.doc.only(&keep, &moving, top);
    let probe = part(Mat4::IDENTITY);
    let src = Source::new(&probe, title, &o)?;
    if !src.rig.human && src.rig.beast.is_none() {
        return Ok(None);
    }
    let sides = match src.rig.human {
        true => Some(sides(&src.rig.joints, &joints(file, b)).context("its legs are both in the same place")?),
        false => None,
    };
    let at = place(&file.nodes[b.root].global);
    let low = lowest(&probe, title, &o)? / file.scale;
    let top = Mat4::from_rotation_y(-yaw(file, b, sides)) * Mat4::from_translation(-Vec3::new(at.x, low, at.z));
    let own = free(own_name(&j.name, title, made.taken.len()), &mut made.taken);
    let animal = src.rig.beast.is_some();
    let o = Opts { no_motions: o.no_motions || animal, ..o.clone() };
    let one =
        Job { dir: j.dir.clone(), name: own.clone(), doc: part(top), o: &o, of: Some(j), owners: Default::default() };
    let turn = about(&Source::new(&one.doc, &own, &o)?.base);
    let mut new = single::bring(&one)?;
    if animal && !j.o.no_motions && !one.doc.list("animations").is_empty() {
        new.notes.insert("An animal walks by itself. Its own animations are left out".into());
    }
    made.notes.extend(new.notes.into_iter().map(|n| format!("{own}: {n}")));
    let line = if animal { String::new() } else { acts(&j.dir, &own) };
    made.models += 1;
    Ok(Some(Known { name: own, line, turn, high: at.y - low, sides }))
}
/// Orte der Gelenke, an denen das erste Netz hängt. Bei jeder Kopie stehen sie in derselben Reihenfolge
fn joints(file: &Source, b: &Body) -> Vec<Vec3> {
    let skin = b.parts.iter().find_map(|k| file.skins.all.get(&file.nodes[*k].skin?));
    skin.map_or(vec![], |s| s.0.iter().map(|k| place(&file.nodes[*k].global)).collect())
}
/// Linkes und rechtes Bein eines Menschen als Stellen in `at`, notfalls die Arme
fn sides(j: &[Joint], at: &[Vec3]) -> Option<[usize; 2]> {
    let near = |p: Vec3| (0..at.len()).min_by(|a, b| at[*a].distance(p).total_cmp(&at[*b].distance(p)));
    let of = |n: String| near(j.iter().find(|j| j.name == n)?.pos);
    ["leg", "arm"].iter().find_map(|n| {
        let s = [of(format!("{n}_l"))?, of(format!("{n}_r"))?];
        ((at[s[1]] - at[s[0]]).with_y(0.0).length() > 1e-4).then_some(s)
    })
}
/// Wohin eine Figur schaut, als Drehung um die Senkrechte von +z aus
fn yaw(file: &Source, b: &Body, sides: Option<[usize; 2]>) -> f32 {
    match sides {
        // Links und rechts sagen es genau
        Some([l, r]) => {
            let at = joints(file, b);
            facing(at[l], at[r])
        }
        // Bei einem Tier findet der Import nur Vierteldrehungen, den Rest sagt das Skelett
        None => file.nodes[b.root].parent.map_or(0.0, |p| about(&file.nodes[p].global)),
    }
}
fn facing(left: Vec3, right: Vec3) -> f32 {
    let v = right - left;
    v.z.atan2(-v.x)
}
/// Anteil einer Lage, der um die Senkrechte dreht, Bogenmaß
fn about(m: &Mat4) -> f32 {
    let (_, q, _) = m.to_scale_rotation_translation();
    let a = 2.0 * q.y.atan2(q.w);
    if a.is_finite() { a } else { 0.0 }
}
/// Unterste Stelle in ihrer Haltung, in Metern
fn lowest(doc: &Doc, name: &str, o: &Opts) -> Result<f32> {
    let still = Opts { rigid: true, ..o.clone() };
    let i = Source::new(doc, name, &still)?.convert(Cut::All)?;
    Ok(bounds(&i.mesh).0.y)
}
/// Was die Figur von sich aus tut, wenn sie nicht ohnehin steht und geht: die erste ihrer Bewegungen
fn acts(dir: &Path, own: &str) -> String {
    let read = |d: &str| -> toml::Table {
        let t = std::fs::read_to_string(dir.join(d).join(format!("{own}.toml"))).unwrap_or_default();
        t.parse().unwrap_or_default()
    };
    if read("characters").contains_key("moves") {
        return String::new();
    }
    let mine = |v: &toml::Value| v["motion"].as_str().is_some_and(|m| m.starts_with(&format!("{own}/")));
    let clip = read("anims").into_iter().find(|(_, v)| v.get("motion").is_some() && mine(v));
    clip.map_or(String::new(), |(n, _)| format!("parts.clip = {{ clip = \"{n}\" }}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    #[test]
    fn a_human_knows_where_it_looks() {
        for a in [0.0f32, 0.7, -2.5] {
            let turn = Quat::from_rotation_y(a);
            // Von +z aus gesehen liegt links bei +x
            let of = |n: &str, x: f32| Joint { name: n.into(), parent: -1, pos: turn * Vec3::new(x, 1.0, 0.1) };
            let j = [of("leg_l", 0.1), of("leg_r", -0.1)];
            let at = [Vec3::ZERO, j[1].pos, j[0].pos];
            assert_eq!(sides(&j, &at), Some([2, 1]));
            let f = facing(at[2], at[1]);
            assert!((f - a).abs() < 1e-3, "{f}");
            let lying = Mat4::from_quat(turn * Quat::from_rotation_x(-1.5708)) * Mat4::from_scale(Vec3::splat(0.01));
            assert!((about(&lying) - a).abs() < 1e-2);
        }
    }
}
