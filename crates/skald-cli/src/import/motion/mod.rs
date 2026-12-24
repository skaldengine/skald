//! Aufgenommene Bewegungen einlesen (BVH, glTF, FBX) und auf das gemeinsame Skelett übertragen: `motions/<name>.skmo`.
mod animal;
mod bones;
mod bvh;
mod creature;
mod fingers;
mod fit;
mod gltf;
mod graph;
mod guess;
mod names;
mod recipe;
mod round;
mod source;
mod stand;
mod steps;
mod take;
#[cfg(test)]
mod tests;
mod way;

use super::{Opts, curve};
use anyhow::{Context, Result, ensure};
pub use names::titles;
use recipe::SourceDesc;
use skald_asset::motion::{Library, Skeleton, THINGS, Take};
use skald_core::files::Workspace;
use skald_read::gltf::Doc;
use source::Source;
use std::{collections::BTreeSet, path::Path};
use take::{TakeDesc, build, speed};

/// Quelle, bereit zum Übertragen
struct Loaded {
    source: Source,
    fit: fit::Fit,
    /// Mit welcher Haltung verglichen wurde
    stand: String,
}
impl Loaded {
    fn open(base: &Path, d: &SourceDesc) -> Result<Self> {
        Self::of(read(&base.join(&d.file), d.clip.as_deref())?, base, d)
    }
    /// `base`: Ordner, von dem aus `ref_file` zählt
    fn of(source: Source, base: &Path, d: &SourceDesc) -> Result<Self> {
        let b = bones::find(&source, &d.bones)?;
        let (pose, stand) = match (&d.ref_file, d.stand) {
            (Some(f), t) => {
                let r = read(&base.join(f), None)?;
                let r = r.like(&source, b.iter().flatten().copied()).with_context(|| f.display().to_string())?;
                match t {
                    Some(t) => (still(&r, t), format!("{} at {t} s", f.display())),
                    None => stand::find(&r, &b)?,
                }
            }
            (None, Some(t)) => (still(&source, t), format!("frame at {t} s")),
            _ => stand::find(&source, &b)?,
        };
        let mut fit = fit::Fit::new(&source, b, &pose, d.exact)?;
        let unknown = d.things.keys().find(|k| !THINGS.contains(&k.as_str()));
        ensure!(unknown.is_none(), "things: '{}' is unknown. Allowed: {}", unknown.unwrap(), THINGS.join(", "));
        fit.carry(&source, THINGS.map(|n| d.things.get(n).map(String::as_str)))?;
        Ok(Self { fit, source, stand })
    }
}
fn still(s: &Source, t: f32) -> Vec<source::Place> {
    let mut v = vec![];
    s.at(t, &mut v);
    v
}
fn is(p: &Path, end: &str) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case(end))
}
fn readable(p: &Path) -> bool {
    skald_read::MODELS.iter().chain(&skald_read::MOTIONS).any(|e| is(p, e))
}
fn read(p: &Path, clip: Option<&str>) -> Result<Source> {
    let name = || p.display().to_string();
    if is(p, "bvh") {
        let b = skald_read::load(p)?;
        return bvh::parse(&String::from_utf8_lossy(&b)).with_context(name);
    }
    ensure!(readable(p), "{}: motions come from {}, .bvh or .vrma", p.display(), skald_read::endings());
    let d = skald_read::open(p)?;
    let all = curve::names(&d);
    ensure!(!all.is_empty(), "{} contains no animations", p.display());
    let i = match clip {
        Some(c) => all.iter().position(|n| n == c).with_context(|| format!("'{c}' is missing. Available: {all:?}"))?,
        None => 0,
    };
    gltf::read(&d, i).with_context(name)
}
/// Ist die Datei eine Bewegung und kein Modell?
pub fn is_motion(o: &Opts) -> bool {
    o.motions || is(&o.file, "bvh") || is(&o.file, "vrma") || is(&o.file, "toml")
}
pub fn run(root: &Workspace, dir: &Path, name: &str, o: &Opts) -> Result<()> {
    if is(&o.file, "toml") {
        return recipe::run(root, dir, &o.file);
    }
    let doc = if is(&o.file, "bvh") { None } else { Some(super::open(o)?) };
    doc.iter().for_each(tell);
    bring(dir, name, o, doc.as_ref())
}
/// Fehlende Bilder kümmern hier niemanden, ausgelassene Animationen schon
pub fn tell(doc: &Doc) {
    doc.notes.iter().filter(|n| n.starts_with("Animation")).for_each(|n| println!("  Note: {n}"));
}
/// Bibliothek, in die Bewegungen von `skel` kommen, mit ihrem Namen. Jede gilt für ein Skelett: Gehört die gewünschte
/// einem anderen, bleibt sie, und es gibt eine zweite. `name`: Name dieses Imports
fn shelf(dir: &Path, library: &str, name: &str, skel: &Skeleton) -> Result<(String, Library)> {
    let open = |n: &str| -> Result<Option<Library>> {
        let file = dir.join("motions").join(format!("{n}.skmo"));
        if file.exists() { Library::load(&file).map(Some) } else { Ok(None) }
    };
    let new = || Library::new(skel.clone());
    let fits = |l: &Library| l.skeleton.names == skel.names;
    let own = match open(library)? {
        None => return Ok((library.into(), new())),
        Some(l) if fits(&l) => return Ok((library.into(), l)),
        // So heißt nur, was aus derselben Datei kam, und deren Skelett ist jetzt ein anderes
        Some(_) if library == name => library.to_string(),
        Some(_) => format!("{library}_{name}"),
    };
    if own == library {
        println!("  Note: motions/{own}.skmo was for another skeleton and starts anew");
    } else {
        println!("  Note: motions/{library}.skmo is for another skeleton, these motions go to motions/{own}.skmo");
    }
    let old = open(&own)?.filter(fits);
    Ok((own, old.unwrap_or_else(new)))
}
/// Die Animationen eines Tiers mit seinem eigenen Skelett, auch wenn seine Knochen wie die eines Menschen heißen
pub fn bring_animal(dir: &Path, name: &str, o: &Opts, doc: &Doc) -> Result<()> {
    let library = o.library.as_deref().unwrap_or(name);
    ensure!(crate::names::name_ok(library), "'{library}' cannot be used as a name for a library");
    creature::run(dir, library, doc, name, o.credit.as_deref().unwrap_or_default())
}
/// Alle Animationen einer Datei in eine Bibliothek. `doc`: die Datei, außer bei BVH
pub fn bring(dir: &Path, name: &str, o: &Opts, doc: Option<&Doc>) -> Result<()> {
    let bones = o.own_bones()?;
    let library = o.library.clone().unwrap_or(name.into());
    ensure!(crate::names::name_ok(&library), "'{library}' cannot be used as a name for a library");
    let mut to: Option<(String, Library)> = None;
    let mut before = BTreeSet::new();
    let own = doc.map_or(vec![name.to_string()], |d| names::titles(&curve::names(d), name));
    ensure!(!own.is_empty(), "{} contains no animations", o.file.display());
    let credit = o.credit.clone().unwrap_or_default();
    let d = SourceDesc { file: o.file.clone(), bones, credit: credit.clone(), ..Default::default() };
    let mut told = false;
    for (i, own) in own.iter().enumerate() {
        let t = TakeDesc { looped: o.round, range: o.range, guess: true, ..TakeDesc::named(own) };
        let source = doc.map_or_else(|| read(&o.file, None), |f| gltf::read(f, i));
        if let (Ok(s), Some(f)) = (&source, doc)
            && d.bones.is_empty()
            && !creature::human(s)
        {
            // Kein Mensch: das Skelett der Datei gilt, wie es ist
            return creature::run(dir, &library, f, name, &credit);
        }
        let l = match source.and_then(|s| Loaded::of(s, Path::new(""), &d)) {
            Ok(l) => l,
            Err(e) if doc.is_some_and(|d| d.list("animations").len() > 1) => {
                println!("  Note: '{own}' was left out: {e:#}");
                continue;
            }
            Err(e) => return Err(e),
        };
        if !std::mem::replace(&mut told, true) {
            println!("  Compared with the {}, size × {:.3}", l.stand, l.fit.size);
        }
        let raw = match build(&l.source, &l.fit, &t, &credit) {
            Ok(r) => r,
            Err(e) if doc.is_some_and(|d| d.list("animations").len() > 1) => {
                println!("  Note: '{own}' was left out: {e:#}");
                continue;
            }
            Err(e) => return Err(e),
        };
        let v = speed(&raw);
        let t = Take::pack(&raw, &l.fit.skel, 0.0005)?;
        report(&t, v);
        if to.is_none() {
            let found = shelf(dir, &library, name, &Skeleton::human())?;
            before = found.1.takes.keys().cloned().collect();
            to = Some(found);
        }
        if let Some((_, lib)) = &mut to {
            lib.add(t);
        }
    }
    let (library, lib) = to.context("no motion could be read")?;
    save(dir, &library, &lib)?;
    graph::write(dir, &library, &lib, &before)
}
fn report(t: &Take, speed: f32) {
    let w = t.travel(0.0, t.len());
    println!(
        "  {:<24} {:>6.2} s{} {:>5.2} m/s {:>5.0}° {:>7.1} kB",
        t.name,
        t.len(),
        if t.looped { " loop" } else { "     " },
        speed,
        w.yaw.to_degrees(),
        t.bytes() as f32 / 1000.0
    );
}
fn save(dir: &Path, name: &str, lib: &Library) -> Result<()> {
    let d = dir.join("motions");
    std::fs::create_dir_all(&d)?;
    lib.save(&d.join(format!("{name}.skmo")))?;
    let (bytes, secs) = lib.takes.values().fold((0, 0.0), |a, t| (a.0 + t.bytes(), a.1 + t.len()));
    println!(
        "Done: motions/{name}.skmo, {} motions, {secs:.0} s, {:.2} MB in memory. Use them as motion = \"{name}/<motion>\" \
         in anims/*.toml or moves/*.toml",
        lib.takes.len(),
        bytes as f32 / 1e6
    );
    Ok(())
}
