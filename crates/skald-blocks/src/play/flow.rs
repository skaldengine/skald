//! Wasser fließt, Sand fällt, Gras ohne Boden bricht ab. Gerechnet wird nur, wo sich gerade etwas tut, und immer in
//! derselben Reihenfolge: Eine Aufnahme spielt sich genauso wieder ab.
use crate::{
    cell::{AIR, Cell, FALLS, SIDES},
    desc::ShapeDesc,
    stand::{Change, Near, Stand},
};
use glam::IVec3;
use std::collections::BTreeSet;

/// So viele Stellen kommen in einem Schritt an die Reihe, der Rest im nächsten
const MOST: usize = 2000;
/// Weiter fließt nichts zur Seite
const LAST: u8 = 7;

#[derive(Clone, Default, Debug)]
pub struct Flow {
    /// Stellen nach y, z, x
    todo: BTreeSet<(i32, i32, i32)>,
    /// Bruchteil eines Schritts, der noch aussteht
    left: f32,
}
impl Flow {
    /// Hier änderte sich etwas
    pub fn touch(&mut self, p: IVec3) {
        self.add(p);
        SIDES.iter().for_each(|s| self.add(p + *s));
    }
    fn add(&mut self, p: IVec3) {
        self.todo.insert((p.y, p.z, p.x));
    }
    pub fn is_still(&self) -> bool {
        self.todo.is_empty()
    }
    /// Stellen, an denen noch etwas zu tun ist
    pub fn len(&self) -> usize {
        self.todo.len()
    }
    pub fn is_empty(&self) -> bool {
        self.is_still()
    }
    /// Zeit vergeht. Rückgabe: was sich dabei änderte
    pub fn step(&mut self, s: &Stand, dt: f32) -> Vec<Change> {
        let rate = s.maker.desc.flow;
        if self.todo.is_empty() || rate <= 0.0 {
            self.left = 0.0;
            return vec![];
        }
        self.left = (self.left + dt * rate).min(2.0);
        let mut out = vec![];
        while self.left >= 1.0 {
            self.left -= 1.0;
            self.once(s, &mut out);
        }
        out
    }
    fn once(&mut self, s: &Stand, out: &mut Vec<Change>) {
        let mut now = std::mem::take(&mut self.todo);
        if now.len() > MOST {
            let cut = *now.iter().nth(MOST).unwrap();
            self.todo = now.split_off(&cut);
        }
        let near = s.near();
        for (y, z, x) in now {
            let p = IVec3::new(x, y, z);
            let from = out.len();
            settle(&near, p, out);
            for c in &out[from..] {
                self.touch(c.at);
            }
        }
    }
}
/// Eine Stelle in Ordnung bringen
fn settle(near: &Near, p: IVec3, out: &mut Vec<Change>) {
    let stock = &near.stand.maker.stock;
    let cell = near.get(p);
    let k = stock.kind(cell);
    let below = near.get(p - IVec3::Y);
    if k.desc.falls && gives_way(near, below) && near.stand.holds(p - IVec3::Y) {
        out.extend(near.set(p, AIR));
        out.extend(near.set(p - IVec3::Y, cell));
        return;
    }
    if k.desc.stands && !stock.is_solid(below) {
        out.extend(near.set(p, AIR));
        return;
    }
    let source = k.shape == ShapeDesc::Liquid && cell.state() == 0;
    if source || !gives_way(near, cell) {
        return;
    }
    // Neben Gras steht kein Wasser: Erst wenn wirklich welches kommt, geht das Gras
    let to = wanted(near, p, below);
    let dry = to.is_air() && k.shape != ShapeDesc::Liquid;
    if to != cell && !dry {
        out.extend(near.set(p, to));
    }
}
/// Macht Flüssigem und Fallendem Platz
fn gives_way(near: &Near, c: Cell) -> bool {
    let k = near.stand.maker.stock.kind(c);
    c.is_air() || k.shape == ShapeDesc::Liquid || k.shape == ShapeDesc::Cross
}
/// Was an dieser Stelle fließen müsste, Luft = nichts
fn wanted(near: &Near, p: IVec3, below: Cell) -> Cell {
    let stock = &near.stand.maker.stock;
    let above = near.get(p + IVec3::Y);
    if stock.is_liquid(above) {
        return Cell::new(above.kind(), FALLS);
    }
    let still = |c: Cell| stock.is_solid(c) || stock.is_liquid(c) && c.state() == 0;
    let (mut best, mut sources) = (AIR, 0);
    let mut least = LAST + 1;
    for s in [SIDES[0], SIDES[1], SIDES[4], SIDES[5]] {
        let q = p + s;
        let c = near.get(q);
        if !stock.is_liquid(c) {
            continue;
        }
        sources += (c.state() == 0) as i32;
        // Was selbst noch fällt, breitet sich nicht aus
        if !still(near.get(q - IVec3::Y)) {
            continue;
        }
        let far = if c.state() >= FALLS { 1 } else { c.state() + 1 };
        if far < least {
            (least, best) = (far, c);
        }
    }
    if best.is_air() || least > LAST {
        return AIR;
    }
    // Zwischen zwei Quellen über festem Grund entsteht eine neue: Ein ausgeschöpfter See füllt sich wieder
    Cell::new(best.kind(), if sources >= 2 && still(below) { 0 } else { least })
}
