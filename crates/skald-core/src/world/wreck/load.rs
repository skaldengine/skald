//! Last: Was noch steht, trägt sein Gewicht über die verbliebenen Bindungen zum Boden. Wird eine davon überlastet,
//! gibt sie nach einer Weile nach. So stürzt ein Bogen ein, dem ein Stein fehlt.
use super::{
    Chip, Tear, Wreck,
    gape::{OPEN, wider},
    holds,
    truss::BUDGET,
};
use crate::world::World;
use glam::Vec3;

/// Druck hält eine Bindung so viel mehr aus als Zug und Scherung
const PRESS: f32 = 12.0;
/// Durchläufe je Bild. Der letzte Stand ist der Anfang des nächsten
const ROUNDS: usize = 14;
/// So viele Sekunden liegen mindestens zwischen zwei Knacken eines Dings unter Last
const CREAK: f32 = 0.18;

impl Wreck {
    /// Ein Schritt der Rechnung. Gibt überlastete Bindungen zurück, mit dem Vielfachen ihrer Festigkeit.
    fn bear(&mut self, gravity: Vec3) -> Vec<(usize, f32)> {
        let g = gravity.length();
        let down = gravity.normalize_or(Vec3::NEG_Y);
        let stands = |k: u32| {
            let c = &self.chips[k as usize];
            self.lump(c).is_some_and(|l| l.fixed)
        };
        // Leitwert: große Flächen und senkrechte Wege tragen am besten
        let mut ways: Vec<(usize, u32, u32, f32, f32)> = vec![];
        for (i, b) in self.bonds.iter().enumerate() {
            let s = &self.shards.bonds[b.of as usize];
            if stands(s.a) && stands(s.b) {
                let turn = self.lump(&self.chips[s.a as usize]).unwrap().at.1;
                let steep = (turn * s.dir).dot(down);
                ways.push((i, s.a, s.b, self.area(b.of) * (0.12 + steep * steep), steep));
            }
        }
        let n = self.chips.len();
        let (mut sum, mut need) = (vec![0.0f32; n], vec![0.0f32; n]);
        for w in &ways {
            sum[w.1 as usize] += w.3;
            sum[w.2 as usize] += w.3;
        }
        for (k, c) in self.chips.iter().enumerate() {
            need[k] = c.mass * g;
        }
        let mut inflow = vec![0.0f32; n];
        for _ in 0..ROUNDS {
            inflow.copy_from_slice(&need);
            for w in &ways {
                inflow[w.1 as usize] += w.3 * self.lift[w.2 as usize];
                inflow[w.2 as usize] += w.3 * self.lift[w.1 as usize];
            }
            for k in 0..n {
                let new = if self.chips[k].anchor || sum[k] <= 0.0 { 0.0 } else { inflow[k] / sum[k] };
                self.lift[k] += (new - self.lift[k]) * 0.9;
            }
        }
        let mut out = vec![];
        for (i, a, b, k, steep) in ways {
            let flow = k * (self.lift[a as usize] - self.lift[b as usize]);
            let area = self.area(self.bonds[i].of);
            // Fließt die Last nach unten, drückt sie auf die Bindung, sonst zieht oder schert sie
            let press = (flow * steep / flow.abs().max(1e-6)).max(0.0);
            let limit = holds(&self.shards, &self.shards.bonds[self.bonds[i].of as usize]).1;
            let hold = limit * (1.0 + (PRESS - 1.0) * press) * area * (1.0 - 0.6 * self.bonds[i].hurt);
            let over = flow.abs() / hold.max(1e-3);
            if over > 1.0 {
                out.push((i, over));
            }
        }
        out
    }
}

impl World {
    /// Stücke am Fuß eines Dings mit `falls`, unter denen nichts mehr ist, tragen auch nichts mehr
    pub(in crate::world) fn lose_footing(&mut self, id: u32) {
        let Some(w) = self.wrecks.list.get(&id) else { return };
        let foot = |c: &Chip| c.anchor && w.lump(c).is_some_and(|l| l.fixed && !l.dead);
        let bare = |k: usize| !self.phys.stands_on(id, Some(k as u32 + 1), |x, z| self.ground(x, z));
        let lost: Vec<usize> = (0..w.chips.len()).filter(|k| foot(&w.chips[*k]) && bare(*k)).collect();
        let Some(w) = self.wrecks.list.get_mut(&id).filter(|_| !lost.is_empty()) else { return };
        lost.into_iter().for_each(|k| w.chips[k].anchor = false);
        self.part(id);
        self.others.broke(id, None);
    }
    /// Einmal je Bild: beschädigte Bauten tragen, nachgeben, einstürzen
    pub(crate) fn bear_wrecks(&mut self) {
        let gravity = self.phys.rules.gravity;
        let mut budget = BUDGET;
        let ids: Vec<u32> = self.wrecks.list.iter().filter(|w| w.1.busy > 0).map(|w| *w.0).collect();
        for id in ids {
            let w = self.wrecks.list.get_mut(&id).unwrap();
            w.busy -= 1;
            // Ob etwas nachgibt, sagt dort der Server
            if self.others.follows() || !w.clumps.first().is_some_and(|l| l.fixed && !l.dead) {
                w.busy = 0;
                continue;
            }
            let over = if w.is_building() {
                match self.strain(id, &mut budget) {
                    Some(over) if over.is_empty() => {
                        self.wrecks.list.get_mut(&id).unwrap().busy = 0;
                        continue;
                    }
                    Some(over) => over,
                    None => {
                        self.wrecks.list.get_mut(&id).unwrap().busy = 30;
                        continue;
                    }
                }
            } else {
                let over = w.bear(gravity);
                // Die ersten Bilder rechnet sie sich nur ein
                if w.busy > 142 { vec![] } else { over }
            };
            if over.is_empty() {
                continue;
            }
            let w = self.wrecks.list.get_mut(&id).unwrap();
            let (mut torn, mut open, mut wide) = (vec![], vec![], false);
            for (i, x) in over {
                let was = w.bonds[i].hurt;
                w.bonds[i].hurt += (x - 0.9).min(3.0) * self.dt * 3.5;
                wide |= wider(was, w.bonds[i].hurt);
                if w.bonds[i].hurt >= 1.0 {
                    torn.push(i);
                } else if was <= OPEN && w.bonds[i].hurt > OPEN {
                    open.push(i);
                }
                w.busy = w.busy.max(30);
            }
            let tear = |i: &usize| w.tear(&w.bonds[*i]);
            let tears: Vec<Tear> = torn.iter().map(tear).collect();
            let open: Vec<Tear> = open.iter().map(tear).collect();
            // Es knackt, bevor es fällt
            let creaks = tears.is_empty() && !open.is_empty() && self.time >= w.creaked + f64::from(CREAK);
            if creaks {
                w.creaked = self.time;
            }
            for i in torn.into_iter().rev() {
                w.bonds.swap_remove(i);
            }
            if !tears.is_empty() {
                self.part(id);
                self.others.broke(id, None);
                self.tell_break(id, &tears);
                continue;
            }
            if wide {
                self.others.cracked(id);
            }
            if creaks {
                self.tell_crack(id, &open);
            }
        }
        self.tell_falls();
    }
}
