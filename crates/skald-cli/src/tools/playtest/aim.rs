//! Wohin der Testspieler will: Ziele aus `playtest.toml`, offene Aufgaben, Leute, und sonst dorthin, wo er noch nicht war.
use super::{
    cover::Cover,
    fight::hostile,
    plan::Plan,
    sight::Sight,
    style::Style,
    way::{End, Walker, Way},
};
use glam::Vec3;
use serde_json::json;
use skald_core::{scene::Rng, script::Script, story::Spot, world::World};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Goal(usize),
    Quest,
    Person,
    Place,
}
#[derive(Clone, Debug)]
pub struct Aim {
    pub kind: Kind,
    pub name: String,
    pub at: Vec3,
    pub radius: f32,
    pub act: Option<String>,
    /// Dort anhalten, statt daran vorbeizulaufen
    pub stop: bool,
    /// Muss zu Fuß erreichbar sein
    pub feet: bool,
    pub since: f32,
}
impl Aim {
    pub fn near(&self, p: Vec3) -> bool {
        Vec3::new(self.at.x - p.x, 0.0, self.at.z - p.z).length() < self.radius && (self.at.y - p.y).abs() < 2.5
    }
}
/// Was er über ein Ziel weiß
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub at: Vec3,
    pub scene: String,
    pub begun: f32,
    /// Zuletzt gab es von dieser Stelle aus einen Weg
    pub open: Option<(f32, Vec3)>,
    /// Seit wann keiner mehr hinführt, und von wo er zuerst keinen fand
    pub closed: Option<(f32, Vec3)>,
    /// So lange steht er schon davor, ohne dass es als erledigt gilt
    pub there: f32,
    pub done: Option<f32>,
    pub given_up: bool,
}
#[derive(Default)]
pub struct Aims {
    pub now: Option<Aim>,
    pub known: BTreeMap<String, Known>,
    /// Das nächste Ziel aus `playtest.toml`, so wie es zuletzt aussah
    goal: Option<Aim>,
    met: BTreeSet<String>,
    /// Bis dahin läuft er absichtslos herum
    lost: f32,
    looked: f32,
}
/// Mehr Sekunden steht er nicht ratlos vor etwas, Meter Umkreis für Neugier
const PATIENCE: f32 = 25.0;
const AROUND: f32 = 26.0;

impl Aims {
    /// Ist das jetzige Ziel überholt?
    pub fn stale(&self, s: &Sight) -> bool {
        self.now.as_ref().is_none_or(|a| a.kind == Kind::Place && a.near(s.pos))
    }
    /// Die Ausdrücke der Ziele auswerten. Eigener Schritt, weil dabei niemand sonst die Welt halten darf
    pub fn ask(&mut self, sc: &Script, s: &Sight, plan: &Plan, st: &Style) {
        self.goal = self.goal(sc, s, plan, st);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn choose(
        &mut self,
        w: &World,
        s: &Sight,
        plan: &Plan,
        cover: &Cover,
        st: &Style,
        r: &mut Rng,
        way: (&mut Way, Walker),
    ) {
        let gone = s.t - std::mem::replace(&mut self.looked, s.t);
        self.finish(s, gone);
        if r.f() < st.lost * gone / 60.0 {
            self.lost = s.t + r.range(5.0, 14.0);
        }
        // Angefangenes zu Ende bringen, außer das Ziel bewegt sich
        let keep = |a: &Aim| matches!(a.kind, Kind::Person | Kind::Place) && !a.near(s.pos) && s.t - a.since < 20.0;
        if self.now.as_ref().is_some_and(keep) {
            return;
        }
        let stray = s.t < self.lost;
        let next = if stray { None } else { self.goal.clone().or_else(|| self.quest(w, s)) };
        // Neugierige gehen auf dem Weg zum Ziel auch zur Seite
        let detour = next.is_none() || r.f() < st.curious * 0.10;
        let extra = if detour { self.person(w, s, plan).or_else(|| self.place(w, s, cover, r, way)) } else { None };
        self.now = extra.or(next);
        self.begin(s);
    }
    /// Er macht sich auf den Weg. Ziele des Spiels stehen schon in `known`, seit das erste Mal nach ihnen gefragt wurde
    pub fn begin(&mut self, s: &Sight) {
        let Some(a) = &self.now else { return };
        let k = self.known.entry(a.name.clone()).or_default();
        if k.begun == 0.0 {
            k.begun = s.t;
        }
        (k.at, k.scene) = (a.at, s.scene.clone());
    }
    /// Ziele des Spiels, das erste offene dieser Szene
    fn goal(&mut self, sc: &Script, s: &Sight, plan: &Plan, st: &Style) -> Option<Aim> {
        for (i, g) in plan.goal.iter().enumerate() {
            if g.scene.as_ref().is_some_and(|x| *x != s.scene) || g.optional && st.curious < 0.2 {
                continue;
            }
            let k = self.known.entry(g.name.clone()).or_default();
            if k.done.is_none()
                && g.done.as_ref().is_some_and(|c| sc.ask(c).is_ok_and(|v| v != json!(null) && v != false))
            {
                k.done = Some(s.t);
            }
            if k.done.is_some() || k.given_up {
                continue;
            }
            if let Ok(Some(at)) = g.place(sc) {
                let act = g.act.clone();
                let stop = act.is_some() || g.done.is_none();
                let (kind, name, feet) = (Kind::Goal(i), g.name.clone(), g.feet != Some(false));
                return Some(Aim { kind, name, at, radius: g.radius(), act, stop, feet, since: s.t });
            }
            // Noch nicht da: die späteren Ziele warten auf dieses
            return None;
        }
        None
    }
    /// Offene Schritte der Aufgaben mit einem Ort
    fn quest(&self, w: &World, s: &Sight) -> Option<Aim> {
        let all = w.store.get("quests")?.as_object()?;
        let mut best: Option<(f32, Aim)> = None;
        for (id, q) in all.iter().filter(|(_, q)| q["state"] == "active") {
            let d = w.story.quests.get(id)?;
            for step in d.step.iter().filter(|x| q["steps"][&x.id] == "active") {
                let mut at = vec![];
                step.mark.iter().for_each(|m| places(w, m, &mut at));
                let name = format!("quest {id}.{}", step.id);
                if self.known.get(&name).is_some_and(|k| k.given_up) {
                    continue;
                }
                for p in at {
                    let far = p.distance(s.pos);
                    if best.as_ref().is_none_or(|b| far < b.0) {
                        let act = Some("use".into());
                        let (kind, name) = (Kind::Quest, name.clone());
                        best = Some((
                            far,
                            Aim { kind, name, at: p, radius: 1.5, act, stop: true, feet: true, since: s.t },
                        ));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Jemand in der Nähe, mit dem er noch nicht gesprochen hat
    fn person(&self, w: &World, s: &Sight, plan: &Plan) -> Option<Aim> {
        let new = w.entities.iter().filter(|e| {
            let human = e.char.as_ref().is_some_and(|c| c.anim.rig.free.is_none() && e.rope.is_none());
            human && e.visible && Some(e.id) != s.hero && !e.name.is_empty() && !hostile(e, plan, &BTreeSet::new())
        });
        let new = new.filter(|e| !self.met.contains(&e.name) && e.pos.distance(s.pos) < AROUND);
        let e = new.min_by(|a, b| a.pos.distance(s.pos).total_cmp(&b.pos.distance(s.pos)))?;
        let (kind, name, act) = (Kind::Person, format!("talk to {}", e.name), Some("use".into()));
        Some(Aim { kind, name, at: e.pos, radius: 1.7, act, stop: true, feet: true, since: s.t })
    }
    /// Die nächste Stelle, an der noch keiner war, dann eine, an der er selbst noch nicht war
    fn place(&self, w: &World, s: &Sight, cover: &Cover, r: &mut Rng, (way, who): (&mut Way, Walker)) -> Option<Aim> {
        if !s.grounded {
            return None;
        }
        let least = r.range(1.5, 6.0);
        let far = |p: Vec3| p.distance(s.pos) > least;
        let fresh = |p: Vec3| far(p) && !cover.seen(&s.scene, p) && !cover.before(&s.scene, p);
        let mut p = way.find(w, who, s.pos, None, |_, p| fresh(p) || p.distance(s.pos) > 20.0);
        if p.end == End::Closed {
            p = way.find(w, who, s.pos, None, |_, p| far(p) && !cover.seen(&s.scene, p));
        }
        let at = if p.end == End::There {
            *p.points.last()?
        } else {
            s.pos + Vec3::new(r.range(-9.0, 9.0), 0.0, r.range(-9.0, 9.0))
        };
        let (kind, name) = (Kind::Place, "a place nobody has seen".into());
        Some(Aim { kind, name, at, radius: 0.8, act: None, stop: false, feet: false, since: s.t })
    }
    /// Was er in den letzten `gone` Sekunden erledigt hat
    fn finish(&mut self, s: &Sight, gone: f32) {
        let Some(a) = &self.now else { return };
        let Some(k) = self.known.get_mut(&a.name).filter(|_| a.near(s.pos)) else { return };
        k.there += gone;
        match a.kind {
            // Ein Ziel ohne `done` gilt, sobald er dort war und gehandelt hat
            Kind::Goal(_) if a.stop && a.act.is_none() => k.done = Some(s.t),
            Kind::Person if k.there > 2.5 => {
                self.met.insert(a.name.trim_start_matches("talk to ").into());
                self.now = None;
            }
            // Ohne Handlung ist er nur in der Nähe, etwa in einem Kampf
            Kind::Goal(_) | Kind::Quest if a.act.is_some() && k.there > PATIENCE => k.given_up = true,
            _ => {}
        }
    }
    /// Eine neue Szene. Stand er gerade am Ziel, war das der Durchgang dorthin
    pub fn left(&mut self, t: f32, at: Vec3) {
        self.goal = None;
        if let Some(a) = self.now.take().filter(|a| matches!(a.kind, Kind::Goal(_)) && a.at.distance(at) < 10.0)
            && let Some(k) = self.known.get_mut(&a.name)
        {
            k.done = k.done.or(Some(t));
        }
    }
    /// Zum jetzigen Ziel führt von hier kein Weg
    pub fn blocked(&self) -> bool {
        self.now.as_ref().and_then(|a| self.known.get(&a.name)).is_some_and(|k| k.closed.is_some())
    }
    /// Ergebnis der Wegsuche
    pub fn told(&mut self, s: &Sight, a: &Aim, end: End) {
        let Some(k) = self.known.get_mut(&a.name).filter(|_| a.feet) else { return };
        match end {
            End::There => (k.open, k.closed) = (Some((s.t, s.pos)), None),
            End::Closed => k.closed = k.closed.or(Some((s.t, s.pos))),
            End::Unknown => {}
        }
        // Nie erreichbar: weiter zum nächsten Ziel. War es das einmal, bleibt er dran, das kann eine Sackgasse sein
        if k.open.is_none() && k.closed.is_some_and(|c| s.t - c.0 > PATIENCE) {
            k.given_up = true;
        }
    }
}
fn places(w: &World, m: &Spot, out: &mut Vec<Vec3>) {
    match m {
        Spot::Thing(n) => out.extend(w.find(n).and_then(|id| w.get(id)).filter(|e| e.visible).map(|e| e.pos)),
        Spot::At(p) => out.push((*p).into()),
        Spot::Many(v) => v.iter().for_each(|m| places(w, m, out)),
    }
}
