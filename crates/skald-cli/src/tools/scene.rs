//! `skald scene`: Szenen als Text bearbeiten, Ding für Ding. Kommentare, Reihenfolge und Schreibweise bleiben.
use crate::commands::parse;
use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};
use skald_core::assets::Assets;
use skald_core::files::Workspace;
use skald_edit::{Item, LONG, Project, ThingId, ThingKind};

/// Kommandozeile und MCP lesen dieselbe Beschreibung.
#[derive(Subcommand, Deserialize, Debug)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Cmd {
    /// List the things of a scene with file and line, or its files if nothing is named
    List {
        /// Name, file.toml:line, tag:, model:, kind:, group:, file:, prefab: with a value, or * for all
        thing: Option<String>,
        /// At most this many
        #[arg(long, default_value_t = 100)]
        #[serde(default = "hundred")]
        limit: usize,
    },
    /// Show the values of a thing as they are written, or with a key the value that counts
    Get {
        thing: String,
        /// For example pos, light.power, path.0
        key: Option<String>,
    },
    /// Change a value of one or more things. A default disappears from the text
    Set {
        thing: String,
        key: String,
        /// 0.5, true, 1;2;3, {"power": 3} or null to remove the key
        #[arg(allow_hyphen_values = true)]
        #[serde(deserialize_with = "any")]
        value: String,
    },
    /// Add a thing
    Add {
        /// entity, place, prefab, scatter, light, water, mist or zone
        kind: String,
        /// The table as JSON: {"model": "rock", "pos": [0, 0, 0]}
        #[arg(default_value = "{}")]
        #[serde(deserialize_with = "any", default = "empty")]
        values: String,
        /// File in the folder of the scene, created if it is missing. Without: the main file
        #[arg(long)]
        file: Option<String>,
        /// Behind this thing instead of at the end
        #[arg(long)]
        after: Option<String>,
        /// Rows of a [[place]]: "x y z yaw pitch roll scale", separated by commas or line breaks
        #[arg(long)]
        rows: Option<String>,
    },
    /// Move things to another file, another position or another group
    Move {
        thing: String,
        /// File in the folder of the scene, created if it is missing
        #[arg(long)]
        file: Option<String>,
        #[arg(long)]
        after: Option<String>,
        /// Folder in the scene tree: camp/east
        #[arg(long)]
        group: Option<String>,
    },
    /// Delete things or single rows of a [[place]]
    Delete { thing: String },
    /// Put copies behind the originals
    Copy { thing: String },
    /// Turn things into prefabs/<name>.toml and put an instance in their place
    Prefab { thing: String, name: String },
    /// Replace an instance of a prefab by its things
    Unpack { thing: String },
    /// Divide long files by section, tag and kind, and turn equal things into rows of a [[place]]
    Split {
        /// Longest file in lines, rows not counted
        #[arg(long, default_value_t = LONG)]
        #[serde(default = "long")]
        max: usize,
    },
    /// Write all files of the scene in the usual form: no defaults, fixed order of keys
    Format,
}
fn empty() -> String {
    "{}".into()
}
fn hundred() -> usize {
    100
}
fn long() -> usize {
    LONG
}
/// Über MCP kommt auch eine Zahl oder Tabelle statt Text
fn any<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(v.as_str().map_or_else(|| v.to_string(), String::from))
}

#[derive(clap::Args)]
pub struct Opts {
    /// Scene, default is the start scene of the game
    #[arg(long, global = true)]
    scene: Option<String>,
    /// Only say what would change
    #[arg(long, global = true)]
    dry: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

pub fn run(root: &Workspace, game: &str, o: Opts) -> Result<Value> {
    act(root, game, o.scene, o.dry, o.cmd)
}
/// Aufruf über MCP: `{"do": "set", "thing": "lamp", …}`
pub fn call(root: &Workspace, game: &str, mut args: Map<String, Value>) -> Result<Value> {
    let scene = args.remove("scene").and_then(|s| s.as_str().map(String::from));
    let dry = args.remove("dry").is_some_and(|d| d == true);
    act(root, game, scene, dry, serde_json::from_value(args.into())?)
}
fn act(root: &Workspace, game: &str, scene: Option<String>, dry: bool, c: Cmd) -> Result<Value> {
    let a = Assets::open(root, game)?;
    let scene = scene.unwrap_or_else(|| a.info.start.clone());
    let mut p = Project::new(&a.game);
    p.open_scene(&scene)?;
    let mut answer = work(&mut p, &scene, c)?;
    let changed = p.unsaved_files();
    if changed.is_empty() {
        return Ok(answer);
    }
    // Nichts speichern, was die Engine danach nicht mehr lesen kann
    p.publish(&a);
    skald_core::scene::SceneDesc::load(&a, &scene).context("not saved")?;
    let s = if dry { changed } else { p.save()?.files };
    answer[if dry { "would_change" } else { "saved" }] = json!(s);
    Ok(answer)
}
fn work(p: &mut Project, scene: &str, c: Cmd) -> Result<Value> {
    let ids = |v: &[Item]| -> Result<Vec<ThingId>> {
        ensure!(v.iter().all(|i| i.row.is_none()), "this works with whole things, not with rows of a [[place]]");
        Ok(v.iter().map(|i| i.thing).collect())
    };
    Ok(match c {
        Cmd::List { thing: None, .. } => files(p, scene),
        Cmd::List { thing: Some(t), limit } => {
            let all = p.address(scene, &t)?;
            let list: Vec<Value> = all.iter().take(limit).map(|i| brief(p, *i)).collect();
            json!({"count": all.len(), "things": list})
        }
        Cmd::Get { thing, key } => {
            let all = p.address(scene, &thing)?;
            let one = |i: &Item| match &key {
                Some(k) => {
                    let mut b = brief(p, *i);
                    b["key"] = json!(k);
                    b["value"] = p.value(*i, k).unwrap_or_default();
                    b["written"] = json!(p.get(*i, k).is_some());
                    b
                }
                None => whole(p, *i),
            };
            json!({"things": all.iter().take(100).map(one).collect::<Vec<_>>()})
        }
        Cmd::Set { thing, key, value } => {
            let all = p.address(scene, &thing)?;
            p.set_all(&all, &key, parse(&value))?;
            json!({"changed": all.len(), "things": all.iter().take(20).map(|i| brief(p, *i)).collect::<Vec<_>>()})
        }
        Cmd::Add { kind, values, file, after, rows } => {
            let k = ThingKind::from_key(&kind).with_context(|| {
                format!("'{kind}' does not exist. Available: {}", ThingKind::ALL.map(|k| k.key()).join(", "))
            })?;
            let v: Value = serde_json::from_str(&values).with_context(|| format!("'{values}' is not JSON"))?;
            let file = part(p, scene, file)?;
            let after = after.map(|t| single(p, scene, &t)).transpose()?;
            let file = after.and_then(|a| Some(p.info(a.thing)?.file)).unwrap_or(file);
            let id = p.add(&file, k, v, after.map(|a| a.thing))?;
            if let Some(r) = rows {
                let word = |w: &str| w.parse::<f64>().map_or_else(|_| json!(w), |n| json!(n));
                let lines = r.split([',', '\n']).map(str::trim).filter(|l| !l.is_empty());
                let all: Vec<Vec<Value>> = lines.map(|l| l.split_whitespace().map(word).collect()).collect();
                p.add_rows(id, None, &all)?;
            }
            brief(p, id.into())
        }
        Cmd::Move { thing, file, after, group } => {
            ensure!(file.is_some() || after.is_some() || group.is_some(), "say where to: --file, --after or --group");
            let all = ids(&p.address(scene, &thing)?)?;
            let after = after.map(|t| single(p, scene, &t)).transpose()?;
            if let Some(a) = after {
                let f = p.info(a.thing).context("gone")?.file;
                p.move_to(&all, &f, Some(a.thing))?;
            } else if file.is_some() {
                let f = part(p, scene, file)?;
                p.move_to(&all, &f, None)?;
            }
            if let Some(g) = group {
                p.set_group(&all, &g)?;
            }
            json!({"moved": all.len(), "things": all.iter().take(20).map(|i| brief(p, (*i).into())).collect::<Vec<_>>()})
        }
        Cmd::Delete { thing } => {
            let all = p.address(scene, &thing)?;
            let gone: Vec<Value> = all.iter().take(20).map(|i| brief(p, *i)).collect();
            p.delete(&all)?;
            json!({"deleted": all.len(), "things": gone})
        }
        Cmd::Copy { thing } => {
            let all = p.address(scene, &thing)?;
            let new = p.duplicate(&all)?;
            json!({"things": new.iter().map(|i| brief(p, *i)).collect::<Vec<_>>()})
        }
        Cmd::Prefab { thing, name } => {
            let all = ids(&p.address(scene, &thing)?)?;
            let id = p.make_prefab(&all, &name, None)?;
            json!({"file": format!("prefabs/{name}.toml"), "things": all.len(), "instance": brief(p, id.into())})
        }
        Cmd::Unpack { thing } => {
            let new = p.unpack(single(p, scene, &thing)?.thing)?;
            json!({"things": new.iter().map(|i| brief(p, (*i).into())).collect::<Vec<_>>()})
        }
        Cmd::Split { max } => json!({"files": p.split(scene, max)?}),
        Cmd::Format => {
            for f in p.scene_files(scene) {
                p.format(&f)?;
            }
            files(p, scene)
        }
    })
}
/// Datei im Ordner der Szene, mit oder ohne Pfad und Endung. Fehlt sie, entsteht sie.
fn part(p: &mut Project, scene: &str, file: Option<String>) -> Result<String> {
    let Some(f) = file else { return Ok(format!("scenes/{scene}.toml")) };
    let f = f.replace('\\', "/");
    let f = f.strip_suffix(".toml").unwrap_or(&f);
    let whole = ["scenes/", "prefabs/"].iter().any(|d| f.starts_with(d));
    let path = if whole { format!("{f}.toml") } else { format!("scenes/{scene}/{f}.toml") };
    p.open_or_create(&path)?;
    Ok(path)
}
fn single(p: &Project, scene: &str, what: &str) -> Result<Item> {
    match p.address(scene, what)?[..] {
        [one] => Ok(one),
        ref v => bail!("'{what}' means {} things, name exactly one", v.len()),
    }
}
fn files(p: &Project, scene: &str) -> Value {
    let one = |f: &String| {
        let (lines, rows) = p.length(f);
        let mut kinds: Map<String, Value> = Map::new();
        for i in p.list(f).iter().filter(|i| !i.key.is_empty()) {
            let n = kinds.get(&i.key).and_then(|n| n.as_u64()).unwrap_or(0) + 1;
            kinds.insert(i.key.clone(), n.into());
        }
        json!({"file": f, "lines": lines, "rows": rows, "things": kinds})
    };
    json!({"scene": scene, "files": p.scene_files(scene).iter().map(one).collect::<Vec<_>>()})
}
fn brief(p: &Project, i: Item) -> Value {
    let Some(info) = p.info(i.thing) else { return Value::Null };
    let mut v = json!(info);
    v["at"] = json!(format!("{}:{}", info.file, p.line(i).unwrap_or(info.line)));
    if let Some(o) = v.as_object_mut() {
        ["id", "file", "line"].iter().for_each(|k| drop(o.remove(*k)));
        if i.row.is_some() {
            o.remove("rows");
        }
        if let Some(pos) = p.get(i, "pos") {
            o.insert("pos".into(), pos);
        }
    }
    v
}
fn whole(p: &Project, i: Item) -> Value {
    let mut v = brief(p, i);
    let Some(r) = i.row else {
        v["values"] = p.values(i.thing).cloned().unwrap_or_default();
        return v;
    };
    let get = |k: &&str| Some((k.to_string(), p.get(Item::row(i.thing, r), k)?));
    let own: Map<String, Value> =
        ["model", "pos", "rot", "scale", "variation", "snow", "glow"].iter().filter_map(get).collect();
    v["values"] = own.into();
    v["table"] = p.values(i.thing).cloned().unwrap_or_default();
    v
}
