use super::{HEAD, one, some};
use crate::actions::{Answer, Args};
use anyhow::{Context, Result};
use serde_json::{Map, Value, json};
use skald_screen::{SCREEN, Screen, key, keys, screen_key};

fn plain(v: &toml::Value) -> Value {
    serde_json::to_value(v).unwrap_or_default()
}
fn below(table: &toml::Table, path: &str) -> Option<toml::Value> {
    let mut parts = path.split('.');
    let first = table.get(parts.next()?)?;
    parts.try_fold(first, |v, part| v.get(part)).cloned()
}

pub(super) fn list(s: &Screen, args: &Args) -> Result<Answer> {
    let all = match args.get("what") {
        Some(what) if what != HEAD => some(s, what)?,
        _ => (0..s.blocks.len()).collect(),
    };
    let depth = args.number("depth").map_or(usize::MAX, |n| n.max(1.0) as usize);
    let top = all.iter().map(|i| s.blocks[*i].name.matches('/').count()).min().unwrap_or(0);
    let mut out: Vec<Value> = vec![];
    for b in all.iter().map(|i| &s.blocks[*i]) {
        if b.name.matches('/').count() - top >= depth {
            continue;
        }
        let mut row = json!({ "path": b.name, "kind": b.kind.name(), "line": b.line });
        for word in ["text", "on", "each", "value"] {
            if let Some(v) = b.values.get(word) {
                row[word] = plain(v);
            }
        }
        out.push(row);
    }
    let more = out.len().saturating_sub(args.number("limit").map_or(usize::MAX, |n| n.max(0.0) as usize));
    out.truncate(out.len() - more);
    let mut answer = Answer::with("blocks", out.into());
    answer.more.insert("file".into(), json!(s.file));
    if more > 0 {
        answer.more.insert("more".into(), json!(more));
    }
    Ok(answer)
}
pub(super) fn get(s: &Screen, args: &Args) -> Result<Answer> {
    let what = args.text("what").unwrap_or_default();
    let wanted = args.text("key");
    let mut out: Vec<Value> = vec![];
    if what == HEAD {
        let defaults: Map<String, Value> =
            SCREEN.iter().filter_map(|k| Some((k.name.to_string(), plain(&k.default()?)))).collect();
        out.push(match wanted {
            Some(path) => {
                let first = path.split('.').next().unwrap_or_default();
                screen_key(first).with_context(|| format!("[screen] has no key '{first}'"))?;
                let own = below(&s.head, path);
                json!({ "path": HEAD, "key": path, "written": own.is_some(),
                    "value": own.or_else(|| s.get(path)).map(|v| plain(&v)) })
            }
            None => json!({ "path": HEAD, "values": s.head, "defaults": defaults, "preview": s.preview }),
        });
        return Ok(Answer::with("blocks", out.into()));
    }
    let all = if what.contains('*') { some(s, &json!(what))? } else { vec![one(s, what)?] };
    for b in all.iter().map(|i| &s.blocks[*i]) {
        let Some(path) = wanted else {
            let own = |name: &str| b.values.contains_key(name);
            let rest = keys(b.kind).into_iter().filter(|k| !own(k.name));
            let rest = rest.filter_map(|k| Some((k.name.to_string(), plain(&skald_screen::default(b.kind, k.name)?))));
            let rest: Map<String, Value> = rest.collect();
            out.push(json!({ "path": b.name, "kind": b.kind.name(), "line": b.line, "values": b.values,
                "defaults": rest }));
            continue;
        };
        let first = path.split('.').next().unwrap_or_default();
        key(b.kind, first).with_context(|| format!("a {} has no key '{first}'", b.kind))?;
        let own = below(&b.values, path);
        out.push(json!({ "path": b.name, "key": path, "written": own.is_some(), "line": b.line_of(first),
            "value": own.or_else(|| b.get(path)).map(|v| plain(&v)) }));
    }
    Ok(Answer::with("blocks", out.into()))
}
