//! `skald import`: glTF-Dateien werden zu Modell, Textursätzen und Materialien im Ordner eines Spiels.
//! glTF schaut nach +z und zählt grüne Normalen nach oben, Skald schaut nach −z und zählt nach unten. Beides dreht sich hier um.
use crate::new::{name_ok, weights};
use anyhow::{Context, Result, ensure};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use image::{RgbaImage, imageops};
use serde_json::Value;
use skald_asset::{
    Bone, RawMesh, Skin, Vertex,
    gltf::{Doc, Node, float, floats, index, place},
    make::{linear, save_png, srgb},
    pack_normal, pack_tangent, unpack_normal,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Opts {
    /// File, .glb or .gltf
    file: PathBuf,
    /// Name in the game, default is the file name
    #[arg(long)]
    name: Option<String>,
    /// Scale factor, for example 0.01 if the file was made in centimetres
    #[arg(long, default_value_t = 1.0)]
    scale: f32,
    /// Turn around the vertical axis, in degrees. Default 180: forward is +z in glTF and −z in Skald
    #[arg(long, allow_hyphen_values = true)]
    turn: Option<f32>,
    /// Leave out the skeleton, the model keeps the pose from the file
    #[arg(long = "static")]
    rigid: bool,
    /// Vertex colours are already Skald masks (occlusion, snow, variation, second layer), not a colour
    #[arg(long)]
    masks: bool,
    /// One model per object in the file, each standing at its own origin. For sets of rocks or plants
    #[arg(long)]
    split: bool,
}

/// Ein Textursatz, aus dem mehrere Materialien schöpfen dürfen
struct Set {
    name: String,
    /// Texturen in der Datei: Farbe, Normale, Rauheit und Metall, Verdeckung, Leuchten
    tex: [Option<usize>; 5],
    occlusion: f32,
    /// Farbbild trägt Deckkraft
    cut: bool,
}
struct Import {
    mesh: RawMesh,
    /// Name und TOML-Zeilen
    materials: Vec<(String, String)>,
    sets: Vec<Set>,
    human: bool,
    notes: BTreeSet<String>,
}

/// Kleinbuchstaben, Ziffern und _: geht als Dateiname und als TOML-Schlüssel
fn slug(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        match c {
            'ä' => o += "ae",
            'ö' => o += "oe",
            'ü' => o += "ue",
            'ß' => o += "ss",
            c if c.is_ascii_alphanumeric() => o.push(c),
            _ if !o.is_empty() && !o.ends_with('_') => o.push('_'),
            _ => {}
        }
    }
    o.trim_end_matches('_').into()
}

pub fn run(root: &Path, game: &str, o: &Opts) -> Result<()> {
    let dir = root.join("games").join(game);
    ensure!(dir.join("game.toml").exists(), "Game '{game}' does not exist. Create it with: skald new {game}");
    ensure!(o.scale > 0.0 && o.scale.is_finite(), "--scale must be greater than 0");
    let name = o.name.clone().unwrap_or_else(|| slug(&o.file.file_stem().unwrap_or_default().to_string_lossy()));
    ensure!(name_ok(&name), "'{name}' cannot be used as a name. Choose one with --name (a–z, digits, _ and -)");
    let list = dir.join("materials.toml");
    let old = if list.exists() { std::fs::read_to_string(&list)? } else { String::new() };
    let known: toml::Table =
        toml::from_str(&old).with_context(|| format!("{} has an error, fix that first", list.display()))?;

    let doc = Doc::open(&o.file)?;
    if o.split {
        let nodes = doc.nodes();
        let all: Vec<usize> = (0..nodes.len()).filter(|k| nodes[*k].mesh.is_some()).collect();
        let mut done = BTreeSet::new();
        let mut names = vec![];
        for (k, n) in all.iter().enumerate() {
            let own = slug(nodes[*n].name.trim_end_matches("_LOD0"));
            let own = own.strip_prefix(&format!("{name}_")).unwrap_or(&own).to_string();
            let own = format!("{name}_{}", if own.is_empty() || own == name { k.to_string() } else { own });
            let mut i = convert(&doc, &name, o, Some(*n))?;
            // Mitte über den Ursprung, Unterkante auf den Boden
            let (lo, hi) = i
                .mesh
                .vertices
                .iter()
                .fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())));
            let mid = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
            i.mesh.vertices.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) - mid).into());
            for s in i.sets.iter().filter(|s| !done.contains(&s.name)) {
                println!("  Textures   textures/{}_*.png  {}", s.name, write_set(&doc, s, &dir.join("textures"))?);
            }
            done.extend(i.sets.iter().map(|s| s.name.clone()));
            add_materials(&list, &i.materials, &o.file)?;
            i.mesh.save(&dir.join("models").join(format!("{own}.skraw")))?;
            let s = hi - lo;
            println!(
                "  Model      models/{own}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m",
                i.mesh.tri_material.len(),
                s.x,
                s.y,
                s.z
            );
            names.push(own);
        }
        ensure!(!names.is_empty(), "The file contains no objects");
        println!("Done: {}", names.join(", "));
        return Ok(());
    }
    let mut i = convert(&doc, &name, o, None)?;
    for s in &i.sets {
        println!("  Textures   textures/{}_*.png  {}", s.name, write_set(&doc, s, &dir.join("textures"))?);
    }
    for (n, _) in i.materials.iter().filter(|m| known.contains_key(&m.0)) {
        i.notes.insert(format!("Material '{n}' is already in materials.toml and stays as it is. Delete its section and import again to get a new one"));
    }
    add_materials(&list, &i.materials, &o.file)?;
    println!("  Materials  {}", i.mesh.materials.join(", "));
    let (lo, hi) =
        i.mesh.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())));
    let s = hi - lo;
    i.mesh.save(&dir.join("models").join(format!("{name}.skraw")))?;
    println!(
        "  Model      models/{name}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m (width, height, depth){}",
        i.mesh.tri_material.len(),
        s.x,
        s.y,
        s.z,
        if i.mesh.bones.is_empty() { String::new() } else { format!(", {} bones", i.mesh.bones.len()) }
    );
    if s.max_element() > 200.0 || s.max_element() < 0.02 {
        i.notes.insert(format!(
            "The model is {:.3} m large. If the unit is wrong, import again with --scale",
            s.max_element()
        ));
    }
    let clips: Vec<&str> = doc.list("animations").iter().map(|a| a["name"].as_str().unwrap_or("unnamed")).collect();
    if !clips.is_empty() {
        i.notes.insert(format!(
            "Animation clips are not imported ({}). anims/*.toml describes targets for hands and feet, not bone curves",
            clips.join(", ")
        ));
    }
    if i.human {
        // Gehen und Stehen rechnet die Engine, dafür genügt eine Grundhaltung
        let u = hi.y / 1.8;
        let ch = include_str!("../template/character.toml")
            .replace("\"wanderer\"", &format!("\"{name}\""))
            .replace("anims/wanderer", &format!("anims/{name}"));
        let ch = ch
            .replace("radius = 0.30", &format!("radius = {:.2}", 0.3 * u))
            .replace("height = 1.8", &format!("height = {:.2}", hi.y));
        for (d, t) in [("characters", ch), ("anims", include_str!("../template/anims.toml").into())] {
            let p = dir.join(d).join(format!("{name}.toml"));
            if !p.exists() {
                std::fs::create_dir_all(dir.join(d))?;
                std::fs::write(p, t.replace("\r\n", "\n"))?;
                println!("  Character  {d}/{name}.toml");
            }
        }
    }
    i.notes.iter().for_each(|n| println!("  Note: {n}"));
    let kind = if i.human { "character" } else { "model" };
    println!(
        "Done, the files are in games/{game}/. Add this to a scene:\n[[entity]]\nname = \"{name}\"\n{kind} = \"{name}\"\npos = [0, 0, 0]"
    );
    Ok(())
}

/// Neue Materialien anhängen, vorhandene bleiben unangetastet
fn add_materials(list: &Path, new: &[(String, String)], file: &Path) -> Result<()> {
    let old = if list.exists() { std::fs::read_to_string(list)? } else { String::new() };
    let known: toml::Table = toml::from_str(&old)?;
    let mut text = String::new();
    for (n, t) in new.iter().filter(|m| !known.contains_key(&m.0)) {
        write!(text, "[{n}]\n{t}")?;
    }
    if !text.is_empty() {
        let file = file.file_name().unwrap_or_default().to_string_lossy().replace(char::is_control, " ");
        let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
        std::fs::write(list, format!("{old}{gap}\n# From {file}\n{text}"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------- Skelett
/// Gelenk der Datei in Skald-Lage
struct Joint {
    name: String,
    parent: i32,
    pos: Vec3,
}
/// Teile eines Namens in Kleinbuchstaben: "mixamorig:LeftUpLeg" wird zu left, up, leg
fn words(s: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    let mut last = ' ';
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            if !last.is_ascii_alphabetic() || c.is_uppercase() && last.is_lowercase() {
                o.push(String::new());
            }
            o.last_mut().unwrap().push(c.to_ascii_lowercase());
        }
        last = c;
    }
    o
}
/// Skald-Name eines Glieds. Kennt Mixamo, Unreal, Rigify, Biped, VRM und die üblichen freien Figuren.
fn limb(name: &str) -> Option<&'static str> {
    let (mut side, mut core) = (None, String::new());
    for w in words(name) {
        match w.as_str() {
            "l" | "left" => side = Some(0),
            "r" | "right" => side = Some(1),
            "mixamorig" | "bip" | "j" | "def" | "cc" | "base" | "bone" | "armature" | "valvebiped" | "rig"
            | "character" | "b" | "c" | "jnt" | "joint" | "skeleton" | "torso" => {}
            _ => core += &w,
        }
    }
    let k = match core.as_str() {
        "head" => return Some("head"),
        "arm" | "upperarm" | "uparm" => ["arm_l", "arm_r"],
        "forearm" | "lowerarm" | "lowarm" => ["fore_l", "fore_r"],
        "hand" | "wrist" | "palm" | "fist" => ["hand_l", "hand_r"],
        "upleg" | "upperleg" | "thigh" => ["leg_l", "leg_r"],
        "leg" | "lowerleg" | "lowleg" | "shin" | "calf" => ["shin_l", "shin_r"],
        "foot" | "ankle" => ["foot_l", "foot_r"],
        "toe" | "toes" | "ball" => ["toe_l", "toe_r"],
        _ => return None,
    };
    side.map(|s| k[s])
}
/// Skelett auf die Namen bringen, die Gang und Posen brauchen. Hals, Schlüsselbein und Wirbel werden notfalls ergänzt.
/// Gibt für jedes alte Gelenk die neue Stelle zurück, `None` = kein Mensch, dann bleibt alles, wie es war.
fn human(j: &mut Vec<Joint>) -> Option<Vec<usize>> {
    let mut at: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, b) in j.iter().enumerate() {
        if let Some(n) = limb(&b.name) {
            at.entry(n).or_insert(i);
        }
    }
    let up = |mut i: usize| -> Vec<usize> {
        let mut v = vec![i];
        while j[i].parent >= 0 {
            i = j[i].parent as usize;
            v.push(i);
        }
        v
    };
    // Glieder müssen aneinander hängen, sonst waren die Namen Zufall
    for c in [
        ["arm_l", "fore_l", "hand_l"],
        ["arm_r", "fore_r", "hand_r"],
        ["leg_l", "shin_l", "foot_l"],
        ["leg_r", "shin_r", "foot_r"],
    ] {
        let [a, b, c] = c.map(|n| at.get(n).copied());
        if !(up(c?).contains(&b?) && up(b?).contains(&a?)) {
            return None;
        }
    }
    at.retain(|n, i| {
        !n.starts_with("toe") || up(*i).iter().any(|k| limb(&j[*k].name).is_some_and(|l| l.starts_with("foot")))
    });
    let common = |a: usize, b: usize| {
        let u = up(b);
        up(a).into_iter().find(|i| u.contains(i))
    };
    let head = *at.get("head")?;
    let hips = common(common(at["leg_l"], at["leg_r"])?, head)?;
    let chest = common(common(at["arm_l"], at["arm_r"])?, head)?;
    let mut line = up(head);
    line.truncate(line.iter().position(|i| *i == hips)? + 1);
    line.reverse();
    let c = line.iter().position(|i| *i == chest)?;
    if c == 0 || chest == head {
        return None;
    }
    let mut set: Vec<(usize, String)> = at.iter().map(|(n, i)| (*i, n.to_string())).collect();
    set.extend([(hips, "hips".into()), (chest, "chest".into())]);
    // Zwischenstücke: (Name, Kind, Eltern, wie weit vom Eltern zum Kind)
    let mut add: Vec<(String, usize, usize, f32)> = vec![];
    if c > 1 {
        set.push((line[1], "spine".into()))
    } else {
        add.push(("spine".into(), chest, hips, 0.5))
    }
    if line.len() > c + 2 {
        set.push((line[c + 1], "neck".into()))
    } else {
        add.push(("neck".into(), head, chest, 0.75))
    }
    for (cl, arm) in [("clav_l", "arm_l"), ("clav_r", "arm_r")] {
        let p = up(at[arm]);
        if p[1] == chest { add.push((cl.into(), p[0], chest, 0.35)) } else { set.push((p[1], cl.into())) }
    }
    for (i, b) in j.iter_mut().enumerate() {
        b.name = match set.iter().find(|s| s.0 == i) {
            Some(s) => s.1.clone(),
            // Übrige Knochen dürfen den festen Namen nicht in die Quere kommen
            None => format!("x_{}", slug(&b.name)),
        };
    }
    for (name, child, parent, t) in add {
        let pos = j[parent].pos.lerp(j[child].pos, t);
        j.push(Joint { name, parent: parent as i32, pos });
        j[child].parent = j.len() as i32 - 1;
    }
    // Ergänzte stehen am Ende, Eltern müssen aber vor Kindern stehen
    let mut order: Vec<usize> = vec![];
    while order.len() < j.len() {
        order.extend(
            (0..j.len())
                .filter(|i| !order.contains(i) && (j[*i].parent < 0 || order.contains(&(j[*i].parent as usize))))
                .collect::<Vec<_>>(),
        );
    }
    let new: Vec<usize> = (0..j.len()).map(|i| order.iter().position(|o| *o == i).unwrap()).collect();
    let mut old: Vec<Option<Joint>> = std::mem::take(j).into_iter().map(Some).collect();
    j.extend(order.iter().map(|o| old[*o].take().unwrap()));
    j.iter_mut().filter(|b| b.parent >= 0).for_each(|b| b.parent = new[b.parent as usize] as i32);
    Some(new)
}

// ---------------------------------------------------------------- Netz
fn convert(doc: &Doc, name: &str, o: &Opts, only: Option<usize>) -> Result<Import> {
    let nodes = doc.nodes();
    let mut notes = BTreeSet::new();
    // Gelenke aller Häute, die in der Szene vorkommen
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut skins: HashMap<usize, (Vec<usize>, Vec<Mat4>)> = HashMap::new();
    let stelle: HashMap<usize, usize> = nodes.iter().enumerate().map(|(k, n)| (n.index, k)).collect();
    for s in nodes.iter().filter(|n| n.mesh.is_some()).filter_map(|n| n.skin) {
        let x = &doc.list("skins").get(s).context("the skin is missing in the file")?;
        let ids: Vec<usize> = x["joints"]
            .as_array()
            .context("the skin has no joints")?
            .iter()
            .map(|j| index(j).and_then(|j| stelle.get(&j).copied()).context("a joint is not part of the scene"))
            .collect::<Result<_>>()?;
        let inv = match index(&x["inverseBindMatrices"]) {
            Some(a) => doc.vecs::<16>(a)?.iter().map(Mat4::from_cols_array).collect(),
            None => vec![Mat4::IDENTITY; ids.len()],
        };
        ensure!(inv.len() >= ids.len(), "Skin {s}: too few inverse bind matrices");
        used.extend(&ids);
        skins.insert(s, (ids, inv));
    }
    let mut turn = o.turn.unwrap_or(180.0);
    let base = |turn: f32| Mat4::from_scale(Vec3::splat(o.scale)) * Mat4::from_rotation_y(turn.to_radians());
    let mut joints: Vec<Joint> = vec![];
    // Knoten → Knochen
    let mut bone: HashMap<usize, usize> = HashMap::new();
    let mut is_human = false;
    if !o.rigid && !used.is_empty() {
        let above = |mut n: usize| {
            while let Some(p) = nodes[n].parent {
                if used.contains(&p) {
                    return Some(p);
                }
                n = p;
            }
            None
        };
        for n in &used {
            bone.insert(*n, joints.len());
            joints.push(Joint {
                name: nodes[*n].name.clone(),
                parent: above(*n).map_or(-1, |p| bone[&p] as i32),
                pos: place(&nodes[*n].global),
            });
        }
        if let Some(new) = human(&mut joints) {
            is_human = true;
            bone.values_mut().for_each(|b| *b = new[*b]);
            // Links ist von vorne gesehen −x. Stimmt das nicht, schaut die Figur in der Datei nach hinten
            let x = |n: &str| {
                (Mat4::from_rotation_y(turn.to_radians())
                    * joints.iter().find(|j| j.name == n).unwrap().pos.extend(1.0))
                .x
            };
            if o.turn.is_none() && x("arm_l") > x("arm_r") {
                turn = 0.0;
            }
        } else {
            let mut seen = BTreeSet::new();
            for (i, j) in joints.iter_mut().enumerate() {
                j.name =
                    Some(slug(&j.name)).filter(|n| !n.is_empty() && !seen.contains(n)).unwrap_or(format!("bone_{i}"));
                seen.insert(j.name.clone());
            }
            notes.insert("The skeleton is not human: it only moves as a bone chain (`body` in characters/*.toml). For an object that does not move, use --static".into());
        }
        ensure!(
            joints.len() <= 256,
            "{} bones are too many, the limit is 256. --static imports the model without its skeleton",
            joints.len()
        );
    }
    let base = base(turn);

    let mut m = RawMesh { tangents: true, ..Default::default() };
    // Je Dreieck: Material der Datei und Farbton aus den Ecken
    let mut tint: Vec<(Option<usize>, Vec3)> = vec![];
    for (at, n) in nodes.iter().enumerate() {
        if !doc.list("nodes")[n.index]["extensions"]["EXT_mesh_gpu_instancing"].is_null() {
            notes
                .insert("Instancing (EXT_mesh_gpu_instancing) is ignored. Use [[scatter]] in the scene instead".into());
        }
        let Some(mesh) = n.mesh.filter(|_| only.is_none_or(|k| k == at)) else { continue };
        let mesh = doc.list("meshes").get(mesh).context("a mesh is missing in the file")?;
        // Starre Teile an einem Knochen gehen mit ihm mit
        let mut hold = Some(at);
        while let Some(h) = hold.filter(|h| !bone.contains_key(h)) {
            hold = nodes[h].parent;
        }
        let hold = hold.map_or(0, |h| bone[&h] as u8);
        for p in mesh["primitives"].as_array().map_or(&[][..], |a| a) {
            let part = Part {
                doc,
                nodes: &nodes,
                node: n,
                skin: n.skin.and_then(|s| skins.get(&s)),
                base,
                bone: &bone,
                hold,
                masks: o.masks,
            };
            part.add(p, &mut m, &mut tint, &mut notes)?;
        }
    }
    ensure!(!m.indices.is_empty(), "The file contains no triangles");
    if is_human {
        // Füße auf den Boden, sonst schwebt oder versinkt die Figur
        let low = m.vertices.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
        if low.abs() > 0.02 {
            m.vertices.iter_mut().for_each(|v| v.pos[1] -= low);
            notes.insert(format!("Character moved by {:.2} m so that it stands on the ground", -low));
        }
        let low = if low.abs() > 0.02 { low } else { 0.0 };
        joints.iter_mut().for_each(|j| j.pos = base.transform_point3(j.pos) - Vec3::Y * low);
    } else {
        joints.iter_mut().for_each(|j| j.pos = base.transform_point3(j.pos));
    }
    m.bones = joints
        .iter()
        .map(|j| Bone {
            name: j.name.clone(),
            parent: j.parent,
            pos: j.pos - if j.parent >= 0 { joints[j.parent as usize].pos } else { Vec3::ZERO },
            rot: Quat::IDENTITY,
        })
        .collect();

    // Pflanzen wiegen sich von selbst: Ausschlag wächst mit der Höhe
    if doc.list("materials").iter().any(|m| cut(doc, m)) && m.bones.is_empty() {
        let (lo, hi) = m.vertices.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[1]), b.max(v.pos[1])));
        let h = (hi - lo).max(1e-3);
        for v in &mut m.vertices {
            let t = (v.pos[1] - lo) / h;
            v.color[3] = ((h * 0.07).min(0.16) * t.powf(1.6) * 255.0).round() as u8;
        }
    }
    // Farbtöne je Material zusammenfassen
    let mut i = Import { mesh: m, materials: vec![], sets: vec![], human: is_human, notes };
    let order: BTreeSet<Option<usize>> = tint.iter().map(|t| t.0).collect();
    let mut taken = BTreeSet::new();
    let mut to: HashMap<(Option<usize>, usize), u32> = HashMap::new();
    let mut pick = vec![0; tint.len()];
    for mat in &order {
        let mine: Vec<usize> = (0..tint.len()).filter(|k| tint[*k].0 == *mat).collect();
        let (colors, which) = palette(&mine.iter().map(|k| tint[*k].1).collect::<Vec<_>>());
        mine.iter().zip(which).for_each(|(k, w)| pick[*k] = w);
        let src = mat.and_then(|k| doc.list("materials").get(k)).unwrap_or(&Value::Null);
        let own = slug(src["name"].as_str().unwrap_or(""));
        let own = if order.len() == 1 || own == name {
            name.to_string()
        } else if own.is_empty() {
            format!("{name}_{}", mat.map_or("none".into(), |m| m.to_string()))
        } else if own.starts_with(&format!("{name}_")) {
            own
        } else {
            format!("{name}_{own}")
        };
        let free = |n: String, taken: &mut BTreeSet<String>| {
            let r = (1..)
                .map(|k| if k == 1 { n.clone() } else { format!("{n}_{k}") })
                .find(|n| !taken.contains(n))
                .unwrap();
            taken.insert(r.clone());
            r
        };
        let own = free(own, &mut taken);
        let (color, text) = material(doc, src, &own, &mut i)?;
        for (k, c) in colors.iter().enumerate() {
            let n = if k == 0 { own.clone() } else { free(format!("{own}_f{k}"), &mut taken) };
            i.materials.push((n.clone(), text.replace("TINT", &list(&(color * *c).to_array()))));
            to.insert((*mat, k), i.mesh.material(&n));
        }
        if colors.len() > 1 {
            i.notes
                .insert(format!("The vertex colours of '{own}' became {} materials with their own tint", colors.len()));
        }
    }
    i.mesh.tri_material = tint.iter().zip(&pick).map(|(t, p)| to[&(t.0, *p)]).collect();
    Ok(i)
}

/// Ähnliche Farben zusammenlegen, höchstens 16. Verglichen wird, wie das Auge es sieht (sRGB).
fn palette(t: &[Vec3]) -> (Vec<Vec3>, Vec<usize>) {
    let eye = |c: Vec3| Vec3::from(c.to_array().map(srgb));
    let mut near = 0.03;
    loop {
        let mut c: Vec<(Vec3, Vec3, f32)> = vec![];
        let mut w = Vec::with_capacity(t.len());
        for t in t {
            let e = eye(*t);
            let k = c.iter().position(|c| c.0.distance(e) < near).unwrap_or_else(|| {
                c.push((e, Vec3::ZERO, 0.0));
                c.len() - 1
            });
            c[k].1 += *t;
            c[k].2 += 1.0;
            w.push(k);
            if c.len() > 16 {
                break;
            }
        }
        if c.len() <= 16 {
            return (c.iter().map(|c| c.1 / c.2).collect(), w);
        }
        near *= 1.4;
    }
}

/// Ein Netzteil an seinem Platz in der Szene
struct Part<'a> {
    doc: &'a Doc,
    nodes: &'a [Node],
    node: &'a Node,
    skin: Option<&'a (Vec<usize>, Vec<Mat4>)>,
    base: Mat4,
    /// Knoten → Knochen, leer ohne Skelett
    bone: &'a HashMap<usize, usize>,
    hold: u8,
    masks: bool,
}
impl Part<'_> {
    fn add(
        &self,
        p: &Value,
        m: &mut RawMesh,
        tint: &mut Vec<(Option<usize>, Vec3)>,
        notes: &mut BTreeSet<String>,
    ) -> Result<()> {
        let at = &p["attributes"];
        if !p["targets"].is_null() {
            notes.insert("Morph targets are not supported, the base shape is used".into());
        }
        let pos = self.doc.vecs::<3>(index(&at["POSITION"]).context("a mesh has no positions")?)?;
        let n = pos.len();
        let idx: Vec<u32> = match index(&p["indices"]) {
            Some(a) => self.doc.read(a)?.1.iter().map(|x| *x as u32).collect(),
            None => (0..n as u32).collect(),
        };
        ensure!(idx.iter().all(|i| (*i as usize) < n), "an index points outside the mesh");
        let mut idx: Vec<u32> = match index(&p["mode"]).unwrap_or(4) {
            4 => idx[..idx.len() / 3 * 3].to_vec(),
            5 => idx
                .windows(3)
                .enumerate()
                .flat_map(|(k, w)| if k % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] })
                .collect(),
            6 => idx.get(1..).unwrap_or(&[]).windows(2).flat_map(|w| [w[0], w[1], idx[0]]).collect(),
            _ => {
                notes.insert("Points and lines are ignored".into());
                return Ok(());
            }
        };
        let read = |k: &str| -> Result<Option<(usize, Vec<f64>)>> {
            let Some(a) = index(&at[k]) else { return Ok(None) };
            let r = self.doc.read(a)?;
            ensure!(r.1.len() >= r.0 * n, "{k} has too few values");
            Ok(Some(r))
        };
        let vec = |f: &Option<(usize, Vec<f64>)>, i: usize| {
            f.as_ref().map(|(w, v)| Vec3::from(std::array::from_fn(|k| if k < *w { v[i * w + k] as f32 } else { 0.0 })))
        };

        // Lage jeder Ecke: vom Knoten oder aus den Gelenken in ihrer Haltung
        let still = self.base * self.node.global;
        let mut place = vec![still; n];
        let mut skin = vec![
            Skin { joints: [self.hold, 0, 0, 0], weights: [255, 0, 0, 0] };
            if self.bone.is_empty() { 0 } else { n }
        ];
        if let Some((ids, inv)) = self.skin {
            let mats: Vec<Mat4> = ids.iter().zip(inv).map(|(j, i)| self.base * self.nodes[*j].global * *i).collect();
            let mut w: Vec<Vec<(usize, f32)>> = vec![vec![]; n];
            for s in 0..4 {
                let (Some((jn, j)), Some((wn, v))) = (read(&format!("JOINTS_{s}"))?, read(&format!("WEIGHTS_{s}"))?)
                else {
                    break;
                };
                ensure!(jn == 4 && wn == 4, "Every vertex needs four joints");
                for i in 0..n * 4 {
                    ensure!((j[i] as usize) < ids.len(), "a joint points outside the skin");
                    if v[i] > 0.0 {
                        w[i / 4].push((j[i] as usize, v[i] as f32));
                    }
                }
            }
            for (i, w) in w.iter_mut().enumerate().filter(|(_, w)| !w.is_empty()) {
                let sum: f32 = w.iter().map(|w| w.1).sum();
                place[i] = w.iter().fold(Mat4::ZERO, |m, (j, k)| m + mats[*j] * (*k / sum));
                w.sort_by(|a, b| b.1.total_cmp(&a.1));
                if let Some(s) = skin.get_mut(i) {
                    let four: [(usize, f32); 4] = std::array::from_fn(|k| w.get(k).copied().unwrap_or((w[0].0, 0.0)));
                    *s = Skin { joints: four.map(|f| self.bone[&ids[f.0]] as u8), weights: weights(four.map(|f| f.1)) };
                }
            }
        }
        let mirror = place.first().is_some_and(|m| m.determinant() < 0.0);
        if mirror {
            idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }

        // Farben der Ecken: überall gleich → Farbton, grau → Verdeckung, bunt → je Dreieck ein Farbton
        let col = read("COLOR_0")?;
        let mut color = vec![[255, 0, 128, 0]; n];
        let mut tones = vec![Vec3::ONE; idx.len() / 3];
        if let (true, Some((w, v))) = (self.masks, &col) {
            color
                .iter_mut()
                .zip(v.chunks_exact(*w))
                .for_each(|(c, v)| c.iter_mut().zip(v).for_each(|(c, v)| *c = (v * 255.0).round() as u8));
        } else if col.is_some() && n > 0 {
            let c: Vec<Vec3> = (0..n).map(|i| vec(&col, i).unwrap()).collect();
            let top = c.iter().map(|c| c.max_element()).fold(0.0, f32::max);
            if c.iter().all(|x| x.distance(c[0]) < 0.004) {
                tones.fill(c[0]);
            } else if c.iter().all(|c| c.max_element() - c.min_element() < 0.02) {
                tones.fill(Vec3::splat(top));
                color.iter_mut().zip(&c).for_each(|(o, c)| o[0] = (c.x / top * 255.0).round() as u8);
                notes.insert("Grey vertex colours are used as occlusion".into());
            } else {
                tones
                    .iter_mut()
                    .zip(idx.chunks_exact(3))
                    .for_each(|(o, t)| *o = t.iter().map(|i| c[*i as usize]).sum::<Vec3>() / 3.0);
            }
        }

        let mat = index(&p["material"]);
        let (set, by) = textures(mat.and_then(|k| self.doc.list("materials").get(k)).unwrap_or(&Value::Null))
            .into_iter()
            .find(|t| !t.is_null())
            .map_or((0, [0.0, 0.0, 0.0, 1.0, 1.0]), uv_of);
        let uv = read(&format!("TEXCOORD_{set}"))?;
        let (sin, cos) = by[2].sin_cos();
        let (nrm, tan) = (read("NORMAL")?, read("TANGENT")?.filter(|t| t.0 == 4));
        let mut v: Vec<Vertex> = (0..n)
            .map(|i| {
                let q = vec(&uv, i).unwrap_or_default() * Vec3::new(by[3], by[4], 1.0);
                let turn = Mat3::from_mat4(place[i]);
                Vertex {
                    pos: place[i].transform_point3(pos[i].into()).into(),
                    normal: pack_normal(
                        (turn.inverse().transpose() * vec(&nrm, i).unwrap_or(Vec3::Y)).normalize_or(Vec3::Y),
                    ),
                    // Skald zählt die zweite Richtung mit dem Bild nach unten, glTF nach oben: Vorzeichen dreht sich um
                    tangent: tan.as_ref().map_or(0, |(_, t)| {
                        pack_tangent(
                            (turn * vec(&tan, i).unwrap()).normalize_or(Vec3::X),
                            if mirror { 1.0 } else { -1.0 } * t[i * 4 + 3] as f32,
                        )
                    }),
                    uv: [cos * q.x + sin * q.y + by[0], cos * q.y - sin * q.x + by[1]],
                    color: color[i],
                }
            })
            .collect();
        ensure!(
            v.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())),
            "the mesh contains invalid numbers (NaN)"
        );
        if nrm.is_none() {
            // Ohne Normalen ist jedes Dreieck flach
            v = idx.iter().map(|i| v[*i as usize]).collect();
            if !skin.is_empty() {
                skin = idx.iter().map(|i| skin[*i as usize]).collect();
            }
            idx = (0..idx.len() as u32).collect();
            for t in v.chunks_exact_mut(3) {
                let p = [0, 1, 2].map(|k| Vec3::from(t[k].pos));
                let n = pack_normal((p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y));
                t.iter_mut().for_each(|v| v.normal = n);
            }
        }
        if tan.is_none() || nrm.is_none() {
            tangents(&mut v, &mut skin, &mut idx);
        }
        let from = m.vertices.len() as u32;
        m.vertices.append(&mut v);
        m.skin.append(&mut skin);
        m.indices.extend(idx.iter().map(|i| i + from));
        tint.extend(tones.into_iter().map(|t| (mat, t)));
        Ok(())
    }
}
/// Tangenten aus den UV. Gespiegelte Hälften bekommen eigene Ecken, sonst heben sie sich an der Naht auf.
fn tangents(v: &mut Vec<Vertex>, skin: &mut Vec<Skin>, idx: &mut [u32]) {
    let n = v.len();
    let mut twin = vec![[u32::MAX; 2]; n];
    let mut sum: Vec<[Vec3; 2]> = vec![[Vec3::ZERO; 2]; n];
    for t in idx.chunks_exact_mut(3) {
        let c = [0, 1, 2].map(|k| v[t[k] as usize]);
        let (p, w) = (c.map(|c| Vec3::from(c.pos)), c.map(|c| Vec2::from(c.uv)));
        let (e1, e2, d1, d2) = (p[1] - p[0], p[2] - p[0], w[1] - w[0], w[2] - w[0]);
        let det = d1.perp_dot(d2);
        let side = (det < 0.0) as usize;
        let area = e1.cross(e2).length();
        let (a, b) = if det.abs() > 1e-16 {
            ((e1 * d2.y - e2 * d1.y) / det, (e2 * d1.x - e1 * d2.x) / det)
        } else {
            (Vec3::ZERO, Vec3::ZERO)
        };
        for i in t {
            let k = &mut twin[*i as usize];
            if k[side] == u32::MAX {
                if k[1 - side] == u32::MAX {
                    k[side] = *i;
                } else {
                    k[side] = v.len() as u32;
                    v.push(v[*i as usize]);
                    sum.push([Vec3::ZERO; 2]);
                    if !skin.is_empty() {
                        skin.push(skin[*i as usize]);
                    }
                }
            }
            *i = k[side];
            sum[*i as usize][0] += a.normalize_or_zero() * area;
            sum[*i as usize][1] += b.normalize_or_zero() * area;
        }
    }
    for (v, [a, b]) in v.iter_mut().zip(sum) {
        let n = unpack_normal(v.normal);
        let t = (a - n * n.dot(a)).try_normalize().unwrap_or_else(|| n.any_orthonormal_vector());
        v.tangent = pack_tangent(t, n.cross(t).dot(b));
    }
}

// ---------------------------------------------------------------- Material
/// Texturverweise eines Materials: Farbe, Normale, Rauheit und Metall, Verdeckung, Leuchten
fn textures(m: &Value) -> [&Value; 5] {
    let p = &m["pbrMetallicRoughness"];
    let base = if p["baseColorTexture"].is_null() {
        &m["extensions"]["KHR_materials_pbrSpecularGlossiness"]["diffuseTexture"]
    } else {
        &p["baseColorTexture"]
    };
    [base, &m["normalTexture"], &p["metallicRoughnessTexture"], &m["occlusionTexture"], &m["emissiveTexture"]]
}
/// UV-Satz und seine Verschiebung, Drehung, Streckung
fn uv_of(t: &Value) -> (usize, [f32; 5]) {
    let x = &t["extensions"]["KHR_texture_transform"];
    let ([ox, oy], [sx, sy]) = (floats(&x["offset"], [0.0; 2]), floats(&x["scale"], [1.0; 2]));
    (index(&x["texCoord"]).or(index(&t["texCoord"])).unwrap_or(0), [ox, oy, float(&x["rotation"], 0.0), sx, sy])
}
fn num(x: f32) -> String {
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}
fn list(v: &[f32]) -> String {
    format!("[{}]", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}
/// Grundfarbe und TOML-Zeilen, `TINT` steht für den Farbton. Legt den Textursatz an, falls er neu ist.
fn material(doc: &Doc, src: &Value, name: &str, i: &mut Import) -> Result<(Vec3, String)> {
    let (p, ext) = (&src["pbrMetallicRoughness"], &src["extensions"]);
    let old = &ext["KHR_materials_pbrSpecularGlossiness"];
    let old = (p.is_null() && !old.is_null()).then_some(old);
    let color = Vec3::from(floats::<3>(old.map_or(&p["baseColorFactor"], |o| &o["diffuseFactor"]), [1.0; 3]));
    let (rough, metal) = match old {
        Some(o) => (1.0 - float(&o["glossinessFactor"], 1.0), 0.0),
        // Ganz ohne Material wäre es laut glTF blankes Metall, gemeint ist das nie
        None if src.is_null() => (0.8, 0.0),
        None => (float(&p["roughnessFactor"], 1.0), float(&p["metallicFactor"], 1.0)),
    };
    let glow = Vec3::from(floats::<3>(&src["emissiveFactor"], [0.0; 3]))
        * float(&ext["KHR_materials_emissive_strength"]["emissiveStrength"], 1.0);
    let info = textures(src);
    let first = info.iter().find(|t| !t.is_null()).map(|t| uv_of(t));
    let mut tex = [None; 5];
    for (k, t) in info.iter().enumerate().filter(|(k, t)| !t.is_null() && (*k != 4 || glow != Vec3::ZERO)) {
        if Some(uv_of(t)) == first {
            tex[k] = index(&t["index"]);
        } else {
            i.notes.insert(format!(
                "Material '{name}': {} uses different UVs and is left out",
                ["colour", "normal", "roughness", "occlusion", "emission"][k]
            ));
        }
    }
    let occlusion = if tex[3].is_some() { float(&info[3]["strength"], 1.0) } else { 1.0 };
    let leaf = cut(doc, src) && tex[0].is_some();
    let set = match i.sets.iter().find(|s| s.tex == tex && s.occlusion == occlusion && s.cut == leaf) {
        Some(s) => s.name.clone(),
        None => {
            // Einfarbiges teilt sich einen weißen Satz
            let n = if tex == [None; 5] { "plain_white".to_string() } else { name.to_string() };
            i.sets.push(Set { name: n.clone(), tex, occlusion, cut: leaf });
            n
        }
    };
    let mut t = format!(
        "a = {{ set = \"{set}\", size = 1, uv = true, tint = TINT, rough = {}, metal = {}, bump = {} }}\nwear = 0\n",
        num(rough),
        num(metal),
        num(float(&info[1]["scale"], 1.0))
    );
    if leaf {
        t += "cutout = true\nsss = 0.6\n";
    } else if src["doubleSided"].as_bool().unwrap_or(false) {
        t += "two_sided = true\n";
    }
    if glow != Vec3::ZERO {
        let c = tex[4].map(|x| anyhow::Ok(shine(&doc.image(x)?))).transpose()?.map_or(Vec3::ONE, |(c, _)| c);
        write!(
            t,
            "emissive = {}\n{}",
            list(&(glow * c).to_array()),
            if tex[4].is_some() { "glow_mask = 1\n" } else { "" }
        )?;
        i.notes.insert(format!("Material '{name}' only glows if its entity has `glow = 1` in the scene"));
    }
    if let Some(a @ ("MASK" | "BLEND")) = src["alphaMode"].as_str().filter(|_| !leaf) {
        i.notes.insert(format!(
            "Material '{name}' is {}, Skald draws it opaque",
            if a == "MASK" { "cut out" } else { "transparent" }
        ));
    }
    let lost: Vec<&str> = ext.as_object().map_or(vec![], |o| {
        o.keys()
            .map(|k| k.trim_start_matches("KHR_materials_"))
            .filter(|k| !["emissive_strength", "pbrSpecularGlossiness", "ior", "specular", "unlit"].contains(k))
            .collect()
    });
    if !lost.is_empty() {
        i.notes.insert(format!("Material '{name}': {} is not supported by Skald", lost.join(", ")));
    }
    Ok((color, t))
}
/// Ausgeschnittene Form: das Material will Transparenz und sein Farbbild hat wirklich durchsichtige Stellen
fn cut(doc: &Doc, m: &Value) -> bool {
    matches!(m["alphaMode"].as_str(), Some("MASK" | "BLEND"))
        && index(&textures(m)[0]["index"])
            .and_then(|t| doc.image(t).ok())
            .is_some_and(|i| i.pixels().step_by(37).any(|p| p[3] < 60))
}
/// Leuchtbild: gemeinsame Farbe (heller Punkt = volle Stärke) und größter Wert. Die Engine kennt nur eine Maske je Bild.
fn shine(img: &RgbaImage) -> (Vec3, f32) {
    let (mut sum, mut top) = (Vec3::ZERO, 0.0f32);
    for p in img.pixels() {
        let c = glowing(p);
        sum += c;
        top = top.max(c.max_element());
    }
    (sum / sum.max_element().max(1e-9) * top, top)
}
fn glowing(p: &image::Rgba<u8>) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32).to_array().map(|c| linear(c / 255.0)).into()
}

/// Bilder auf eine gemeinsame Zweierpotenz bringen und in Skalds Aufteilung schreiben
fn write_set(doc: &Doc, s: &Set, dir: &Path) -> Result<String> {
    if s.name == "plain_white"
        && ["base", "norm", "orm", "height"].iter().all(|k| dir.join(format!("plain_white_{k}.png")).exists())
    {
        return Ok("exists already".into());
    }
    let mut img = [const { None }; 5];
    for (o, t) in img.iter_mut().zip(s.tex) {
        *o = t.map(|t| doc.image(t)).transpose()?;
    }
    let near = |x: u32| {
        let up = x.next_power_of_two();
        (if up - x > x - up / 2 { up / 2 } else { up }).clamp(16, 4096)
    };
    let (w, h) = img.iter().flatten().fold((1, 1), |(w, h), i: &RgbaImage| (w.max(i.width()), h.max(i.height())));
    let (w, h) = (near(w), near(h));
    let img = img.map(|i: Option<RgbaImage>| {
        i.map(|i| if i.dimensions() == (w, h) { i } else { imageops::resize(&i, w, h, imageops::FilterType::Triangle) })
    });
    let px = |k: usize, or: [u8; 3]| -> Vec<[u8; 3]> {
        img[k].as_ref().map_or(vec![or; (w * h) as usize], |i| i.pixels().map(|p| [p[0], p[1], p[2]]).collect())
    };
    let save = |k: &str, ch: u8, v: Vec<u8>| save_png(&dir.join(format!("{}_{k}.png", s.name)), w, h, ch, &v);
    save("base", 3, px(0, [255; 3]).concat())?;
    save("norm", 3, px(1, [128, 127, 255]).iter().flat_map(|p| [p[0], 255 - p[1], p[2]]).collect())?;
    let ao = |v: u8| (255.0 - s.occlusion * (255 - v) as f32).clamp(0.0, 255.0).round() as u8;
    save("orm", 3, px(2, [255; 3]).iter().zip(px(3, [255; 3])).flat_map(|(m, o)| [ao(o[0]), m[1], m[2]]).collect())?;
    save("height", 1, vec![128; (w * h) as usize])?;
    match &img[0] {
        Some(i) if s.cut => save("alpha", 1, i.pixels().map(|p| p[3]).collect())?,
        _ => {
            std::fs::remove_file(dir.join(format!("{}_alpha.png", s.name))).ok();
        }
    }
    match &img[4] {
        Some(i) => {
            let top = shine(i).1.max(1e-9);
            save("mask", 1, i.pixels().map(|p| (glowing(p).max_element() / top * 255.0).round() as u8).collect())?;
        }
        None => {
            std::fs::remove_file(dir.join(format!("{}_mask.png", s.name))).ok();
        }
    }
    Ok(format!("{w}×{h}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Baut eine .glb: Zahlenfelder und Bilder landen hintereinander im Datenblock
    #[derive(Default)]
    struct Glb {
        bin: Vec<u8>,
        views: Vec<Value>,
        fields: Vec<Value>,
        images: Vec<Value>,
    }
    impl Glb {
        fn view(&mut self, b: &[u8]) -> usize {
            self.views.push(json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": b.len()}));
            self.bin.extend(b);
            self.bin.resize(self.bin.len().next_multiple_of(4), 0);
            self.views.len() - 1
        }
        fn floats(&mut self, kind: &str, n: usize, v: &[f32]) -> usize {
            let view = self.view(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
            self.fields.push(json!({"bufferView": view, "componentType": 5126, "count": v.len() / n, "type": kind}));
            self.fields.len() - 1
        }
        fn bytes(&mut self, kind: &str, n: usize, v: &[u8]) -> usize {
            let view = self.view(v);
            self.fields.push(json!({"bufferView": view, "componentType": 5121, "count": v.len() / n, "type": kind}));
            self.fields.len() - 1
        }
        fn image(&mut self, px: [u8; 3]) {
            let mut b = std::io::Cursor::new(vec![]);
            image::RgbImage::from_pixel(20, 20, image::Rgb(px)).write_to(&mut b, image::ImageFormat::Png).unwrap();
            let view = self.view(&b.into_inner());
            self.images.push(json!({"bufferView": view, "mimeType": "image/png"}));
        }
        fn build(self, mut j: Value) -> Vec<u8> {
            j["asset"] = json!({"version": "2.0"});
            j["buffers"] = json!([{"byteLength": self.bin.len()}]);
            j["textures"] = (0..self.images.len()).map(|i| json!({"source": i})).collect();
            (j["bufferViews"], j["accessors"], j["images"]) =
                (self.views.into(), self.fields.into(), self.images.into());
            let mut j = serde_json::to_vec(&j).unwrap();
            j.resize(j.len().next_multiple_of(4), b' ');
            let mut b = b"glTF\x02\0\0\0".to_vec();
            b.extend((28 + j.len() as u32 + self.bin.len() as u32).to_le_bytes());
            for (k, d) in [(0x4E4F_534Au32, j), (0x004E_4942, self.bin)] {
                b.extend((d.len() as u32).to_le_bytes());
                b.extend(k.to_le_bytes());
                b.extend(d);
            }
            b
        }
    }
    fn opts() -> Opts {
        Opts { file: "test.glb".into(), name: None, scale: 1.0, turn: None, rigid: false, masks: false, split: false }
    }
    fn load(b: &[u8], o: &Opts) -> Result<Import> {
        convert(&Doc::parse(b, Path::new("."))?, "ding", o, None)
    }
    /// Quadrat in der xy-Ebene, schaut nach +z, Bild steht aufrecht
    const QUAD: [f32; 12] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0];
    const FRONT: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    const UV: [f32; 8] = [0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    fn quad(g: &mut Glb, tangent: bool) -> Value {
        let mut a = json!({"POSITION": g.floats("VEC3", 3, &QUAD), "NORMAL": g.floats("VEC3", 3, &FRONT), "TEXCOORD_0": g.floats("VEC2", 2, &UV)});
        if tangent {
            a["TANGENT"] = g.floats("VEC4", 4, &[1.0, 0.0, 0.0, 1.0].repeat(4)).into();
        }
        json!({"attributes": a, "indices": g.bytes("SCALAR", 1, &[0, 1, 2, 0, 2, 3]), "material": 0})
    }
    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 2e-3
    }

    #[test]
    fn directions_match_the_engine() {
        for (tangent, mirror) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut g = Glb::default();
            let p = quad(&mut g, tangent);
            let s: f32 = if mirror { -2.0 } else { 2.0 };
            let b = g.build(json!({"materials": [{}], "meshes": [{"primitives": [p]}], "nodes": [{"translation": [0, 1, 3], "children": [1]}, {"mesh": 0, "scale": [s, 2, 2]}], "scenes": [{"nodes": [0]}]}));
            let i = load(&b, &opts()).unwrap();
            let m = &i.mesh;
            for t in m.indices.chunks_exact(3) {
                let v = [0, 1, 2].map(|k| m.vertices[t[k] as usize]);
                let p = v.map(|v| Vec3::from(v.pos));
                // Vorderseite zeigt nach −z, Umlaufsinn und Normale sind sich einig
                assert!(near((p[1] - p[0]).cross(p[2] - p[0]).normalize(), Vec3::NEG_Z));
                assert!(p.iter().all(|p| (p.z + 3.0).abs() < 1e-5 && (1.0..=3.0).contains(&p.y)));
                for v in v {
                    let (n, t) = (unpack_normal(v.normal), unpack_normal(v.tangent & !1));
                    let b = n.cross(t) * if v.tangent & 1 == 1 { -1.0 } else { 1.0 };
                    assert!(near(n, Vec3::NEG_Z) && near(t, Vec3::X * -s.signum()), "{n} {t}");
                    // Zweite Richtung läuft mit dem Bild nach unten
                    assert!(near(b, Vec3::NEG_Y), "{b}, tangent {tangent}, mirrored {mirror}");
                }
            }
        }
    }
    #[test]
    fn materials_become_sets_and_toml() {
        let mut g = Glb::default();
        let p = quad(&mut g, false);
        for c in [[200, 100, 50], [128, 200, 230], [0, 60, 90], [100, 0, 0], [0, 255, 0]] {
            g.image(c);
        }
        let b = g.build(json!({"meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}], "materials": [{"name": "Green paint", "doubleSided": true, "alphaMode": "MASK",
            "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "baseColorFactor": [0.5, 1, 1, 1], "metallicRoughnessTexture": {"index": 2}, "roughnessFactor": 0.7, "metallicFactor": 0.25},
            "normalTexture": {"index": 1, "scale": 0.8}, "occlusionTexture": {"index": 3, "strength": 0.5},
            "emissiveTexture": {"index": 4}, "emissiveFactor": [1, 1, 1], "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 3}}}]}));
        let root = std::env::temp_dir().join(format!("skald-import-{}", std::process::id()));
        let game = root.join("games/probe");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("game.toml"), "").unwrap();
        std::fs::write(game.join("materials.toml"), "[alt]\nwear = 1").unwrap();
        std::fs::write(root.join("Mein Ding.glb"), b).unwrap();
        let o = Opts { file: root.join("Mein Ding.glb"), ..opts() };
        run(&root, "probe", &o).unwrap();
        run(&root, "probe", &o).unwrap();
        let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
        assert_eq!(t.keys().collect::<Vec<_>>(), ["alt", "mein_ding"], "a second import must not add anything twice");
        let d: skald_render::MaterialDesc = t["mein_ding"].clone().try_into().unwrap();
        assert_eq!(
            (d.a.set.as_str(), d.a.uv, d.a.tint, d.a.rough, d.a.metal, d.a.bump),
            ("mein_ding", true, [0.5, 1.0, 1.0], 0.7, 0.25, 0.8)
        );
        assert_eq!((d.two_sided, d.emissive, d.glow_mask), (true, [0.0, 3.0, 0.0], 1.0));
        let px = |k: &str| {
            let i = image::open(game.join(format!("textures/mein_ding_{k}.png"))).unwrap().into_rgb8();
            assert_eq!(i.dimensions(), (16, 16), "power of two");
            i.get_pixel(7, 9).0
        };
        assert_eq!(
            (px("base"), px("norm"), px("orm"), px("mask")),
            ([200, 100, 50], [128, 55, 230], [178, 60, 90], [255; 3])
        );
        skald_asset::cook_set(&game.join("textures"), "mein_ding").unwrap();
        let m = RawMesh::load(&game.join("models/mein_ding.skraw")).unwrap();
        assert_eq!((m.tri_material.len(), m.cook(&[]).unwrap().info.materials), (2, vec!["mein_ding".to_string()]));
        std::fs::remove_dir_all(root).ok();
    }
    #[test]
    fn strips_fans_colors_and_flat_normals() {
        for mode in [5, 6] {
            let mut g = Glb::default();
            let mut quad = QUAD;
            if mode == 5 {
                (6..9).for_each(|k| quad.swap(k, k + 3));
            }
            let pos = g.floats("VEC3", 3, &quad);
            let b = g.build(json!({"meshes": [{"primitives": [{"attributes": {"POSITION": pos}, "mode": mode}]}], "nodes": [{"mesh": 0}]}));
            let m = load(&b, &opts()).unwrap().mesh;
            assert_eq!(m.indices.len(), 6);
            assert!(m.vertices.iter().all(|v| near(unpack_normal(v.normal), Vec3::NEG_Z)));
        }
        let colors = |c: &[f32], masks: bool| {
            let mut g = Glb::default();
            let mut p = quad(&mut g, false);
            p["attributes"]["COLOR_0"] = g.floats("VEC4", 4, c).into();
            load(
                &g.build(json!({"materials": [{}], "meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}]})),
                &Opts { masks, ..opts() },
            )
            .unwrap()
        };
        let grey = colors(
            &[[1.0, 1.0, 1.0, 1.0], [0.5, 0.5, 0.5, 1.0], [1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]].concat(),
            false,
        );
        assert_eq!((grey.materials.len(), grey.mesh.vertices[1].color), (1, [128, 0, 128, 0]));
        let red = colors(&[[1.0, 0.0, 0.0, 1.0]; 4].concat(), false);
        assert!(red.materials.len() == 1 && red.materials[0].1.contains("tint = [1, 0, 0]"), "{}", red.materials[0].1);
        let mask = colors(&[[1.0, 0.0, 0.2, 0.4]; 4].concat(), true);
        assert_eq!((mask.materials.len(), mask.mesh.vertices[0].color), (1, [255, 0, 51, 102]));
        let many: Vec<Vec3> =
            (0..500).map(|k| Vec3::new(k as f32 / 500.0, (k % 7) as f32 / 7.0, (k % 3) as f32 / 3.0)).collect();
        let (c, w) = palette(&many);
        assert!(c.len() <= 16 && w.len() == 500 && w.iter().all(|k| *k < c.len()));
    }
    #[test]
    fn limb_names() {
        for (n, want) in [
            ("mixamorig:LeftUpLeg", Some("leg_l")),
            ("mixamorigLeftLeg", Some("shin_l")),
            ("LeftForeArm", Some("fore_l")),
            ("upperarm_r", Some("arm_r")),
            ("calf_l", Some("shin_l")),
            ("DEF-forearm.R", Some("fore_r")),
            ("J_Bip_L_UpperLeg", Some("leg_l")),
            ("Bip01 R Hand", Some("hand_r")),
            ("Head", Some("head")),
            ("mixamorig:RightToeBase", Some("toe_r")),
            ("LeftHandIndex1", None),
            ("upperarm_twist_01_l", None),
            ("HeadTop_End", None),
            ("arm", None),
            ("leg_front_l", None),
        ] {
            assert_eq!(limb(n), want, "{n}");
        }
    }
    #[test]
    fn humans_get_a_working_rig() {
        // T-Haltung ohne Hals und Schlüsselbeine, Figur schaut nach +z, links ist +x
        let j: [(&str, i32, [f32; 3]); 16] = [
            ("Hips", -1, [0.0, 1.0, 0.0]),
            ("Spine", 0, [0.0, 0.1, 0.0]),
            ("Chest", 1, [0.0, 0.2, 0.0]),
            ("Head", 2, [0.0, 0.3, 0.0]),
            ("LeftArm", 2, [0.2, 0.1, 0.0]),
            ("LeftForeArm", 4, [0.3, 0.0, 0.0]),
            ("LeftHand", 5, [0.25, 0.0, 0.0]),
            ("RightArm", 2, [-0.2, 0.1, 0.0]),
            ("RightForeArm", 7, [-0.3, 0.0, 0.0]),
            ("RightHand", 8, [-0.25, 0.0, 0.0]),
            ("LeftUpLeg", 0, [0.1, -0.05, 0.0]),
            ("LeftLeg", 10, [0.0, -0.45, 0.0]),
            ("LeftFoot", 11, [0.0, -0.4, 0.0]),
            ("RightUpLeg", 0, [-0.1, -0.05, 0.0]),
            ("RightLeg", 13, [0.0, -0.45, 0.0]),
            ("RightFoot", 14, [0.0, -0.4, 0.0]),
        ];
        let mut at = [Vec3::ZERO; 16];
        let mut nodes = vec![];
        for (i, (n, p, t)) in j.iter().enumerate() {
            at[i] = Vec3::from(*t) + if *p >= 0 { at[*p as usize] } else { Vec3::ZERO };
            let kids: Vec<usize> = (0..16).filter(|k| j[*k].1 == i as i32).collect();
            nodes.push(json!({"name": n, "translation": t, "children": kids}));
        }
        nodes.push(json!({"mesh": 0, "skin": 0, "translation": [9, 9, 9]}));
        let mut g = Glb::default();
        // Ein Dreieck je Gelenk, in Gelenklage gebaut, und eines auf dem Boden
        let (mut pos, mut jn, mut wt) = (vec![], vec![], vec![]);
        for (i, p) in at.iter().enumerate() {
            for d in [Vec3::ZERO, Vec3::X * 0.05, Vec3::Y * 0.05] {
                pos.extend((*p + d - if i == 12 { Vec3::Y * p.y } else { Vec3::ZERO }).to_array());
                jn.extend([i as u8, 0, 0, 0]);
                wt.extend([1.0f32, 0.0, 0.0, 0.0]);
            }
        }
        let a = json!({"POSITION": g.floats("VEC3", 3, &pos), "JOINTS_0": g.bytes("VEC4", 4, &jn), "WEIGHTS_0": g.floats("VEC4", 4, &wt)});
        let inv: Vec<f32> = at.iter().flat_map(|p| Mat4::from_translation(-*p).to_cols_array()).collect();
        let inv = g.floats("MAT4", 16, &inv);
        let b = g.build(json!({"scenes": [{"nodes": [0, 16]}], "nodes": nodes, "meshes": [{"primitives": [{"attributes": a}]}], "skins": [{"joints": (0..16).collect::<Vec<_>>(), "inverseBindMatrices": inv}]}));
        let i = load(&b, &opts()).unwrap();
        assert!(i.human);
        let rig = skald_core::anim::Rig::new(&i.mesh.bones).unwrap();
        let p = |n: &str| rig.bind[rig.bone(n).unwrap()];
        assert!(
            near(p("hand_l"), Vec3::new(-0.75, 1.4, 0.0)) && near(p("foot_r"), Vec3::new(0.1, 0.1, 0.0)),
            "{} {}",
            p("hand_l"),
            p("foot_r")
        );
        assert!(p("neck").y > p("chest").y && p("neck").y < p("head").y && p("clav_l").x < 0.0);
        // Ecken hängen am richtigen Knochen, auch nach dem Umsortieren
        for (k, v) in i.mesh.vertices.iter().enumerate().filter(|(k, _)| k / 3 != 12) {
            let s = i.mesh.skin[k];
            assert!(
                s.weights == [255, 0, 0, 0] && rig.bind[s.joints[0] as usize].distance(v.pos.into()) < 0.06,
                "vertex {k}"
            );
        }
        let s = load(&b, &Opts { rigid: true, ..opts() }).unwrap().mesh;
        assert!(s.bones.is_empty() && s.skin.is_empty() && s.vertices.len() == 48);
    }
}
