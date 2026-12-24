//! Eine Aufgabe als Graph: womit sie beginnt, ihre Schritte, wohin sie gehen.
use crate::{
    graph::{Edge, Graph, Mood, Node, Row},
    inspector::{
        hints::Hint::*,
        schema::{self, Field},
    },
    theme::{self, icons},
};
use serde_json::Value;
use skald_edit::{Project, ThingId, json};

/// Name, Ding im Text, Werte. Der erste Eintrag ist die Aufgabe selbst
pub type Part = (String, ThingId, Value);

pub fn parts(p: &Project, file: &str) -> Vec<Part> {
    let of = |id: ThingId| p.values(id).cloned().unwrap_or_default();
    let root = p.root(file).map(|id| (String::new(), id, of(id)));
    let steps = p.list(file).into_iter().filter(|i| i.key == "step").map(|i| {
        let v = of(i.id);
        (text(&v, "id").to_string(), i.id, v)
    });
    root.into_iter().chain(steps).collect()
}
fn text<'v>(v: &'v Value, k: &str) -> &'v str {
    v[k].as_str().unwrap_or_default()
}
fn yes(v: &Value, k: &str) -> bool {
    v[k] == true
}

pub fn graph(all: &[Part]) -> Graph {
    let Some((_, _, q)) = all.first() else { return Graph::default() };
    let row = |icon, ink, t: String| Row { icon, text: t, ink };
    let mut first = vec![row(icons::KEY, theme::CODE, start(q))];
    if !text(q, "fail").is_empty() {
        first.push(row(icons::X_CIRCLE, theme::BAD, format!("fails if {}", text(q, "fail"))));
    }
    let head = |key: &str, icon, title: &str, rows| Node {
        key: key.into(),
        icon,
        title: title.into(),
        rows,
        ..Default::default()
    };
    let mut nodes = vec![head("", icons::FLAG, text(q, "title"), first)];
    for (id, _, v) in &all[1..] {
        let mut rows = vec![row(icons::TEXT_ALIGN_LEFT, theme::TEXT, text(v, "text").into())];
        let done = match (text(v, "done"), text(v, "count"), v["of"].as_f64()) {
            ("", c, Some(of)) if !c.is_empty() => format!("done when {c} reaches {of}"),
            ("", ..) => "a script reports it".into(),
            (d, ..) => format!("done when {d}"),
        };
        rows.push(row(icons::CHECK, theme::CODE, done));
        if !v["mark"].is_null() {
            let at = v["mark"].as_str().map_or_else(|| "a place".into(), String::from);
            rows.push(row(icons::MAP_PIN, theme::LINK, format!("shows the way to {at}")));
        }
        if !text(v, "run").is_empty() {
            rows.push(row(icons::LIGHTNING, theme::CODE, text(v, "run").into()));
        }
        let mut n = head(id, icons::CIRCLE_DASHED, id, rows);
        n.tail = if yes(v, "optional") { "optional" } else { "" }.into();
        nodes.push(n);
    }
    let reward = text(q, "reward");
    let end = if reward.is_empty() { vec![] } else { vec![row(icons::GIFT, theme::CODE, reward.into())] };
    nodes.push(head("*end", icons::CHECK_CIRCLE, "Done", end));
    let edges = ways(all, &nodes);
    Graph::new(nodes, edges)
}
fn start(q: &Value) -> String {
    match text(q, "start") {
        "" => "a script or a conversation begins it".into(),
        s => format!("begins when {s}"),
    }
}
/// Schritte, die zusammen beginnen, sind eine Gruppe. Von jedem Nötigen einer Gruppe geht es in die nächste
fn ways(all: &[Part], nodes: &[Node]) -> Vec<Edge> {
    let mut groups: Vec<Vec<usize>> = vec![vec![0]];
    for (i, (_, _, v)) in all.iter().enumerate().skip(1) {
        if yes(v, "together") && groups.len() > 1 {
            groups.last_mut().unwrap().push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    groups.push(vec![nodes.len() - 1]);
    let mut out = vec![];
    for g in groups.windows(2) {
        for &from in &g[0] {
            let v = &all[from].2;
            let next = text(v, "next");
            if next.is_empty() {
                let maybe = yes(v, "optional");
                out.extend(g[1].iter().map(|&to| Edge { from, to, row: None, into: None, maybe }));
                continue;
            }
            // Eine Kennung, oder ein Ausdruck, in dem Kennungen als Text stehen
            let plain = next.chars().all(|c| c.is_alphanumeric() || c == '_');
            let hit = |k: &str| {
                next == k || !plain && [format!("'{k}'"), format!("\"{k}\"")].iter().any(|q| next.contains(q))
            };
            for (to, n) in nodes.iter().enumerate().skip(1) {
                if hit(n.key.trim_start_matches('*')) {
                    out.push(Edge { from, to, row: None, into: None, maybe: !plain });
                }
            }
        }
    }
    out
}
/// Wie es um diesen Kasten im laufenden Spiel steht
pub fn mood(quests: &Value, quest: &str, key: &str) -> Mood {
    let q = &quests[quest];
    let state = match key {
        "" if q.is_object() => "done",
        "*end" => q["state"].as_str().filter(|s| *s != "active").unwrap_or_default(),
        k => q["steps"][k].as_str().unwrap_or_default(),
    };
    match state {
        "done" => Mood::Seen,
        "active" => Mood::Live,
        "failed" => Mood::Bad,
        _ => Mood::Plain,
    }
}

pub fn fields(step: bool) -> Vec<Field> {
    let cond = "A condition over facts, for example gate.open and not mara.met. Ctrl+P finds the facts";
    let code = "Luau that runs once, for example gate.open = true";
    let head: Vec<schema::Row> = vec![
        ("title", "Title", "Quest", Auto, json!(""), "What the player reads"),
        ("text", "Journal", "Quest", Text, json!(""), "Entry while it is open"),
        ("after", "Journal, afterwards", "Quest", Text, json!(""), "Entry once it is done"),
        ("main", "Main story", "Quest", Auto, json!(false), "Stands on top"),
        ("order", "Place in the list", "Quest", Step(1.0, ""), json!(0), "Lower numbers stand higher"),
        ("start", "Begins when", "Conditions", Text, json!(""), cond),
        ("fail", "Fails when", "Conditions", Text, json!(""), cond),
        ("reward", "Reward", "Conditions", Text, json!(""), code),
    ];
    let one: Vec<schema::Row> = vec![
        ("id", "Name in scripts", "Step", Auto, json!(""), "Letters, digits and _"),
        ("text", "What to do", "Step", Text, json!(""), "The player reads this"),
        ("done", "Done when", "Step", Text, json!(""), cond),
        ("count", "Counter", "Step", Auto, json!(""), "A number, for example wood.found. Needs Goal"),
        ("of", "Goal", "Step", Step(1.0, ""), json!(0), "The counter shows 2 / 3"),
        ("optional", "Optional", "Step", Auto, json!(false), "The quest goes on without it"),
        ("together", "Together with the one before", "Step", Auto, json!(false), "Both begin at once"),
        ("mark", "Shows the way to", "Help", Point, json!(""), "A thing of the scene or a place"),
        ("hint", "Hint", "Help", Text, json!(""), "Appears when the player is stuck"),
        ("hint_after", "Hint after", "Help", Range(0.0, 600.0, " s"), json!(60), ""),
        ("note", "Journal, afterwards", "Help", Text, json!(""), "Added to the journal once the step is done"),
        ("run", "Then", "What follows", Text, json!(""), code),
        ("next", "Next step", "What follows", Auto, json!(""), "Name of a step, end, or an expression that gives one"),
    ];
    schema::rows("", if step { one } else { head })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_and_jumps_become_lines() {
        let s = |id: &str, v: Value| {
            let mut v = v;
            v["id"] = id.into();
            (id.to_string(), ThingId(1), v)
        };
        let all = [
            (String::new(), ThingId(0), json!({"title": "Q"})),
            s("a", json!({})),
            s("b", json!({"together": true, "optional": true})),
            s("c", json!({"next": "if x.y then 'a' else 'end'"})),
        ];
        let g = graph(&all);
        let ways: Vec<_> = g.edges.iter().map(|e| (e.from, e.to, e.maybe)).collect();
        let want = [(0, 1, false), (0, 2, false), (1, 3, false), (2, 3, true), (3, 1, true), (3, 4, true)];
        assert_eq!(ways, want);
        let run = json!({"q": {"state": "active", "steps": {"a": "done", "c": "active"}}});
        let m = |k| mood(&run, "q", k);
        assert_eq!(
            [m(""), m("a"), m("b"), m("c"), m("*end")],
            [Mood::Seen, Mood::Seen, Mood::Plain, Mood::Live, Mood::Plain]
        );
    }
}
