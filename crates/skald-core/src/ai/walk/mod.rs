//! Figuren gehen von selbst zu ihrem Ziel: Weg suchen (`plan`), ihm in Bögen folgen (`steer`), anderen ausweichen,
//! über Lücken springen (`hop`), in Reihe und Glied bleiben (`slot`).
mod hop;
mod past;
mod plan;
mod slot;
mod steer;

use super::{Nav, far::Trek};
use crate::world::{CHAR, World};
use glam::{Vec2, Vec3};
use hop::Flight;
use skald_nav::{Corner, Danger, Field, Grid, Mate, Path, Spot};
use std::collections::BTreeMap;

pub(super) fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

const NEW: u32 = 0;

#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    At(Vec3),
    /// Einem Ding hinterher
    Entity(u32),
    /// Platz neben und hinter einem Anführer: rechts, dahinter
    Slot(u32, Vec2),
}
/// Wie jemand geht
#[derive(Clone, Debug)]
pub struct Order {
    pub goal: Goal,
    pub speed: f32,
    /// So nah am Ziel bleibt er stehen
    pub near: f32,
    /// Blickrichtung am Ziel in Grad
    pub yaw: Option<f32>,
    /// Diesem Ding auch im Gehen das Gesicht zuwenden
    pub face: Option<u32>,
    pub turn: f32,
    pub accel: f32,
    /// Andere Kosten nur für ihn
    pub costs: BTreeMap<String, f32>,
    /// Am Ziel nicht zur Seite gehen, wenn jemand vorbeiwill
    pub hold: bool,
    pub net: Option<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Weg wird noch gesucht
    Waiting,
    Going,
    /// Springt oder klettert
    Hopping,
    There,
    /// Näher kommt er nicht heran
    Blocked,
    Stuck,
}
impl Phase {
    pub fn name(self) -> &'static str {
        ["waiting", "going", "hopping", "there", "blocked", "stuck"][self as usize]
    }
}
#[derive(Clone)]
pub struct Mover {
    pub order: Order,
    pub net: usize,
    pub phase: Phase,
    pub path: Option<Path>,
    pub leg: usize,
    pub spot: Option<Spot>,
    /// Nächste Ecken, für die Anzeige
    pub corners: Vec<Corner>,
    /// Ziel, für das der Weg gilt, und Fassung des Netzes
    aim: Vec3,
    version: u32,
    grown: u32,
    /// Der Weg führt nur zu einem Zwischenziel: Bis ans Ziel reicht das Netz noch nicht
    part: bool,
    /// Weiter Weg durch eine Landschaft, nur grob
    trek: Option<Trek>,
    /// Bild, seit dem er auf einen neuen Weg wartet
    asks: Option<u32>,
    planned: u32,
    hop: Option<Flight>,
    vel: Vec2,
    walls: (Vec3, Vec<(Vec2, Vec2)>),
    /// Fortkommen in der letzten halben Sekunde: Zeit, gewünschter und wirklicher Weg
    pace: (f32, f32, Vec3),
    slow: f32,
    tries: u8,
    jam: skald_nav::Jam,
    crowded: bool,
    /// Was dem Skript zuletzt gemeldet wurde
    told: Option<Phase>,
}
/// Jemand, dem man ausweicht
#[derive(Clone)]
struct Fig {
    id: u32,
    at: Vec3,
    vel: Vec2,
    radius: f32,
    height: f32,
    share: f32,
}
/// Weg des Anführers in kleinen Schritten, neuester zuletzt
type Trail = Vec<Vec3>;

#[derive(Clone, Default)]
pub struct Walk {
    pub list: BTreeMap<u32, Mover>,
    figs: Vec<Fig>,
    /// Wer dem nahe ist, der gerade ausweicht, damit nicht jeder neuen Speicher holt
    close: Vec<(f32, Mate)>,
    mates: Vec<Mate>,
    grid: Grid,
    trails: BTreeMap<u32, Trail>,
    /// Alle Wege zu einem Ort, den viele zugleich suchen: Netz, Ziel, Bild
    fields: BTreeMap<(usize, u32), (u32, Field)>,
    /// Was alle meiden, bis zu dieser Zeit
    pub dangers: Vec<(Danger, f64)>,
    /// Vielecke, die in diesem Bild geöffnet wurden, und Wege, die noch warten
    pub load: (usize, usize),
}
impl Walk {
    pub fn go(&mut self, nav: &Nav, w: &World, id: u32, o: Order) {
        let size = w.get(id).and_then(|e| Some(e.char.as_ref()?.desc.radius * e.scale.x)).unwrap_or(0.35);
        let net = o.net.unwrap_or_else(|| nav.fit(size));
        if let Some(m) = self.list.get_mut(&id).filter(|m| m.net == net) {
            let moved = |a: &Goal, b: &Goal| match (a, b) {
                (Goal::At(a), Goal::At(b)) => a.distance(*b) > 0.05,
                (a, b) => a != b,
            };
            // Derselbe Auftrag in jedem Bild kostet nichts
            if moved(&m.order.goal, &o.goal) || matches!(m.phase, Phase::Stuck | Phase::Blocked) {
                m.phase = if m.path.is_some() && m.hop.is_none() { Phase::Going } else { m.phase };
                m.phase = if m.phase == Phase::Hopping { m.phase } else { Phase::Going };
                (m.asks, m.slow, m.tries) = (m.asks.or(Some(NEW)), 0.0, 0);
            }
            m.order = o;
            return;
        }
        let vel = w.get(id).and_then(|e| e.char.as_ref()).map_or(Vec2::ZERO, |c| flat(c.vel));
        let m = Mover {
            order: o,
            net,
            phase: Phase::Waiting,
            path: None,
            leg: 0,
            spot: None,
            corners: vec![],
            aim: Vec3::splat(f32::MAX),
            version: 0,
            grown: 0,
            part: false,
            trek: None,
            asks: Some(NEW),
            planned: 0,
            hop: None,
            vel,
            walls: (Vec3::splat(f32::MAX), vec![]),
            pace: (0.0, 0.0, Vec3::splat(f32::MAX)),
            slow: 0.0,
            tries: 0,
            jam: Default::default(),
            crowded: false,
            told: None,
        };
        self.list.insert(id, m);
    }
    /// Stehen bleiben. Ab jetzt bestimmt wieder das Skript.
    pub fn halt(&mut self, w: &mut World, id: u32) {
        if let Some(m) = self.list.remove(&id)
            && let Some(c) = w.get_mut(id).and_then(|e| e.char.as_mut())
        {
            c.want = Vec3::ZERO;
            if m.hop.is_some() {
                (c.solid, c.sinks) = (true, false);
            }
        }
    }
    pub(super) fn step(&mut self, nav: &mut Nav, w: &mut World, frame: u32) {
        let now = w.time;
        self.dangers.retain(|d| d.1 > now);
        if self.list.is_empty() {
            return;
        }
        self.list.retain(|id, _| w.get(*id).is_some_and(|e| e.char.is_some()));
        self.gather(w);
        self.follow_trails(w);
        self.plan(nav, w, frame);
        let mut list = std::mem::take(&mut self.list);
        for (id, m) in &mut list {
            self.steer(m, *id, nav, w, frame);
        }
        self.list = list;
    }
    /// Wer steht wo?
    fn gather(&mut self, w: &World) {
        self.figs.clear();
        for e in w.entities.of(CHAR).filter(|e| e.visible) {
            let Some(c) = e.char.as_ref().filter(|c| c.solid && c.anim.rig.free.is_none()) else { continue };
            let m = self.list.get(&e.id);
            let gives = m.is_some_and(|m| m.phase == Phase::Going || !m.order.hold && m.phase == Phase::There);
            self.figs.push(Fig {
                id: e.id,
                at: e.pos,
                vel: flat(c.vel),
                radius: c.desc.radius * e.scale.x,
                height: c.desc.height * e.scale.y,
                share: if gives { 0.5 } else { 1.0 },
            });
        }
        self.grid.fill(3.0, self.figs.iter().map(|f| flat(f.at)));
    }
}
