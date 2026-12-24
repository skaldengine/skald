//! Warum die laufende Figur in diesem Zustand ist: was sie hineinbrachte, was sie spielt, worauf sie wartet und wo sie
//! vorher war. Dieselbe Auskunft gibt `skald anim explain`.
use super::read::ANY;
use crate::{
    graph::Graph,
    theme::{self, icons, widgets},
};
use egui::{Color32, FontId, RichText, Ui, text::LayoutJob, text::TextFormat};
use serde_json::Value;

/// So viele Wechsel bleiben stehen
const KEPT: usize = 8;

#[derive(Clone, Debug, PartialEq)]
struct Step {
    state: String,
    because: String,
    /// Sekunden darin
    lasted: f64,
}
/// Letzte Auskunft und die Wechsel davor
#[derive(Default)]
pub struct Log {
    who: String,
    steps: Vec<Step>,
    why: Value,
    asked: f64,
}
impl Log {
    /// Ist die Auskunft zu alt? Sie kostet mehr als ein Blick auf den Zustand, zehnmal in der Sekunde genügt
    pub fn stale(&self, who: &str, state: &str, now: f64) -> bool {
        let same = self.who == who && self.steps.last().is_some_and(|s| s.state == state);
        !same || (now - self.asked).abs() > 0.1
    }
    pub fn take(&mut self, who: &str, why: Value, now: f64) {
        if self.who != who {
            *self = Self { who: who.into(), ..Default::default() };
        }
        let (state, since) = (text(&why["state"]), why["since"].as_f64().unwrap_or(0.0));
        match self.steps.last_mut() {
            // Wer in denselben Zustand zurückkehrt, dem läuft die Zeit darin von vorn
            Some(s) if s.state == state && since >= s.lasted => s.lasted = since,
            _ => {
                let because = text(&why["because"]).to_string();
                self.steps.push(Step { state: state.into(), because, lasted: since });
                if self.steps.len() > KEPT {
                    self.steps.remove(0);
                }
            }
        }
        (self.why, self.asked) = (why, now);
    }
    /// Der Weg, auf dem sie hierher kam
    pub fn edge(&self, g: &Graph) -> Option<usize> {
        let s = self.steps.last()?;
        let (from, when) = way(&s.because);
        let (a, b) = (g.find(from)?, g.find(&s.state)?);
        let said = |r: usize| g.nodes[a].rows.get(r).is_some_and(|r| r.text == when);
        g.edges.iter().position(|e| (e.from, e.to) == (a, b) && e.row.is_some_and(said))
    }
}
/// `guard and speed > 1 (from free)`: woher und warum. Ohne Klammer gilt der Weg aus jedem Zustand
fn way(because: &str) -> (&str, &str) {
    let own = because.strip_suffix(')').and_then(|b| b.rsplit_once(" (from "));
    own.map_or((ANY, because), |(when, from)| (from, when))
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// Rückgabe: Zustand, den jemand angeklickt hat
pub fn show(ui: &mut Ui, log: &Log) -> Option<String> {
    let j = &log.why;
    let title = format!("{} is in {}", log.who, text(&j["state"]));
    if !widgets::section_as(ui, "why", &title, icons::QUESTION, true, |_| ()) {
        return None;
    }
    let mut go = None;
    ui.add_space(4.0);
    line(ui, "because", text(&j["because"]), theme::GOOD);
    line(ui, "for", &format!("{:.2} s", num(&j["since"])), theme::TEXT);
    for (k, v) in plays(&j["from"]) {
        line(ui, k, &v, theme::TEXT);
    }
    if let Some(n) = j["clip"]["name"].as_str() {
        let c = &j["clip"];
        let t = format!("{n}, {}, {:.2} of {:.2} s", text(&c["covers"]), num(&c["at"]), num(&c["length"]));
        line(ui, "clip", &t, theme::TEXT);
    }
    for l in list(&j["layers"]).iter().filter(|l| num(&l["weight"]) > 0.0) {
        line(ui, "layer", &format!("{} {:.0} %", text(&l["name"]), num(&l["weight"]) * 100.0), theme::TEXT);
    }
    let all = list(&j["waiting"]);
    if !all.is_empty() {
        ui.add_space(4.0);
        ui.label(theme::small("It leaves as soon as nothing here is red").color(theme::FAINT));
    }
    for w in all {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let to = text(&w["state"]);
            let t = RichText::new(format!("{} {to}", icons::ARROW_RIGHT)).size(12.0);
            if ui.link(t).on_hover_text("Show this state").clicked() {
                go = Some(to.to_string());
            }
            let missing: Vec<&str> = list(&w["missing"]).iter().map(text).collect();
            ui.label(terms(text(&w["when"]), &missing)).on_hover_text(numbers(&w["now"]));
        });
    }
    ui.add_space(4.0);
    ui.collapsing(RichText::new("Its numbers").size(12.0), |ui| {
        for (k, v) in j["numbers"].as_object().into_iter().flatten() {
            line(ui, k, &format!("{:.2}", num(v)), theme::TEXT);
        }
    });
    if log.steps.len() > 1 {
        ui.collapsing(RichText::new("Where it was before").size(12.0), |ui| {
            for s in log.steps.iter().rev().skip(1) {
                let t = format!("{:.2} s, because {}", s.lasted, s.because);
                line(ui, &s.state, &t, theme::WEAK);
            }
        });
    }
    ui.add_space(8.0);
    go
}
/// Was der Zustand abspielt, je nach Art
fn plays(from: &Value) -> Vec<(&'static str, String)> {
    let mut out = vec![];
    if let Some(m) = from["motion"].as_str() {
        out.push(("plays", format!("{m} at {:.2} s", num(&from["at"]))));
    }
    if let Some(m) = from["match"].as_str() {
        out.push(("found in", m.to_string()));
    }
    if let Some(o) = list(&from["instead"]).first() {
        let (a, b) = (num(&from["cost"]["total"]), num(&o["total"]));
        out.push(("next best", format!("{}, costs {b:.2}, this one {a:.2}", text(&o["motion"]))));
    }
    let mut mix: Vec<_> = list(&from["blend"]).iter().map(|b| (text(&b[0]), num(&b[1]))).collect();
    mix.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.extend(mix.into_iter().take(4).map(|(n, w)| ("mixes", format!("{:.0} % {n}", w * 100.0))));
    out
}
fn line(ui: &mut Ui, name: &str, t: &str, ink: Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(RichText::new(name).size(11.5).color(theme::FAINT));
        ui.label(RichText::new(t).size(12.0).color(ink));
    });
}
/// Die Bedingung, rot, was ihr noch fehlt
fn terms(when: &str, missing: &[&str]) -> LayoutJob {
    let mut out = LayoutJob::default();
    let mut put = |t: &str, ink: Color32| {
        out.append(t, 0.0, TextFormat { font_id: FontId::proportional(12.0), color: ink, ..Default::default() });
    };
    for (i, part) in when.split(" or ").enumerate() {
        if i > 0 {
            put(" or ", theme::FAINT);
        }
        for (k, t) in part.split(" and ").enumerate() {
            if k > 0 {
                put(" and ", theme::FAINT);
            }
            put(t, if missing.contains(&t.trim()) { theme::BAD } else { theme::CODE });
        }
    }
    out
}
fn numbers(v: &Value) -> String {
    let all = v.as_object().into_iter().flatten();
    let all: Vec<_> = all.map(|(k, v)| format!("{k} = {:.2}", num(v))).collect();
    format!("Now: {}", all.join(", "))
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Edge, Node, Row};
    use serde_json::json;

    #[test]
    fn the_way_it_came_is_found_and_changes_are_kept() {
        let node = |k: &str, all: &[&str]| Node {
            key: k.into(),
            rows: all.iter().map(|t| Row { text: (*t).into(), ..Default::default() }).collect(),
            ..Default::default()
        };
        let nodes = vec![node(ANY, &["fall"]), node("free", &["guard", "guard and speed > 1"]), node("guard", &[])];
        let edge = |from, to, row| Edge { from, to, row: Some(row), into: None, maybe: false };
        let g = Graph::new(nodes, vec![edge(0, 2, 0), edge(1, 2, 0), edge(1, 2, 1)]);
        let mut l = Log::default();
        let say = |state: &str, since: f64, why: &str| json!({ "state": state, "since": since, "because": why });
        l.take("hero", say("free", 0.5, "it is the first state"), 0.0);
        assert_eq!(l.edge(&g), None);
        l.take("hero", say("free", 0.75, "it is the first state"), 0.1);
        l.take("hero", say("guard", 0.0, "guard and speed > 1 (from free)"), 0.2);
        assert_eq!((l.edge(&g), l.steps.len(), l.steps[0].lasted), (Some(2), 2, 0.75));
        assert!(!l.stale("hero", "guard", 0.25) && l.stale("hero", "free", 0.25) && l.stale("hero", "guard", 0.5));
        l.take("hero", say("guard", 0.5, "guard and speed > 1 (from free)"), 0.3);
        l.take("hero", say("guard", 0.0, "fall"), 0.3);
        assert_eq!(l.edge(&g), Some(0));
        l.take("wolf", say("free", 0.0, "a script asked for it"), 0.4);
        assert_eq!((l.edge(&g), l.steps.len()), (None, 1));
    }
}
