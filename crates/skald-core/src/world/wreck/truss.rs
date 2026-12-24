//! Bauwerke: Was mit `building` bricht, kennt seine Last. Zuerst wird gerechnet, was jede Bindung heil trägt, mit allem,
//! was auf dem Haus lastet. Davon hält sie ein Mehrfaches aus. Danach zählt, was nach dem Schaden durch sie geht: Neben
//! einem Loch mehr, am Fuß eines Turms, der nur noch auf einer Seite steht, sehr viel mehr.
use super::{Bind, Chip, Wreck, fibre, grip, weaker};
use crate::world::World;
use glam::Vec3;
use skald_asset::shatter::{
    Bond, Shards, Stuff,
    frame::{Frame, Link, Move, Node, Stress},
};

/// So viel darf ein Bild rechnen, in Bindungen mal Durchläufen, für alle Bauwerke zusammen
pub(super) const BUDGET: usize = 40_000;
/// Reibung: So viel vom Druck auf einer Fuge hält auch gegen Scherung
const GRIND: f32 = 0.5;

/// Kleinere Flächen als dieser Teil von `Grip::least` rechnen so, als wären sie so groß
pub(super) const SLIM: f32 = 0.25;

/// Was eine Bindung aushält, Pa
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hold {
    pull: f32,
    shear: f32,
    press: f32,
}
impl Hold {
    /// Allein wegen ihres Stoffs, wie gut oder schlecht sie auch gebaut ist
    pub fn of(s: &Shards, b: &Bond) -> Self {
        let g = weaker(s, b);
        let (pull, press) = match g.kind {
            Stuff::Stone => (60e3, 2e6),
            Stuff::Wood => (1.2e6, 3e6),
            Stuff::Clay => (50e3, 1e6),
            Stuff::Glass => (300e3, 3e6),
            Stuff::Metal => (20e6, 30e6),
        };
        let pull = pull * g.strength * fibre(b);
        Self { pull, shear: pull * 1.2, press: press * g.strength }
    }
    /// Und wenigstens so viel mehr, als sie heil trägt
    pub fn at_least(self, s: &Stress, margin: f32) -> Self {
        let (pull, shear, press) = (s.pull * margin, s.shear * margin, s.press * margin);
        Self { pull: self.pull.max(pull), shear: self.shear.max(shear), press: self.press.max(press) }
    }
    /// Das Wievielfache davon sie gerade trägt
    pub fn strain(&self, s: &Stress) -> f32 {
        let one = |x: f32, most: f32| x / most.max(1.0);
        one(s.pull, self.pull).max(one(s.shear, self.shear + s.squeeze * GRIND)).max(one(s.press, self.press))
    }
}

/// Die Rechnung eines Bauwerks
#[derive(Clone, Default)]
pub(super) struct Truss {
    /// Läuft gerade, und welche Bindungen darin vorkommen, nach ihrer Nummer in `Shards`
    frame: Option<Frame>,
    of: Vec<u32>,
    /// Leer: Wie es heil trägt, steht noch nicht fest
    holds: Vec<Hold>,
    /// Zu sehr belastete Bindungen und das Wievielfache, geordnet
    over: Vec<(u32, f32)>,
    moves: Vec<Move>,
    /// Es hat sich etwas geändert, das noch nicht gerechnet ist
    stale: bool,
    /// So viele Bilder warten, bis Stücke sich berühren und liegen
    wait: u32,
}
impl Truss {
    /// Etwas brach oder etwas liegt jetzt darauf: noch einmal rechnen, nach so vielen Bildern
    pub fn stir(&mut self, wait: u32) {
        self.wait = if self.stale { self.wait.min(wait) } else { wait };
        self.stale = true;
        self.over.clear();
    }
}

impl Wreck {
    pub(super) fn is_building(&self) -> bool {
        self.shards.margin.is_some()
    }
    fn stands(&self, c: &Chip) -> bool {
        self.lump(c).is_some_and(|l| l.fixed)
    }
    /// Die Aufgabe: `whole` rechnet so, als wäre noch alles ganz. `loads`: kg, die auf jedem Stück lasten
    fn frame(&self, whole: bool, loads: &[f32], gravity: Vec3, from: &[Move]) -> (Frame, Vec<u32>) {
        let (o, q) = self.clumps[0].at;
        let node = |(k, c): (usize, &Chip)| {
            let foot = if whole { self.shards.pieces[k].low <= self.shards.anchor } else { c.anchor };
            let kg = if whole || self.stands(c) { c.mass + loads.get(k).copied().unwrap_or(0.0) } else { 0.0 };
            Node { at: o + q * (self.shards.pieces[k].mid * self.scale), force: gravity * kg, held: foot }
        };
        let nodes: Vec<Node> = self.chips.iter().enumerate().map(node).collect();
        let least = grip(&self.shards).least * SLIM;
        let link = |of: u32| {
            let b = &self.shards.bonds[of as usize];
            let (at, area) = (o + q * (b.at * self.scale), self.area(of).max(least));
            Link { a: b.a, b: b.b, at, dir: q * b.dir, area }
        };
        let both = |b: &&Bind| {
            let b = &self.shards.bonds[b.of as usize];
            [b.a, b.b].iter().all(|k| self.stands(&self.chips[*k as usize]))
        };
        let of: Vec<u32> = match whole {
            true => (0..self.shards.bonds.len() as u32).collect(),
            false => self.bonds.iter().filter(both).map(|b| b.of).collect(),
        };
        let links: Vec<Link> = of.iter().map(|k| link(*k)).collect();
        (Frame::new(&nodes, &links, Some(from)), of)
    }
}

impl World {
    /// Ein Stück weiter rechnen. Zurück kommen überlastete Bindungen, nach ihrem Platz in der Liste, und das Wievielfache
    /// ihrer Festigkeit. `None`: Noch steht nichts fest
    pub(super) fn strain(&mut self, id: u32, budget: &mut usize) -> Option<Vec<(usize, f32)>> {
        let w = self.wrecks.list.get_mut(&id)?;
        let mut t = std::mem::take(&mut w.truss);
        let out = self.strain_with(id, &mut t, budget);
        self.wrecks.list.get_mut(&id)?.truss = t;
        out
    }
    fn strain_with(&self, id: u32, t: &mut Truss, budget: &mut usize) -> Option<Vec<(usize, f32)>> {
        let w = self.wrecks.list.get(&id)?;
        let margin = w.shards.margin?;
        let whole = t.holds.is_empty();
        if t.frame.is_none() && (whole || t.stale) {
            if t.wait > 0 {
                t.wait -= 1;
                return None;
            }
            let (frame, of) = w.frame(whole, &self.guests(id), self.phys.rules.gravity, &t.moves);
            (t.frame, t.of, t.stale) = (Some(frame), of, whole);
        }
        if let Some(f) = &mut t.frame {
            let (before, cost) = (f.rounds(), f.cost().max(1));
            let done = f.work(*budget / cost);
            *budget = budget.saturating_sub((f.rounds() - before) * cost);
            if !done {
                return None;
            }
        }
        if let Some(f) = t.frame.take() {
            let bond = |k: usize| &w.shards.bonds[k];
            let all = t.of.iter().enumerate().map(|(k, of)| (*of, f.stress(k)));
            if whole {
                t.holds = all.map(|(of, s)| Hold::of(&w.shards, bond(of as usize)).at_least(&s, margin)).collect();
            } else {
                t.over = all.map(|(of, s)| (of, t.holds[of as usize].strain(&s))).filter(|o| o.1 > 0.4).collect();
                t.over.sort_unstable_by_key(|o| o.0);
            }
            t.moves = f.moves();
            if whole || t.stale {
                return None;
            }
        }
        // Wer schon Risse hat, hält weniger aus
        let over = |(k, b): (usize, &Bind)| {
            let x = t.over[t.over.binary_search_by_key(&b.of, |o| o.0).ok()?].1 / (1.0 - 0.6 * b.hurt.min(1.0));
            (x > 1.0).then_some((k, x))
        };
        Some(w.bonds.iter().enumerate().filter_map(over).collect())
    }
}
