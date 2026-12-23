//! Aufgenommene Bewegungen einlesen (BVH, glTF) und auf das gemeinsame Skelett übertragen: `motions/<name>.skmo`.
mod bones;
mod bvh;
mod creature;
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

use super::Opts;
use anyhow::{Context, Result, bail, ensure};
use recipe::SourceDesc;
use skald_asset::motion::{Library, Skeleton, Take};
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
        Ok(Self { fit: fit::Fit::new(&source, b, &pose)?, source, stand })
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
    ["bvh", "glb", "gltf", "vrm", "vrma"].iter().any(|e| is(p, e))
}
fn read(p: &Path, clip: Option<&str>) -> Result<Source> {
    let name = || p.display().to_string();
    if is(p, "bvh") {
        let b = std::fs::read(p).with_context(name)?;
        return bvh::parse(&String::from_utf8_lossy(&b)).with_context(name);
    }
    ensure!(readable(p), "{}: motions come from .bvh, .glb, .gltf or .vrma", p.display());
    let d = Doc::open(p)?;
    let all = gltf::names(&d);
    ensure!(!all.is_empty(), "{} contains no animations", p.display());
    let i = match clip {
        Some(c) => all.iter().position(|n| n == c).with_context(|| format!("'{c}' is missing. Available: {all:?}"))?,
        None => 0,
    };
    gltf::read(&d, i).with_context(name)
}
/// Ist die Datei eine Bewegung und kein Modell?
pub fn is_motion(o: &Opts) -> bool {
    o.motions || o.file.is_dir() || is(&o.file, "bvh") || is(&o.file, "vrma") || is(&o.file, "toml")
}
pub fn run(root: &Workspace, dir: &Path, name: &str, o: &Opts) -> Result<()> {
    if is(&o.file, "toml") {
        return recipe::run(root, dir, &o.file);
    }
    if o.file.is_dir() {
        return folder(dir, name, o);
    }
    let doc = if is(&o.file, "bvh") { None } else { Some(super::open(o)?) };
    bring(dir, name, o, doc.as_ref())
}
/// Alle Animationen einer Datei in eine Bibliothek. `doc`: die Datei, außer bei BVH
pub fn bring(dir: &Path, name: &str, o: &Opts, doc: Option<&Doc>) -> Result<()> {
    let bones = o.own_bones()?;
    let library = o.library.clone().unwrap_or(name.into());
    ensure!(crate::names::name_ok(&library), "'{library}' cannot be used as a name for a library");
    let file = dir.join("motions").join(format!("{library}.skmo"));
    let human = Skeleton::human();
    let old = if file.exists() { Some(Library::load(&file)?) } else { None };
    // Eine Bibliothek gilt für ein Skelett. Die eines Tiers geht mit Menschen nicht weiter
    let mut lib = old.filter(|l| l.skeleton.names == human.names).unwrap_or_else(|| Library::new(human));
    let before: BTreeSet<String> = lib.takes.keys().cloned().collect();
    let own = doc.map_or(vec![name.to_string()], |d| names::titles(&gltf::names(d), name));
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
        lib.add(t);
    }
    if lib.takes.is_empty() {
        bail!("no motion could be read");
    }
    save(dir, &library, &lib)?;
    graph::write(dir, &library, &lib, &before)
}
/// Alle Bewegungen eines Ordners in eine Bibliothek, wie man sie einzeln aus dem Netz lädt
fn folder(dir: &Path, name: &str, o: &Opts) -> Result<()> {
    let all = std::fs::read_dir(&o.file).with_context(|| o.file.display().to_string())?;
    let mut files: Vec<_> = all.filter_map(|f| Some(f.ok()?.path())).filter(|p| p.is_file() && readable(p)).collect();
    files.sort();
    ensure!(!files.is_empty(), "{} contains no file with motions", o.file.display());
    let library = Some(o.library.clone().unwrap_or(name.into()));
    let mut good = 0;
    for file in files {
        println!("{}", file.display());
        let own = super::slug(&file.file_stem().unwrap_or_default().to_string_lossy());
        let one = Opts { file, library: library.clone(), ..o.clone() };
        let doc = if is(&one.file, "bvh") { Ok(None) } else { super::open(&one).map(Some) };
        match doc.and_then(|d| bring(dir, &own, &one, d.as_ref())) {
            Ok(()) => good += 1,
            Err(e) => println!("  Note: left out: {e:#}"),
        }
    }
    ensure!(good > 0, "no motion could be read");
    Ok(())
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
