//! Bedeutung der Schlüssel, wie sie in der Anleitung steht: Tabellen `| Key | Default | Meaning |` unter Überschriften
//! wie `### [[entity]]: a thing` oder ``| Key of `sim` |``.
use std::{collections::HashMap, sync::OnceLock};

type Words = HashMap<(String, String), String>;
/// Seite und die Tabelle, zu der ihre Zeilen gehören, wenn keine Überschrift sie nennt
const PAGES: &[(&str, &str)] = &[
    // Vor der Übersicht: Hier steht es ausführlicher
    (include_str!("../../../../docs/en/lights.md"), "light"),
    (include_str!("../../../../docs/en/scene-format.md"), ""),
    (include_str!("../../../../docs/en/picture.md"), ""),
    (include_str!("../../../../docs/en/materials.md"), ""),
    (include_str!("../../../../docs/en/transparency.md"), ""),
    (include_str!("../../../../docs/en/weather.md"), ""),
    (include_str!("../../../../docs/en/physics.md"), "physics"),
    (include_str!("../../../../docs/en/shaders.md"), ""),
    (include_str!("../../../../docs/en/planes.md"), "plane"),
    (include_str!("../../../../docs/en/traffic.md"), "traffic"),
    (include_str!("../../../../docs/en/hair.md"), ""),
    (include_str!("../../../../docs/en/faces.md"), ""),
];
/// Überschriften ohne Schlüssel darin
const NAMED: &[(&str, &str)] =
    &[("contact with the ground", "env.contact"), ("boats and things that float", "entity.boat")];

/// `kind`: `env`, `path`: `grade.shadows.color`. Steht nur die Tabelle in der Anleitung, gilt deren Erklärung
pub fn help(kind: &str, path: &str) -> Option<&'static str> {
    static ALL: OnceLock<Words> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut m = Words::new();
        PAGES.iter().for_each(|p| read(p.0, p.1, &mut m));
        m
    });
    let get = |t: &str, k: &str| all.get(&(t.to_string(), k.to_string())).map(|s| s.as_str()).filter(|s| !s.is_empty());
    let Some((table, last)) = path.rsplit_once('.') else {
        return get(&format!("[[{kind}]]"), path)
            .or_else(|| get(kind, path))
            .or_else(|| get("entity", path).filter(|_| ["place", "scatter"].contains(&kind)));
    };
    let tail = table.rsplit('.').next().unwrap_or(table);
    get(&format!("{kind}.{table}"), last)
        .or_else(|| get(tail, last))
        .or_else(|| table.rsplit_once('.').and_then(|(t, k)| get(&format!("{kind}.{t}"), k)))
}
fn read(text: &str, table: &str, m: &mut Words) {
    let mut at = table.to_string();
    let mut code = false;
    for l in text.lines() {
        // In einem Beispiel ist `# characters/guard.toml` keine Überschrift
        code ^= l.starts_with("```");
        if code {
            continue;
        }
        if l.starts_with('#') {
            let name = l.trim_matches(['#', ' ']).to_lowercase();
            at = match NAMED.iter().find(|n| n.0 == name) {
                Some(n) => n.1.into(),
                None => l.split('`').nth(1).unwrap_or(if table.is_empty() { &name } else { table }).into(),
            };
            at = at.trim_matches(['[', ']']).to_lowercase();
        }
        // „`[[rope]]` builds ropes …“: Von hier an geht es um Seile
        if let Some((k, _)) = l.strip_prefix("`[[").and_then(|l| l.split_once("]]`")) {
            at = format!("[[{k}]]");
        }
        if let Some((_, k)) = l.split_once("| Key of `") {
            at = k.split('`').next().unwrap_or_default().into();
        }
        // Eine leere Vorgabe ist auch eine Zelle
        let l = l.replace("| |", "|  |");
        let cells: Vec<&str> = l.trim().trim_matches('|').split(" | ").map(str::trim).collect();
        if !l.starts_with("| `") || cells.len() < 3 {
            continue;
        }
        let text = plain(cells[cells.len() - 1]);
        // "`dir` or `target`", "`min`, `max`": Jeder ungerade Teil zwischen den Strichen ist ein Schlüssel
        for k in cells[0].split('`').skip(1).step_by(2) {
            m.entry((at.clone(), k.into())).or_insert_with(|| text.clone());
        }
    }
}
/// Ohne Auszeichnung: `code`, [Text](Verweis)
pub fn plain(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t.trim_matches(['|', ' ']);
    while let Some(i) = rest.find(['`', '[']) {
        out.push_str(&rest[..i]);
        let r = &rest[i..];
        if r.starts_with('[')
            && let Some((name, more)) = r[1..].split_once("](")
            && !name.contains(']')
        {
            out.push_str(name);
            rest = more.split_once(')').map_or("", |x| x.1);
        } else {
            out.push_str(if r.starts_with('[') { "[" } else { "" });
            rest = &r[1..];
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::help;
    #[test]
    fn the_manual_explains_nested_keys() {
        let has = |k: &str, p: &str, t: &str| {
            let h = help(k, p).unwrap_or_default();
            assert!(h.contains(t), "{k}.{p}: {h}");
        };
        has("env", "fog", "Density");
        has("entity", "ground", "Count pos.y");
        has("entity", "tags", "world:all(tag)");
        has("env", "contact.creep", "steep sides");
        has("env", "meter.max", "Limits of the factor");
        has("env", "grade.shadows.stops", "One table each");
        has("camera", "lens.fstop", "full-frame");
        has("light", "target", "Instead of dir");
        has("entity", "light.kelvin", "candle");
        has("entity", "boat.bow", "barge");
        has("entity", "plane.stall", "carry");
        has("water", "sim.rough", "Friction");
        has("water", "swell.spread", "criss-cross");
        has("water", "sea.fetch", "bay");
        has("rope", "link", "between two joints");
        has("joint", "limit", "metres for sliders");
        has("volume", "swirl", "upright axis");
        has("vehicle", "grip", "tyres");
        has("compute", "rate", "Steps per second");
        has("screen", "at", "before upscaling");
        has("screen", "strength", "costs nothing");
        has("traffic", "density", "kilometre");
        has("traffic", "lamps.post", "Model");
        has("key_light", "rim", "behind");
        has("screen", "repeat", "p.old");
        has("screen", "picture.format", "four numbers");
        has("cloth", "settle", "already been hanging");
    }
}
