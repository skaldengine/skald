//! Warum die Figur gerade das tut: Zustand, Grund, Auswahl der Aufnahme, Ebenen, worauf sie wartet.
use super::{
    Body, Edge, Moves,
    machine::{Came, Machine},
    when::{Facts, Num, Slot, When},
};
use serde_json::{Map, Value, json};

fn two(x: f32) -> Value {
    json!((f64::from(x) * 100.0).round() / 100.0)
}
impl Moves {
    fn numbers(&self, slots: impl Iterator<Item = Slot>, f: &Facts) -> Value {
        slots.map(|s| (s.name(&self.params), two(f.get(s)))).collect::<Map<_, _>>().into()
    }
    fn way_out(&self, e: &Edge, f: Option<&Facts>) -> Value {
        let mut j = json!({ "state": self.states[e.to].name, "when": e.when.text, "fade": two(e.fade) });
        if let Some(f) = f {
            j["now"] = self.numbers(e.when.slots(), f);
            j["missing"] = json!(e.when.missing(f));
        }
        j
    }
    /// Der ganze Graph als Daten, für den Editor. `f`: mit den Zahlen einer Figur
    pub fn graph(&self, f: Option<&Facts>) -> Value {
        let states = self.states.iter().map(|s| {
            let mut j = json!({ "name": s.name, "to": s.to.iter().map(|e| self.way_out(e, f)).collect::<Vec<_>>() });
            let (kind, what) = match &s.body {
                Body::Match(t) => ("match", json!(t.names())),
                Body::Blend(b) => ("blend", b.describe(&self.params)),
                Body::Single(c) => ("motion", json!(c.take.name)),
                Body::Rest => ("rest", json!(true)),
            };
            j[kind] = what;
            if let Some(g) = &s.sync {
                j["sync"] = json!(g);
            }
            if let Some((c, w)) = &s.upper {
                j["upper"] = json!({ "clip": c.take.name, "weight": two(*w) });
            }
            j
        });
        let always: Vec<Value> = self.always.iter().map(|e| self.way_out(e, f)).collect();
        let layers = self.layers.iter().map(|l| {
            let weight = match l.weight {
                Num::Fixed(x) => two(x),
                Num::Slot(s) => json!(s.name(&self.params)),
            };
            json!({ "name": l.name, "weight": weight, "when": l.when.as_ref().map(|w| &w.text) })
        });
        json!({
            "start": self.states[self.start].name,
            "states": states.collect::<Vec<_>>(),
            "to": always,
            "layers": layers.collect::<Vec<_>>(),
            "param": self.params,
        })
    }
}
fn because(m: &Machine) -> Value {
    match m.came {
        Came::Start => json!("it is the first state"),
        Came::Script => json!("a script asked for it"),
        Came::Edge { from: None, edge } => json!(m.moves.always[edge].when.text),
        Came::Edge { from: Some(s), edge } => {
            json!(format!("{} (from {})", m.moves.states[s].to[edge].when.text, m.moves.states[s].name))
        }
    }
}
fn why(m: &Machine, w: Num, when: Option<&When>, f: &Facts) -> Value {
    let slots = when.into_iter().flat_map(|w| w.slots()).chain(match w {
        Num::Slot(s) => Some(s),
        Num::Fixed(_) => None,
    });
    m.moves.numbers(slots, f)
}
pub(super) fn now(m: &Machine) -> Value {
    let (f, s) = (m.facts(), &m.moves.states[m.now]);
    let layers =
        m.layers.iter().zip(&m.moves.layers).map(
            |(x, l)| json!({ "name": l.name, "weight": two(x.w), "because": why(m, l.weight, l.when.as_ref(), &f) }),
        );
    let mut from = m.source.explain();
    if let (Body::Match(_), Some(n)) = (&s.body, &s.table) {
        from["match"] = json!(n);
    }
    let waiting = m.moves.always.iter().filter(|e| e.to != m.now).chain(&s.to);
    let all = Slot::all().chain((0..m.own.len()).map(Slot::Own));
    json!({
        "state": s.name,
        "since": two(m.time),
        "because": because(m),
        "from": from,
        "layers": layers.collect::<Vec<_>>(),
        "waiting": waiting.map(|e| m.moves.way_out(e, Some(&f))).collect::<Vec<_>>(),
        "numbers": m.moves.numbers(all, &f),
    })
}
