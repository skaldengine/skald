//! Aufgenommene Bewegungen einlesen (BVH, glTF) und auf das gemeinsame Skelett übertragen: `motions/<name>.skmo`.
mod bones;
mod bvh;
mod creature;
mod fit;
mod gltf;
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
use std::path::Path;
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
        let source = read(&base.join(&d.file), d.clip.as_deref())?;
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
fn read(p: &Path, clip: Option<&str>) -> Result<Source> {
    let name = || p.display().to_string();
    if is(p, "bvh") {
        let b = std::fs::read(p).with_context(name)?;
        return bvh::parse(&String::from_utf8_lossy(&b)).with_context(name);
    }
    ensure!(is(p, "glb") || is(p, "gltf"), "{}: motions come from .bvh, .glb or .gltf", p.display());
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
    o.motions || is(&o.file, "bvh") || is(&o.file, "toml")
}
pub fn run(root: &Workspace, dir: &Path, name: &str, o: &Opts) -> Result<()> {
    if is(&o.file, "toml") {
        return recipe::run(root, dir, &o.file);
    }
    let bones: std::collections::BTreeMap<String, String> = match &o.bones {
        Some(f) => toml::from_str(&std::fs::read_to_string(f).with_context(|| f.display().to_string())?)?,
        None => Default::default(),
    };
    let library = o.library.clone().unwrap_or(name.into());
    ensure!(crate::names::name_ok(&library), "'{library}' cannot be used as a name for a library");
    let file = dir.join("motions").join(format!("{library}.skmo"));
    let mut lib = if file.exists() { Library::load(&file)? } else { Library::new(Skeleton::human()) };
    let clips: Vec<Option<String>> =
        if is(&o.file, "bvh") { vec![None] } else { gltf::names(&Doc::open(&o.file)?).into_iter().map(Some).collect() };
    ensure!(!clips.is_empty(), "{} contains no animations", o.file.display());
    let credit = o.credit.clone().unwrap_or_default();
    for (i, clip) in clips.iter().enumerate() {
        let d = SourceDesc {
            file: o.file.clone(),
            clip: clip.clone(),
            bones: bones.clone(),
            credit: credit.clone(),
            ..Default::default()
        };
        let own = clip.as_deref().map(super::slug).filter(|n| !n.is_empty()).unwrap_or(name.into());
        let t = TakeDesc { looped: o.round, range: o.range, ..TakeDesc::named(&own) };
        let l = match Loaded::open(Path::new(""), &d) {
            Ok(l) => l,
            // Kein Mensch: das Skelett der Datei gilt, wie es ist
            Err(_) if d.bones.is_empty() && clip.is_some() && !creature::human(&o.file)? => {
                return creature::run(dir, &library, &o.file, &credit);
            }
            Err(e) => return Err(e),
        };
        if i == 0 {
            println!("  Compared with the {}, size × {:.3}", l.stand, l.fit.size);
        }
        let raw = match build(&l.source, &l.fit, &t, &credit) {
            Ok(r) => r,
            Err(e) if clips.len() > 1 => {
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
    save(dir, &library, &lib)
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
