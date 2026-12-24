//! Materialien schreiben. Neue kommen dazu. Bei vorhandenen ändert sich nur, was die Datei jetzt anders sagt als beim
//! letzten Mal, und auch das nur, wo niemand von Hand etwas anderes hingeschrieben hat.
use super::{Job, record};
use anyhow::{Context, Result};
use skald_edit::{Project, ThingId, Value, schema::equal};
use std::{collections::BTreeSet, fmt::Write, path::Path};

const LIST: &str = "materials.toml";

/// Alle Dateien, in denen ein Material stehen kann
fn open(p: &mut Project) -> Result<Vec<String>> {
    let mut files = p.open_folder("materials")?;
    if p.game().join(LIST).exists() {
        p.open(LIST)?;
        files.insert(0, LIST.into());
    }
    Ok(files)
}
/// Lassen sich die Materialien des Spiels überhaupt lesen?
pub fn check(dir: &Path) -> Result<()> {
    open(&mut Project::new(dir)).map(drop).context("The materials of the game have an error, fix that first")
}
/// Steht ein Name im Spiel schon für ein anderes Material oder andere Bilder? `name`: Name dieses Imports
pub fn foreign(dir: &Path, name: &str) -> Result<impl Fn(&str) -> bool + use<>> {
    let all = record::load(dir)?;
    let mut p = Project::new(dir);
    let files = open(&mut p)?;
    // Ein Modell ohne Eintrag kam, bevor es die Liste gab. Seine Materialien heißen weiter wie damals
    let early = !all.contains_key(name) && dir.join("models").join(format!("{name}.skraw")).exists();
    let (name, sets) = (name.to_string(), dir.join("textures"));
    Ok(move |n: &str| {
        if early || all.get(&name).is_some_and(|r| r.materials.contains_key(n)) {
            return false;
        }
        if all.values().any(|r| r.materials.contains_key(n)) {
            return true;
        }
        match files.iter().find_map(|f| p.table(f, n)) {
            // Der Import legt seine Bilder immer auf die UVs des Modells
            Some(id) => p.get(id, "a").is_some() && p.get(id, "a.uv") != Some(Value::Bool(true)),
            None => sets.join(format!("{n}_base.png")).exists(),
        }
    })
}
impl Job<'_> {
    /// Neue Bilder vormerken, bevor sie auf der Platte liegen. Bricht der Import danach ab, gehörten sie sonst
    /// niemandem, und der nächste gäbe jedem Material eine Nummer
    pub fn claim<'n>(&self, sets: impl Iterator<Item = &'n str>) -> Result<()> {
        let there = |n: &str| self.dir.join("textures").join(format!("{n}_base.png")).exists();
        let new: Vec<&str> = sets.filter(|n| *n != "plain_white" && !there(n)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let mut all = record::load(&self.dir)?;
        let whole = self.whole();
        let own = all.entry(whole.name.clone()).or_default();
        if own.file.is_empty() {
            (own.file, own.args) = (record::way(&self.dir, &whole.o.file), whole.o.args(&self.dir));
        }
        for n in new {
            own.materials.entry(n.into()).or_default();
        }
        record::save(&self.dir, &all)
    }
    /// `new`: Name und TOML-Zeilen
    pub fn add_materials(&self, new: &[(String, String)], notes: &mut BTreeSet<String>) -> Result<()> {
        let mut all = record::load(&self.dir)?;
        let whole = self.whole();
        let own = all.entry(whole.name.clone()).or_default();
        let from = record::way(&self.dir, &whole.o.file);
        if !own.file.is_empty() && own.file != from && self.dir.join(&own.file).exists() {
            let (name, was) = (&whole.name, &own.file);
            notes.insert(format!("'{name}' came from {was} until now and is replaced. A --name of its own keeps both"));
        }
        (own.file, own.args) = (from, whole.o.args(&self.dir));
        let mut p = Project::new(&self.dir);
        let files = open(&mut p)?;
        let mut text = String::new();
        for (n, t) in new {
            let now: toml::Table = toml::from_str(t).with_context(|| format!("material '{n}'"))?;
            // Nur vorgemerkt ist noch nicht geschrieben
            let was = own.materials.get(n).filter(|t| !t.is_empty());
            match (files.iter().find_map(|f| p.table(f, n)), was) {
                (None, _) => write!(text, "[{n}]\n{t}")?,
                (Some(_), None) => {
                    notes.insert(format!(
                        "Material '{n}' is already in {LIST} and stays as it is. \
                         Delete its section and import again to get a new one"
                    ));
                    continue;
                }
                (Some(id), Some(was)) => {
                    let kept = merge(&mut p, id, &serde_json::to_value(was)?, &serde_json::to_value(&now)?)?;
                    if !kept.is_empty() {
                        let kept = kept.join(", ");
                        notes.insert(format!("Material '{n}' keeps your own {kept}, the file has something else now"));
                    }
                }
            }
            own.materials.insert(n.clone(), now);
        }
        p.save()?;
        if !text.is_empty() {
            let list = self.dir.join(LIST);
            let old = if list.exists() { std::fs::read_to_string(&list)? } else { String::new() };
            let file = self.o.file.file_name().unwrap_or_default().to_string_lossy().replace(char::is_control, " ");
            let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
            skald_edit::write(&list, &format!("{old}{gap}\n# From {file}\n{text}"))?;
        }
        record::save(&self.dir, &all)
    }
}
/// `was`: was der letzte Import schrieb, `new`: was er jetzt schriebe. Rückgabe: was trotzdem so bleibt
fn merge(p: &mut Project, id: ThingId, was: &Value, new: &Value) -> Result<Vec<String>> {
    let mut kept = vec![];
    for k in keys(was, new) {
        let (a, b) = (was.get(&k), new.get(&k));
        match (a, b) {
            (Some(a @ Value::Object(_)), Some(b @ Value::Object(_))) => {
                for s in keys(a, b) {
                    one(p, id, &format!("{k}.{s}"), a.get(&s), b.get(&s), &mut kept)?;
                }
            }
            _ => one(p, id, &k, a, b, &mut kept)?,
        }
    }
    Ok(kept)
}
fn keys(a: &Value, b: &Value) -> BTreeSet<String> {
    [a, b].into_iter().filter_map(Value::as_object).flat_map(|o| o.keys().cloned()).collect()
}
fn one(
    p: &mut Project,
    id: ThingId,
    path: &str,
    was: Option<&Value>,
    new: Option<&Value>,
    kept: &mut Vec<String>,
) -> Result<()> {
    let same = |a: Option<&Value>, b: Option<&Value>| match (a, b) {
        (Some(a), Some(b)) => equal(a, b),
        (a, b) => a.is_none() && b.is_none(),
    };
    let now = p.get(id, path);
    if same(was, new) || same(now.as_ref(), new) {
        return Ok(());
    }
    // Wer die ganze Lage herausgenommen hat, will sie nicht Wert für Wert zurück
    let gone = path.split_once('.').is_some_and(|(k, _)| p.get(id, k).is_none());
    // Was der Vorgabe entspricht, steht nach einer Änderung nicht mehr im Text
    let usual = now.is_none() && same(p.value(id, path).as_ref(), was);
    if gone || !(usual || same(now.as_ref(), was)) {
        kept.push(path.into());
        return Ok(());
    }
    match new {
        Some(v) => p.set(id, path, v.clone()),
        None => p.unset(id, path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn own_values_stay_and_the_rest_follows_the_file() {
        let dir = std::env::temp_dir().join(format!("skald_merge_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let text = "[wood]\na = { set = \"wood\", size = 1, tint = [1, 1, 1], rough = 0.2 } # smoother\nwear = 0\n\
                    emissive = [1, 0, 0]\nmoss = 0.5\n";
        std::fs::write(dir.join(LIST), text).unwrap();
        let mut p = Project::new(&dir);
        open(&mut p).unwrap();
        let id = p.table(LIST, "wood").unwrap();
        let was = json!({"a": {"set": "wood", "size": 1, "tint": [1, 1, 1], "rough": 0.7}, "wear": 0,
            "emissive": [1, 0, 0]});
        let new = json!({"a": {"set": "wood", "size": 1, "tint": [0.5, 1, 1], "rough": 0.9}, "wear": 0,
            "two_sided": true});
        assert_eq!(merge(&mut p, id, &was, &new).unwrap(), ["a.rough"]);
        let a = |k: &str| p.get(id, k);
        assert!(equal(&a("a.tint").unwrap(), &json!([0.5, 1, 1])) && equal(&a("a.rough").unwrap(), &json!(0.2)));
        assert_eq!((a("two_sided"), a("emissive")), (Some(json!(true)), None));
        assert!(p.text(LIST).unwrap().contains("# smoother") && p.text(LIST).unwrap().contains("moss = 0.5"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
