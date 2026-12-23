//! Warum sieht die Figur gerade so aus? In der Reihenfolge, in der ihre Haltung entstand. Für `skald anim` und den Editor.
use super::super::animator::Animator;
use glam::Vec3;
use serde_json::{Value, json};
use skald_asset::motion::Human as H;

fn two(x: f32) -> Value {
    json!((f64::from(x) * 100.0).round() / 100.0)
}
impl Animator {
    /// Eine Zeile je Figur
    pub fn summary(&self) -> Value {
        let mut j = json!({});
        if let Some(b) = self.motion.as_ref().and_then(|m| m.base.as_ref()) {
            let r = b.report();
            if !r.state.is_empty() {
                j["state"] = json!(r.state);
            }
            (j["motion"], j["at"]) = (json!(r.take), two(r.t));
        }
        if let Some((n, t, len)) = self.current() {
            j["clip"] = json!({ "name": n, "at": two(t), "length": two(len) });
        }
        j
    }
    pub fn explain(&self) -> Value {
        let Some(m) = &self.motion else {
            let mut j = self.summary();
            j["walk"] = json!("computed: this character has no moves file");
            return j;
        };
        let mut j = m.base.as_ref().map_or_else(|| json!({ "walk": "computed" }), |b| b.explain());
        if let Some((n, t, len)) = self.current() {
            let only =
                self.layers.last().map(|l| l.clip.upper || l.clip.bones.as_ref().is_some_and(|b| !b.mask.legs()));
            j["clip"] = json!({ "name": n, "at": two(t), "length": two(len), "speed": two(self.speed()),
                "covers": if only == Some(true) { "upper body" } else { "whole body" } });
        }
        if !m.overlays.is_empty() {
            let all = m.overlays.iter().map(|o| json!({ "slot": o.name, "weight": two(o.w), "at": two(o.t) }));
            j["overlays"] = all.collect();
        }
        let foot = |k: usize| if m.plants[k].standing().is_some() { "stands" } else { "swings" };
        j["body"] = json!({
            "drift_cm": two(m.drift.pos.length() * 100.0),
            "drift_degrees": two(m.drift.yaw.to_degrees()),
            "lean": two(m.body.lean_degrees()),
            "slope": two(m.body.slope),
            "stride": two(m.body.stride),
            "fade_left": two(m.inertia.left()),
            "feet": [foot(0), foot(1)],
        });
        if let Some(l) = self.life.explain() {
            j["life"] = l;
        }
        if let Some(a) = &self.aim {
            j["aim"] = json!({ "side": two(self.aims.x), "up": two(self.aims.y), "weight": two(a.w) });
        }
        let hands = ["hand_l", "hand_r"].into_iter().zip(&m.hold);
        let held: Vec<_> =
            hands.filter_map(|(n, h)| Some(json!({ "hand": n, "weight": two(h.as_ref()?.w) }))).collect();
        if !held.is_empty() {
            j["reach"] = json!(held);
        }
        if let Some(w) = &self.warp {
            j["warp"] = json!({ "until": two(w.until), "added": two(w.paid.length()) });
        }
        j
    }
    /// Zustände, Wege und Ebenen mit den Zahlen von jetzt
    pub fn graph(&self) -> Option<Value> {
        self.motion.as_ref()?.base.as_ref()?.graph()
    }
    /// Die Ballen beider Füße in der Welt
    pub fn balls(&self) -> Option<[Vec3; 2]> {
        let map = &self.motion.as_ref()?.map;
        let at = |k: usize| map.bone[H::TOE[k]].or(map.bone[H::FOOT[k]]).map(|b| self.global[b].1);
        Some([at(0)?, at(1)?])
    }
}
