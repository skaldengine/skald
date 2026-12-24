//! Aus vielen `[[entity]]`, die sich nur in Lage und Modell unterscheiden, ein `[[place]]` machen.
use super::{
    Project,
    divide::grown_on,
    fresh,
    structure::{row_words, write_table},
};
use crate::{
    ThingId, Value, json,
    text::{Block, write_value},
};
use anyhow::{Context, Result};
use skald_core::scene::{COLUMNS, Column, FLAT_COLUMNS};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Weniger lohnen sich nicht
const FEW: usize = 3;
/// Steht in den Zeilen, nicht in der Tabelle
const OWN: [&str; 4] = ["model", "pos", "rot", "scale"];

impl Project {
    /// Gleiche Dinge zu `[[place]]` zusammenfassen: alle, die sich nur in Modell und Lage unterscheiden und weder Namen
    /// noch Kommentare haben. Rückgabe: die neuen `[[place]]`. Sie stehen, wo das erste ihrer Dinge stand.
    pub fn gather(&mut self, ids: &[ThingId]) -> Result<Vec<ThingId>> {
        self.edit("Gather into [[place]]", |p| {
            let mut new = vec![];
            let mut files: BTreeMap<String, BTreeSet<ThingId>> = BTreeMap::new();
            for id in ids {
                files.entry(p.need(*id)?.0).or_default().insert(*id);
            }
            for (file, ids) in files {
                let all = p.files[&file].blocks.clone();
                let (sel, had): (Vec<_>, _) =
                    (all.iter().filter(|b| ids.contains(&b.id)).cloned().collect(), all.first().map(|b| b.id));
                let done = gathered(sel, &[], &mut || fresh(&mut p.next))?;
                let old: BTreeSet<ThingId> = done.iter().map(|b| b.id).collect();
                let mut before = had;
                for b in done.iter().filter(|b| !ids.contains(&b.id)) {
                    new.push(b.id);
                }
                let mut add: Vec<_> = done.iter().filter(|b| !ids.contains(&b.id)).cloned().collect();
                p.take(&ids.iter().filter(|i| !old.contains(i)).copied().collect())?;
                if let Some(i) = all.iter().position(|b| ids.contains(&b.id) && !old.contains(&b.id)) {
                    before = all[..i].iter().rev().find(|b| b.is_thing() && p.exists(b.id)).map(|b| b.id).or(before);
                }
                p.put(&file, before, std::mem::take(&mut add))?;
            }
            Ok(new)
        })
    }
}
/// Was alle gemeinsam haben müssen, `None`: bleibt für sich
fn common(b: &Block) -> Option<Value> {
    let v = b.values().as_object()?;
    let alone =
        b.key != "entity" || ["name", "character"].iter().any(|k| v.contains_key(*k)) || b.to_text().contains('#');
    // In einer Zeile trennen Leerzeichen die Werte
    let spaced = v.get("model").and_then(|m| m.as_str()).is_some_and(|m| m.is_empty() || m.contains(' '));
    if alone || spaced {
        return None;
    }
    Some(v.iter().filter(|(k, _)| !OWN.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect())
}
struct Group {
    base: Value,
    /// Ohne Modell, etwa nur ein Bild
    bare: bool,
    of: Vec<Arc<Block>>,
    /// Nur Aufeinanderfolgendes, die Reihenfolge zählt
    strict: Option<usize>,
}
/// Reihenfolge danach: einzelne Dinge, wie sie standen, dann die `[[place]]` nach ihrem ersten Ding
pub(super) fn gathered(
    all: Vec<Arc<Block>>,
    soil: &[BTreeSet<String>],
    next: &mut dyn FnMut() -> ThingId,
) -> Result<Vec<Arc<Block>>> {
    let (mut out, mut groups): (Vec<Arc<Block>>, Vec<Group>) = (vec![], vec![]);
    for b in all {
        let Some(base) = common(&b) else {
            out.push(b);
            continue;
        };
        let strict = grown_on(&b, soil);
        let bare = b.values().get("model").is_none();
        let last = |g: &Group| g.base == base && g.bare == bare && g.strict == strict;
        let g = match strict {
            Some(_) => groups.iter_mut().rev().find(|g| g.strict == strict).filter(|g| last(g)),
            None => groups.iter_mut().find(|g| last(g)),
        };
        match g {
            Some(g) => g.of.push(b),
            None => groups.push(Group { base, bare, of: vec![b], strict }),
        }
    }
    let mut places = vec![];
    for g in groups {
        if g.of.len() < FEW && g.strict.is_none() {
            out.extend(g.of);
        } else {
            places.push(Arc::new(place(g, next())?));
        }
    }
    out.extend(places);
    Ok(out)
}
fn place(g: Group, id: ThingId) -> Result<Block> {
    let model = |b: &Block| b.values().get("model").and_then(|m| m.as_str()).unwrap_or_default().to_string();
    // Eine Drehung aus einer einzelnen Zahl ist die in der Bildebene
    let get = |b: &Block, k: &str, i: usize| match b.values().get(k)? {
        v if v.is_number() => Some(v.clone()).filter(|_| k == "rot" && i == 2),
        v => v.get(i).cloned(),
    };
    let models: BTreeSet<String> = g.of.iter().map(|b| model(b)).collect();
    let zero = |v: Option<Value>| v.and_then(|v| v.as_f64()).unwrap_or(0.0) == 0.0;
    let level = g.of.iter().all(|b| zero(get(b, "rot", 1)) && zero(get(b, "rot", 2)));
    let wide = g.of.iter().any(|b| b.values().get("scale").is_some_and(|s| s.is_array()));
    let mut c: Vec<&str> = vec![];
    if models.len() > 1 {
        c.push("model");
    }
    let flat = ["sprite", "body"].iter().any(|k| g.base.get(k).is_some());
    let some = |k: &str, i: usize| g.of.iter().any(|b| !zero(get(b, k, i)));
    c.extend(["x", "y"]);
    if !flat || some("pos", 2) {
        c.push("z");
    }
    if flat {
        let turned = ["yaw", "pitch", "roll"].into_iter().enumerate().filter(|(i, _)| some("rot", *i));
        c.extend(turned.map(|t| t.1));
    } else {
        if !level || some("rot", 0) {
            c.push("yaw");
        }
        if !level {
            c.extend(["pitch", "roll"]);
        }
    }
    if wide {
        c.extend(["scale_x", "scale_y", "scale_z"]);
    } else if g.of.iter().any(|b| b.values().get("scale").is_some_and(|s| s.as_f64() != Some(1.0))) {
        c.push("scale");
    }
    let mut head = g.base.clone();
    if models.len() == 1 && !model(&g.of[0]).is_empty() {
        head["model"] = json!(model(&g.of[0]));
    }
    let columns = c.join(" ");
    if !(if flat { FLAT_COLUMNS } else { COLUMNS }).starts_with(&columns) {
        head["columns"] = json!(columns);
    }
    let all = Column::list(&columns, flat, false)?;
    let base: Vec<String> = all.iter().map(|c| if c.name().starts_with("scale") { "1" } else { "0" }.into()).collect();
    let mut t = write_table("place", true, &head) + "rows = \"\"\"\n";
    for b in &g.of {
        let mut w: BTreeMap<&str, String> = BTreeMap::new();
        w.insert("model", model(b));
        for (k, names) in [("pos", ["x", "y", "z"]), ("rot", ["yaw", "pitch", "roll"])] {
            for (i, n) in names.into_iter().enumerate() {
                w.extend(get(b, k, i).map(|v| (n, write_value(&v))));
            }
        }
        match b.values().get("scale") {
            Some(Value::Array(a)) => {
                w.extend(["scale_x", "scale_y", "scale_z"].into_iter().zip(a).map(|(n, v)| (n, write_value(v))))
            }
            Some(s) => w.extend(["scale", "scale_x", "scale_y", "scale_z"].map(|n| (n, write_value(s)))),
            None => {}
        }
        t += &(row_words(&all, &w, &base).join(" ") + "\n");
    }
    t += "\"\"\"\n";
    crate::text::pieces(&t, || id)?.into_iter().find(|b| b.key == "place").context("no place")
}
