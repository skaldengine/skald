//! Zustände anlegen, umbenennen und löschen. Wer auf sie zeigt, wird mit geändert.
use super::read::{Machine, at};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_edit::{Project, ThingId};

/// Jeder Weg mit diesem Ziel: Ding, Weg im Text, Nummer
fn ways_to<'m>(m: &'m Machine, root: ThingId, to: &'m str) -> Vec<(ThingId, String, usize)> {
    let hit =
        |all: &[Value]| -> Vec<usize> { all.iter().enumerate().filter(|w| w.1["state"] == to).map(|w| w.0).collect() };
    let own = hit(&m.any).into_iter().map(|i| (root, "to".to_string(), i));
    let states = m.states.iter().flat_map(|s| hit(s.ways()).into_iter().map(|i| (s.thing, s.at("to"), i)));
    own.chain(states).collect()
}
pub fn add(p: &mut Project, file: &str, m: &Machine, name: &str, motion: &str) -> Result<()> {
    ensure!(!m.states.iter().any(|s| s.name == name), "There already is a state called {name}");
    ensure!(name.chars().all(|c| c.is_alphanumeric() || c == '_'), "Use letters, digits and _");
    let motion = json!(motion).to_string();
    let new = format!("[state.{name}]\nmotion = {motion}\n");
    match m.states.last() {
        Some(s) => {
            let old = p.source(s.thing).context("the state does not exist any more")?;
            // Die Leerzeile davor und dahinter bleibt
            p.set_source(s.thing, &format!("{}\n\n{new}\n", old.trim_end()))
        }
        None => p.insert(file, None, &new).map(|_| ()),
    }
}
pub fn remove(p: &mut Project, file: &str, m: &Machine, name: &str) -> Result<()> {
    let root = p.root(file).context("the file is gone")?;
    let s = m.states.iter().find(|s| s.name == name).context("the state is gone")?;
    // Von hinten, damit die Nummern davor gelten
    for (id, way, i) in ways_to(m, root, name).into_iter().rev().filter(|w| w.1 != s.at("to")) {
        p.unset(id, &format!("{way}.{i}"))?;
    }
    p.unset(s.thing, &at(name, ""))
}
pub fn rename(p: &mut Project, file: &str, m: &Machine, old: &str, new: &str) -> Result<()> {
    ensure!(!m.states.iter().any(|s| s.name == new), "There already is a state called {new}");
    ensure!(!new.is_empty() && new.chars().all(|c| c.is_alphanumeric() || c == '_'), "Use letters, digits and _");
    let root = p.root(file).context("the file is gone")?;
    for (id, way, i) in ways_to(m, root, old) {
        p.set(id, &format!("{way}.{i}.state"), json!(new))?;
    }
    if m.start == old {
        p.set(root, "start", json!(new))?;
    }
    let s = m.states.iter().find(|s| s.name == old).context("the state is gone")?;
    let text = p.source(s.thing).context("the state is gone")?;
    let head = |l: &str| {
        let own = l.trim_start().strip_prefix("[state.").and_then(|r| r.strip_prefix(old));
        match own.filter(|r| r.starts_with([']', '.'])) {
            Some(rest) => format!("[state.{new}{rest}"),
            None => l.to_string(),
        }
    };
    p.set_source(s.thing, &text.split('\n').map(head).collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests {
    use super::{super::read::read, *};
    const FILE: &str = "moves/animation_held.toml";
    fn lab() -> Project {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let mut p = Project::new(game);
        p.open(FILE).unwrap();
        p
    }
    fn targets(m: &Machine) -> Vec<String> {
        m.states.iter().flat_map(|s| s.ways()).map(|w| w["state"].as_str().unwrap().to_string()).collect()
    }
    #[test]
    fn states_come_and_go_with_the_ways_to_them() {
        let mut p = lab();
        let before = p.text(FILE).unwrap();
        let m = read(&p, FILE);
        let n = m.states.len();
        p.transact("add", |p| add(p, FILE, &m, "sit", "held/sit")).unwrap();
        let m = read(&p, FILE);
        assert!(m.states.len() == n + 1 && add(&mut p, FILE, &m, "sit", "").is_err());
        p.transact("rename", |p| rename(p, FILE, &m, "guard", "alert")).unwrap();
        let m = read(&p, FILE);
        assert!(m.states.iter().any(|s| s.name == "alert") && !targets(&m).contains(&"guard".to_string()));
        assert!(targets(&m).contains(&"alert".to_string()));
        p.transact("remove", |p| remove(p, FILE, &m, "alert")).unwrap();
        let m = read(&p, FILE);
        assert!(m.states.len() == n && !targets(&m).contains(&"alert".to_string()));
        (0..3).for_each(|_| drop(p.undo()));
        assert_eq!(p.text(FILE).unwrap(), before);
    }
}
