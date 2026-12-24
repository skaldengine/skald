//! `skald break`: sagen, wie ein Modell brechen würde, bevor es ein Spiel tut, und den Eintrag dafür schreiben.
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde_json::{Map, Value, json};
use skald_asset::{
    RawMesh,
    shatter::{BreakDesc, Guess, Shards},
};
use skald_core::{
    assets::Assets,
    files::Workspace,
    world::{Verdict, judge},
};
use std::path::Path;

#[derive(clap::Args)]
pub struct Opts {
    /// Name of the model, as in `model` of a scene
    model: Option<String>,
    /// Write the entry into breakables.toml of the game, if the model has none
    #[arg(long)]
    write: bool,
    /// Try another number of pieces
    #[arg(long)]
    pieces: Option<usize>,
}
/// Fällt weniger als das, hat eine Stütze nichts Wichtiges getragen
const MUCH: f32 = 0.1;
/// Ab dieser Länge will ein Modell seine Last kennen, m
const LARGE: f32 = 2.5;

pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    let a = Assets::open(root, game)?;
    let known = a.breakables()?;
    let Some(name) = &o.model else {
        let row = |(n, d): (String, BreakDesc)| {
            (n, json!({ "kind": d.kind, "pieces": d.pieces, "parts": d.parts, "building": d.building }))
        };
        return Ok(Value::Object(known.into_iter().map(row).collect()));
    };
    ensure!(a.cook.has_mesh(name), "there is no model '{name}' in models/. 'skald import FILE' brings one in");
    let raw = RawMesh::load(&a.cook.mesh_files(name).0).with_context(|| format!("model '{name}'"))?;
    ensure!(raw.bones.is_empty(), "'{name}' has a skeleton. Only rigid models break, a character falls instead");
    let g = raw.guess();
    let own = known.get(name);
    let mut d = own.unwrap_or(&g.desc).clone();
    d.pieces = o.pieces.unwrap_or(d.pieces);
    d.check(name)?;
    let (_, s) = raw.shatter(&d).with_context(|| format!("model '{name}'"))?;
    let v = judge(&s);
    let mut out = report(&g, &d, &s, &v);
    out.insert("model".into(), json!(name));
    match own {
        Some(_) if o.write => anyhow::bail!("'{name}' already has an entry in breakables.toml, change it there"),
        Some(_) => out.insert("entry".into(), json!("in breakables.toml")),
        None => {
            let text = d.to_toml(name)?;
            if o.write {
                append(&root.game(game).join("breakables.toml"), &text)?;
            }
            out.insert("written".into(), json!(o.write));
            out.insert("entry".into(), json!(text))
        }
    };
    Ok(Value::Object(out))
}
fn append(file: &Path, text: &str) -> Result<()> {
    let old = if file.exists() { std::fs::read_to_string(file)? } else { String::new() };
    let old = old.trim_end();
    let new = if old.is_empty() { text.to_string() } else { format!("{old}\n\n{text}") };
    std::fs::write(file, new).with_context(|| format!("{} cannot be written", file.display()))
}
/// Zwei Stellen genügen zum Lesen
fn short(x: f32) -> f64 {
    (x as f64 * 100.0).round() / 100.0
}
fn spot(p: Vec3) -> [f64; 3] {
    p.to_array().map(short)
}
fn report(g: &Guess, d: &BreakDesc, s: &Shards, v: &Verdict) -> Map<String, Value> {
    let mut kg: Map<String, Value> = Map::new();
    for k in 0..s.pieces.len() {
        let kind = json!(s.grade(k).kind);
        let e = kg.entry(kind.as_str().unwrap_or_default()).or_insert(json!(0.0));
        *e = json!(e.as_f64().unwrap_or(0.0) + s.weight(k) as f64);
    }
    kg.values_mut().for_each(|v| *v = json!(v.as_f64().unwrap_or(0.0).round()));
    let hangs: Vec<_> = v.hangs.iter().take(8).map(|k| spot(s.pieces[*k].mid)).collect();
    let weak: Vec<_> = v.weak.iter().map(|w| json!({ "at": spot(w.0), "load": short(w.1) })).collect();
    let prop = |p: &skald_core::world::Prop| json!({ "at": spot(p.at), "kg": p.kg.round(), "falls": short(p.falls) });
    let out = json!({
        "size": spot(g.size),
        "parts": g.parts,
        "materials": g.materials.iter().map(|m| (m.0.clone(), json!(m.2))).collect::<Map<_, _>>(),
        "pieces": s.pieces.len(),
        "bonds": s.bonds.len(),
        "kg": kg,
        "hang_in_the_air": { "count": v.hangs.len(), "at": hangs },
        "most_loaded": weak,
        "supports": v.props.iter().map(prop).collect::<Vec<_>>(),
        "units": "metres and kg in the axes of the model. load: 1 = all that the material holds. \
                  falls: share of the rest that comes down when this support is gone",
        "notes": notes(g, d, v),
    });
    match out {
        Value::Object(o) => o,
        _ => Map::new(),
    }
}
/// Was die Zahlen bedeuten und was man dagegen tut
fn notes(g: &Guess, d: &BreakDesc, v: &Verdict) -> Vec<String> {
    let mut out = vec![];
    let mut say = |on: bool, text: String| {
        if on {
            out.push(text);
        }
    };
    let n = v.hangs.len();
    say(
        n > 0 && v.props.is_empty(),
        "nothing of it stands on the ground: put its lowest point at y = 0 in the model, or raise 'anchor'".into(),
    );
    say(
        n > 0 && !v.props.is_empty(),
        format!("{n} pieces touch nothing that stands and drop at the first blow: raise 'gap', or let the parts touch"),
    );
    say(
        g.open > 0 && d.sheet == 0.0,
        format!("{} of {} parts have holes in their surface and get odd broken faces: close them", g.open, g.parts),
    );
    say(
        d.parts && g.parts > d.pieces,
        format!("{} parts, but only {} pieces: small parts stick to large ones, raise 'pieces'", g.parts, d.pieces),
    );
    say(
        g.size.max_element() > LARGE && !d.building,
        "it is large: with building = true it knows its load and comes down when it loses a support".into(),
    );
    let mute = |m: &&(String, f32, Option<_>)| m.2.is_none() && !d.of.contains_key(&m.0);
    let mute: Vec<&str> = g.materials.iter().filter(mute).map(|m| &m.0[..]).collect();
    say(
        d.parts && !mute.is_empty(),
        format!("no kind could be guessed for {}: they count as the whole does, 'of' says otherwise", mute.join(", ")),
    );
    if d.building {
        let load = v.weak.first().map_or(0.0, |w| w.1);
        say(
            load > 1.0,
            format!(
                "it carries {load:.1} times what its material holds and stands only because of 'margin': a thicker \
                 support or a higher 'strength' makes it break more believably"
            ),
        );
        let most = v.props.iter().map(|p| p.falls).fold(0.0, f32::max);
        say(
            !v.props.is_empty() && most < MUCH,
            "it stands on without any one of its supports: a lower 'margin' or 'strength' lets it come down".into(),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_entry_goes_to_the_end_and_nothing_else_changes() {
        let f = std::env::temp_dir().join(format!("skald_break_{}.toml", std::process::id()));
        std::fs::write(&f, "# mine\n[jar]\nkind = \"clay\"\n\n\n").unwrap();
        append(&f, "[hut]\nkind = \"wood\"\n").unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        std::fs::remove_file(&f).unwrap();
        assert_eq!(t, "# mine\n[jar]\nkind = \"clay\"\n\n[hut]\nkind = \"wood\"\n");
    }
}
