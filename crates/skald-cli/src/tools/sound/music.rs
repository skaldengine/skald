//! Musik: eine Datei je Spur und `music/<name>.toml`, die sagt, wann welche klingt.
use super::{New, rules, write};
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use skald_sound::clip::KINDS;
use skald_tones::song::{Piece, Style};
use std::path::{Path, PathBuf};

pub fn write(dir: &Path, n: &New, s: &'static Style) -> Result<Value> {
    let name = n.name.as_str();
    let f = dir.join("music").join(format!("{name}.toml"));
    ensure!(
        !f.exists() || rules::ours(&f),
        "{} was not written by this command or is yours by now, choose another name",
        f.display()
    );
    let old = tracks(dir, &f, name)?;
    let p = s.make(&n.want())?;
    let all: Vec<_> = p.parts.iter().flat_map(|p| &p.tracks).chain(&p.stings).collect();
    if old.is_empty() {
        let own = |t: &str| files(dir, &format!("{name}_{t}")).into_iter().next();
        if let Some(x) = all.iter().find_map(|t| own(&t.name)) {
            anyhow::bail!("{} already exists and is not part of a piece '{name}', choose another name", x.display());
        }
    }
    skald_edit::write(&f, &(rules::head(&n.again(name, s.name)) + &table(name, &p)))?;
    let new = all
        .par_iter()
        .map(|t| write::save(dir, &format!("{name}_{}", t.name), &t.clip, n.wav))
        .collect::<Result<Vec<_>>>()?;
    write::clear(old, &new)?;
    let bar = p.beats as f32 * 60.0 / p.bpm;
    let parts = p.parts.iter().map(|x| {
        let secs = (x.bars as f64 * bar as f64 * 10.0).round() / 10.0;
        (x.name.to_string(), json!({ "bars": x.bars, "seconds": secs, "tracks": x.tracks.len() }))
    });
    Ok(json!({
        "music": name, "like": s.name, "about": s.about, "bpm": p.bpm, "beats": p.beats,
        "parts": parts.collect::<serde_json::Map<_, _>>(), "table": f, "files": new,
        "next": format!(
            "music:play(\"{name}\") starts it, music:intensity(0.7) brings in more tracks, music:part(\"fight\") begins \
             the fight, music:sting(\"win\") ends it"
        ),
    }))
}
/// Datei mit diesem Namen, gleich welches Format
fn files(dir: &Path, name: &str) -> Vec<PathBuf> {
    KINDS.iter().map(|k| dir.join("sounds").join(format!("{name}.{k}"))).filter(|p| p.exists()).collect()
}
/// Dateien, die das alte Stück gleichen Namens benutzt hat
fn tracks(dir: &Path, f: &Path, name: &str) -> Result<Vec<PathBuf>> {
    let Ok(text) = std::fs::read_to_string(f) else { return Ok(vec![]) };
    let t: toml::Table = text.parse().with_context(|| format!("{} cannot be read, fix it first", f.display()))?;
    let mut named = vec![];
    collect(&toml::Value::Table(t), &mut named);
    let own = format!("{name}_");
    Ok(named.iter().filter(|n| n.starts_with(&own)).flat_map(|n| files(dir, n)).collect())
}
/// Alles, was irgendwo unter `sound` steht
fn collect(v: &toml::Value, out: &mut Vec<String>) {
    match v {
        toml::Value::Table(t) => t.iter().for_each(|(k, v)| match v {
            toml::Value::String(s) if k == "sound" => out.push(s.clone()),
            v => collect(v, out),
        }),
        toml::Value::Array(a) => a.iter().for_each(|v| collect(v, out)),
        _ => {}
    }
}
fn table(name: &str, p: &Piece) -> String {
    let db = |x: f32| (x * 10.0).round() / 10.0;
    let mut t = format!("bpm = {}\nbeats = {}\nvolume = {}\nstart = \"calm\"\n", p.bpm, p.beats, db(p.volume));
    for part in &p.parts {
        t += &format!("\n[part.{}]\nbars = {}\n", part.name, part.bars);
        for x in &part.tracks {
            t += &format!("[[part.{}.track]]\nsound = \"{name}_{}\"\nvolume = {}\n", part.name, x.name, db(x.volume));
            if let Some([a, b]) = x.rise {
                t += &format!("rise = [{a:.2}, {b:.2}]\n");
            }
        }
    }
    for x in &p.stings {
        t += &format!("\n[sting.{}]\nsound = \"{name}_{}\"\nat = \"beat\"\n", x.name, x.name);
    }
    t
}
