//! `moves/<name>.toml` als Graph: Zustände, wohin sie wechseln und warum.
use crate::{
    graph::{Edge, Graph, Node, Row},
    theme::{self, icons},
};
use serde_json::Value;
use skald_edit::{Project, ThingId};

/// `[state.free]`. Mehrere Zustände stehen oft im selben Stück Text
#[derive(Clone, Debug)]
pub struct State {
    pub name: String,
    pub thing: ThingId,
    pub v: Value,
}
#[derive(Clone, Debug, Default)]
pub struct Machine {
    pub start: String,
    /// Wege aus jedem Zustand, ganz oben in der Datei
    pub any: Vec<Value>,
    pub states: Vec<State>,
    /// `[match.free]`
    pub matches: Vec<State>,
    /// `[param]` mit Anfangswerten
    pub params: Vec<(String, f64)>,
}
/// Was immer in Bedingungen steht, siehe Anleitung „Conditions“
pub const KNOWN: &[(&str, &str)] = &[
    ("speed", "Speed in m/s, for a character 1.80 m tall"),
    ("want", "Wanted speed in m/s"),
    ("ahead", "Speed forward"),
    ("side", "Speed to the right"),
    ("face", "Degrees still to turn"),
    ("turn", "Degrees per second"),
    ("grounded", "Stands on something"),
    ("time", "Seconds in this state"),
    ("done", "The recording is over"),
];

pub fn read(p: &Project, file: &str) -> Machine {
    let mut m = Machine::default();
    if let Some(v) = p.root(file).and_then(|r| p.values(r)) {
        m.start = v["start"].as_str().unwrap_or_default().into();
        m.any = v["to"].as_array().cloned().unwrap_or_default();
    }
    for i in p.list(file) {
        let all = p.values(i.id).and_then(|v| v.as_object());
        let all = all.into_iter().flatten().map(|(k, v)| (k.clone(), v.clone()));
        let state = |(name, v)| State { name, thing: i.id, v };
        match i.key.as_str() {
            "state" => m.states.extend(all.map(state)),
            "match" => m.matches.extend(all.map(state)),
            "param" => m.params.extend(all.map(|(k, v)| (k, v.as_f64().unwrap_or(0.0)))),
            _ => {}
        }
    }
    m
}
impl State {
    /// Weg im Text: `free.to.2.when`
    pub fn at(&self, key: &str) -> String {
        at(&self.name, key)
    }
    pub fn ways(&self) -> &[Value] {
        self.v["to"].as_array().map_or(&[], |a| a)
    }
}
pub fn at(name: &str, key: &str) -> String {
    let name = if name.contains(['.', ' ']) { format!("\"{name}\"") } else { name.to_string() };
    if key.is_empty() { name } else { format!("{name}.{key}") }
}
/// Woher die Haltung kommt: Schlüssel, Zeichen, in Worten
pub fn body(v: &Value) -> (&'static str, &'static str, String) {
    if let Some(m) = v["match"].as_str() {
        return ("match", icons::MAGNIFYING_GLASS, format!("searches in {m}"));
    }
    if let Some(b) = v["blend"].as_object() {
        let n = b.get("motions").and_then(|m| m.as_array()).map_or(0, |m| m.len());
        let axes = b.get("axes").and_then(|a| a.as_array()).into_iter().flatten().filter_map(|a| a.as_str());
        return ("blend", icons::DOTS_NINE, format!("mixes {n} by {}", axes.collect::<Vec<_>>().join(", ")));
    }
    if let Some(m) = v["motion"].as_str() {
        return ("motion", icons::FILM_STRIP, m.into());
    }
    if v["rest"] == true {
        return ("rest", icons::PERSON, "resting pose, built-in gait".into());
    }
    ("", icons::WARNING, "has no movement yet".into())
}

/// Kasten für die Wege aus jedem Zustand
pub const ANY: &str = "*any";

pub fn graph(m: &Machine) -> Graph {
    let mut nodes = vec![];
    let mut edges = vec![];
    let any = !m.any.is_empty() as usize;
    let find = |n: &str| m.states.iter().position(|s| s.name == n).map(|i| i + any);
    let mut ways = |from: usize, first: usize, to: &[Value]| -> Vec<Row> {
        let row = |(i, w): (usize, &Value)| {
            let (to, when) = (w["state"].as_str().unwrap_or_default(), w["when"].as_str().unwrap_or_default());
            let known = find(to);
            edges.extend(known.map(|to| Edge { from, to, row: Some(first + i), into: None, maybe: false }));
            let ink = if known.is_some() { theme::CODE } else { theme::BAD };
            let end = if known.is_some() { String::new() } else { format!("  (there is no {to})") };
            Row { icon: icons::ARROW_BEND_DOWN_RIGHT, text: format!("{when}{end}"), ink }
        };
        to.iter().enumerate().map(row).collect()
    };
    if any > 0 {
        let rows = ways(0, 0, &m.any);
        let (key, title) = (ANY.to_string(), "From every state".to_string());
        nodes.push(Node { key, icon: icons::TREE_STRUCTURE, title, rows, ..Default::default() });
    }
    for (i, s) in m.states.iter().enumerate() {
        let (_, icon, text) = body(&s.v);
        let mut rows = vec![Row { icon, text, ink: theme::TEXT }];
        if let Some(u) = s.v["upper"].as_str() {
            rows.push(Row { icon: icons::PERSON, text: format!("{u} on the upper body"), ink: theme::WEAK });
        }
        let first = rows.len();
        rows.extend(ways(i + any, first, s.ways()));
        let start = s.name == m.start;
        let icon = if start { icons::FLAG } else { icons::PERSON_SIMPLE_RUN };
        let tail = if start { "start" } else { "" }.to_string();
        nodes.push(Node { key: s.name.clone(), icon, title: s.name.clone(), tail, rows });
    }
    Graph::new(nodes, edges)
}
/// Was an einer Bedingung nicht stimmt
pub fn wrong(when: &str, params: &[(String, f64)]) -> Option<String> {
    for t in when.split(" and ").flat_map(|t| t.split(" or ")) {
        let t = t.trim().trim_start_matches("not ").trim();
        let end = t.find(['>', '<', '=']).unwrap_or(t.len());
        let (name, rest) = (t[..end].trim(), t[end..].trim_start_matches(['>', '<', '=']).trim());
        if name.is_empty() {
            return Some("Something is missing here. For example: speed > 0.3 and grounded".into());
        }
        let known = KNOWN.iter().any(|k| k.0 == name) || params.iter().any(|p| p.0 == name);
        // Neuere Zahlen der Engine, die nicht jede Fassung kennt
        if !known && !["up", "slope", "aim_side", "aim_up"].contains(&name) {
            return Some(format!("There is no number called {name}. Add it below, under Own numbers"));
        }
        if end < t.len() && rest.parse::<f32>().is_err() {
            return Some(format!("{name} has to be compared with a number"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lab() -> Machine {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let mut p = Project::new(game);
        p.open("moves/animation_held.toml").unwrap();
        read(&p, "moves/animation_held.toml")
    }
    #[test]
    fn the_lab_hero_becomes_a_graph() {
        let m = lab();
        assert!(m.start == "free" && m.states.len() >= 4 && m.matches[0].name == "free" && m.params.len() == 1);
        let g = graph(&m);
        let (free, guard) = (g.find("free").unwrap(), g.find("guard").unwrap());
        assert_eq!(g.nodes[free].tail, "start");
        let e = g.edges.iter().find(|e| (e.from, e.to) == (free, guard)).unwrap();
        assert!(g.nodes[free].rows[e.row.unwrap()].text.contains("guard and speed"));
        let own = m.states.iter().find(|s| s.name == "guard").unwrap();
        assert_eq!(body(&own.v).2, "mixes 5 by side, ahead");
        for s in &m.states {
            for w in s.ways() {
                assert_eq!(wrong(w["when"].as_str().unwrap(), &m.params), None);
            }
        }
    }
    #[test]
    fn mistakes_in_conditions_are_named() {
        assert!(wrong("sped > 1", &[]).unwrap().contains("sped"));
        assert!(wrong("speed > fast", &[]).unwrap().contains("number"));
        assert!(wrong("speed > 1 and", &[]).is_some() || wrong("speed > 1 and ", &[]).is_some());
        assert_eq!(wrong("not armed and time > 2", &[("armed".into(), 0.0)]), None);
    }
}
