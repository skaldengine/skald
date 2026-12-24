//! Maschinen: ein Rezept nach dem anderen, solange Zutaten, Platz und Strom da sind.
use super::{Factory, List, Part, Recipe, books::Books, col::*, yard::buffer};
use crate::{
    desc::PartIs,
    rule::{CELLS, Stage},
    table::Table,
};

/// Mehr Läufe schafft keine in einem Schritt
const RUNS: u32 = 64;

/// Warum ein Lauf nicht beginnen kann: Zustand und fehlende Ware plus eins
type No = (u32, u32);

impl Factory {
    pub(super) fn work(&mut self, s: &mut Stage) {
        let (tick, dt) = (s.now.tick, s.tick);
        let (cells, rest) = s.tables.split_at_mut(CELLS + 1);
        let t = &mut rest[MACHINES - 1];
        for r in 0..t.rows() {
            if !t.is_live(r) {
                continue;
            }
            let p = &self.list.parts[t.u(KIND)[r] as usize];
            if p.is != PartIs::Machine {
                self.books.sell_all(t, r, p);
                continue;
            }
            let net = self.power.machines[r];
            let pace = if p.desc.gives > 0.0 && !p.recipes.is_empty() {
                self.power.load(net)
            } else if p.desc.power > 0.0 {
                self.power.share(net)
            } else {
                1.0
            };
            t.f_mut(POWERED)[r] = pace;
            let Some(c) = (t.u(RECIPE)[r] as usize).checked_sub(1).map(|c| &self.list.recipes[c]) else {
                // Sonne und Wind brauchen kein Rezept
                let on = p.recipes.is_empty() && self.power.nets.get(net.wrapping_sub(1) as usize).is_some();
                t.u_mut(STATE)[r] = if on { WORKS } else { IDLE };
                continue;
            };
            let mut dig = Dig { cells: &mut cells[CELLS], ground: &self.under[r], part: p };
            let mut state = WORKS;
            if t.f(WORK)[r] < 0.0 {
                match begin(&self.list, t, r, c, &mut dig, &mut self.books, pace) {
                    Ok(()) => t.f_mut(WORK)[r] = 0.0,
                    Err((why, good)) => {
                        (t.u_mut(STATE)[r], t.u_mut(MISSING)[r]) = (why, good);
                        continue;
                    }
                }
            }
            if pace <= 0.0 {
                state = if p.desc.gives > 0.0 { IDLE } else { DARK };
            }
            let mut done = t.f(WORK)[r] + dt * p.desc.speed * pace;
            for _ in 0..RUNS {
                if done < c.seconds {
                    break;
                }
                done -= c.seconds;
                for (g, n) in &c.makes {
                    t.u_mut(STOCK + g)[r] += n;
                    self.books.make(*g, *n);
                }
                t.u_mut(MADE)[r] = t.u(MADE)[r].wrapping_add(1);
                if let Err((why, good)) = begin(&self.list, t, r, c, &mut dig, &mut self.books, pace) {
                    done = -1.0;
                    // Der Lauf selbst hat noch gearbeitet: Was fehlt, zeigt erst der nächste Schritt
                    t.u_mut(MISSING)[r] = if why == WAITS { good } else { 0 };
                    break;
                }
            }
            t.f_mut(WORK)[r] = done;
            t.u_mut(STATE)[r] = state;
        }
        if tick % self.every == 0 {
            self.sample(s);
        }
    }
    /// Alle paar Sekunden: Anteile und Mengen je Minute nachführen
    fn sample(&mut self, s: &mut Stage) {
        let minutes = self.every as f32 * s.tick / 60.0;
        // Etwa die letzte Minute zählt
        let k = (minutes * 1.5).min(1.0);
        let t = &mut s.tables[MACHINES];
        for r in 0..t.rows() {
            if !t.is_live(r) || t.u(RECIPE)[r] == 0 {
                continue;
            }
            let state = t.u(STATE)[r];
            for (c, on) in [(BUSY, WORKS), (LACK, WAITS), (FULL, CRAMMED)] {
                let v = &mut t.f_mut(c)[r];
                *v += ((state == on) as u32 as f32 - *v) * k;
            }
        }
        let t = &mut s.tables[BELTS];
        for r in 0..t.rows() {
            let n = std::mem::take(&mut t.u_mut(PASSED)[r]) as f32;
            let v = &mut t.f_mut(FLOW)[r];
            *v += (n / minutes - *v) * k;
        }
        self.books.sample(minutes, k);
    }
}
/// Was unter einer Maschine im Boden liegt
struct Dig<'a> {
    cells: &'a mut Table,
    /// Zellen des Bodens unter ihr
    ground: &'a [u32],
    part: &'a Part,
}
impl Dig<'_> {
    fn has(&self, g: usize, n: u32) -> bool {
        let Some((_, c)) = self.part.digs.iter().find(|d| d.0 == g) else { return true };
        let v = self.cells.f(*c);
        self.ground.iter().map(|i| v[*i as usize]).sum::<f32>() >= n as f32
    }
    fn take(&mut self, g: usize, n: u32) {
        let Some((_, c)) = self.part.digs.iter().find(|d| d.0 == g) else { return };
        let (v, mut left) = (self.cells.f_mut(*c), n as f32);
        for i in self.ground {
            let v = &mut v[*i as usize];
            let n = v.min(left);
            *v -= n;
            left -= n;
        }
    }
}
/// Zutaten für einen Lauf verbrauchen, wenn alles da ist
fn begin(l: &List, t: &mut Table, r: usize, c: &Recipe, dig: &mut Dig, books: &mut Books, pace: f32) -> Result<(), No> {
    // Zwei Läufe dürfen liegen bleiben, bis jemand sie holt
    let most = |g: usize, n: u32| n * if l.flows[g] { 4 } else { 2 };
    if let Some((g, _)) = c.makes.iter().find(|(g, n)| t.u(STOCK + g)[r] + n > most(*g, *n)) {
        let own = c.from.iter().find(|f| f.0 == *g).map_or(0, |f| buffer(f.1));
        if t.u(STOCK + g)[r] > own {
            return Err((CRAMMED, *g as u32 + 1));
        }
    }
    if let Some((g, _)) = c.from.iter().find(|(g, n)| t.u(STOCK + g)[r] < *n) {
        return Err((WAITS, *g as u32 + 1));
    }
    if let Some((g, _)) = c.makes.iter().find(|(g, n)| !dig.has(*g, *n)) {
        return Err((EMPTY, *g as u32 + 1));
    }
    if pace <= 0.0 {
        return Err((if dig.part.desc.gives > 0.0 { IDLE } else { DARK }, 0));
    }
    for (g, n) in &c.from {
        t.u_mut(STOCK + g)[r] -= n;
        books.used(*g, *n);
    }
    c.makes.iter().for_each(|(g, n)| dig.take(*g, *n));
    Ok(())
}
