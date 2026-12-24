//! Statik eines Bauwerks: Jedes Stück ist starr, jede Bindung eine Feder gegen Zug, Druck, Scherung und Biegung. Gesucht
//! ist die Lage, in der alle Kräfte sich aufheben. Daraus folgt, was jede Bindung trägt, auch der Fuß eines Turms, der
//! sich zur Seite neigt. Gerechnet wird mit konjugierten Gradienten, in Häppchen: Ein Bild tut, was es darf, das nächste
//! macht weiter.
#[cfg(test)]
mod tests;
mod tie;

pub use tie::Stress;

use glam::{DMat3, DVec3, Vec3};
use tie::Tie;

/// Ein Stück: wo es ist, was an ihm zieht, in N, und ob es sich nicht rühren kann
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub at: Vec3,
    pub force: Vec3,
    pub held: bool,
}
/// Eine Bindung zwischen zwei Stücken
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: u32,
    pub b: u32,
    pub at: Vec3,
    /// Von a nach b, quer zur Fläche
    pub dir: Vec3,
    /// m²
    pub area: f32,
}
/// Verschiebung und Drehung eines Stücks, in keiner bestimmten Einheit
pub type Move = [DVec3; 2];
const REST: Move = [DVec3::ZERO; 2];

/// Genau genug, wenn vom Fehler noch dieser Teil übrig ist. Gemessen in Energie, in Kräften ist es die Wurzel davon
const FINE: f64 = 1e-7;
/// Mehr Durchläufe bekommt keine Rechnung
const MOST: usize = 1500;

#[derive(Clone)]
pub struct Frame {
    ties: Vec<Tie>,
    held: Vec<bool>,
    /// Kehrwert der Steifigkeit jedes Stücks gegen Schieben und gegen Drehen
    soft: Vec<[DMat3; 2]>,
    x: Vec<Move>,
    /// Was an Kraft noch nicht aufgehoben ist
    r: Vec<Move>,
    p: Vec<Move>,
    q: Vec<Move>,
    rz: f64,
    goal: f64,
    rounds: usize,
}

fn dot(a: &[Move], b: &[Move]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a[0].dot(b[0]) + a[1].dot(b[1])).sum()
}

/// Welche Stücke über Bindungen mit einem festen verbunden sind
pub fn tied(nodes: &[Node], links: &[Link]) -> Vec<bool> {
    let mut next = vec![vec![]; nodes.len()];
    for l in links {
        next[l.a as usize].push(l.b as usize);
        next[l.b as usize].push(l.a as usize);
    }
    let mut out: Vec<bool> = nodes.iter().map(|n| n.held).collect();
    let mut todo: Vec<usize> = (0..nodes.len()).filter(|k| out[*k]).collect();
    while let Some(k) = todo.pop() {
        for &o in &next[k] {
            if !std::mem::replace(&mut out[o], true) {
                todo.push(o);
            }
        }
    }
    out
}

impl Frame {
    /// `from`: Ergebnis einer ähnlichen Rechnung, dann geht es schneller
    pub fn new(nodes: &[Node], links: &[Link], from: Option<&[Move]>) -> Self {
        let ties: Vec<Tie> = links.iter().map(|l| Tie::new(nodes, l)).collect();
        let n = nodes.len();
        let mut stiff = vec![[DMat3::ZERO; 2]; n];
        for t in &ties {
            for (k, arm) in [(t.a, t.arm_a), (t.b, t.arm_b)] {
                let [push, turn] = t.stiffness(arm);
                stiff[k as usize][0] += push;
                stiff[k as usize][1] += turn;
            }
        }
        // Was an nichts Festem hängt, rührt sich nicht: Darum kümmert sich, wer Lose von Festem trennt
        let tied = tied(nodes, links);
        let sound = |k: usize| stiff[k].iter().all(|m| m.determinant() > 0.0);
        let free = |k: usize| !nodes[k].held && tied[k] && sound(k);
        let held: Vec<bool> = (0..n).map(|k| !free(k)).collect();
        let soft = (stiff.iter().zip(&held))
            .map(|(s, held)| if *held { [DMat3::ZERO; 2] } else { s.map(|m| m.inverse()) })
            .collect();
        let load: Vec<Move> = (nodes.iter().zip(&held))
            .map(|(n, held)| if *held { REST } else { [n.force.as_dvec3(), DVec3::ZERO] })
            .collect();
        let x = match from.filter(|f| f.len() == n) {
            Some(f) => f.iter().zip(&held).map(|(m, held)| if *held { REST } else { *m }).collect(),
            None => vec![REST; n],
        };
        let mut f = Self {
            ties,
            held,
            soft,
            x,
            r: vec![REST; n],
            p: vec![REST; n],
            q: vec![REST; n],
            rz: 0.0,
            goal: 0.0,
            rounds: 0,
        };
        let whole = f.softened(&load);
        f.goal = dot(&load, &whole) * FINE;
        f.pull(|f| &f.x);
        for (r, (l, q)) in f.r.iter_mut().zip(load.iter().zip(&f.q)) {
            *r = [l[0] - q[0], l[1] - q[1]];
        }
        f.p = f.softened(&f.r);
        f.rz = dot(&f.r, &f.p);
        f
    }
    fn softened(&self, r: &[Move]) -> Vec<Move> {
        r.iter().zip(&self.soft).map(|(r, s)| [s[0] * r[0], s[1] * r[1]]).collect()
    }
    /// Welche Kräfte diese Verschiebungen wecken, nach `q`
    fn pull(&mut self, of: impl Fn(&Self) -> &Vec<Move>) {
        let mut q = std::mem::take(&mut self.q);
        q.fill(REST);
        let x = of(self);
        for t in &self.ties {
            let (force, turn) = t.answer(x);
            let (a, b) = (t.a as usize, t.b as usize);
            q[a][0] -= force;
            q[a][1] -= t.arm_a.cross(force) + turn;
            q[b][0] += force;
            q[b][1] += t.arm_b.cross(force) + turn;
        }
        q.iter_mut().zip(&self.held).filter(|(_, held)| **held).for_each(|(q, _)| *q = REST);
        self.q = q;
    }
    pub fn done(&self) -> bool {
        self.rz <= self.goal || self.rounds >= MOST
    }
    /// Was ein Durchlauf kostet, in Bindungen
    pub fn cost(&self) -> usize {
        self.ties.len() + self.x.len()
    }
    /// Höchstens so viele Durchläufe weiter. `true`: Das Ergebnis steht fest
    pub fn work(&mut self, most: usize) -> bool {
        for _ in 0..most {
            if self.done() {
                break;
            }
            self.rounds += 1;
            self.pull(|f| &f.p);
            let bend = dot(&self.p, &self.q);
            if bend <= 0.0 {
                self.rounds = MOST;
                break;
            }
            let step = self.rz / bend;
            for k in 0..self.x.len() {
                for i in 0..2 {
                    self.x[k][i] += self.p[k][i] * step;
                    self.r[k][i] -= self.q[k][i] * step;
                }
            }
            let mut rz = 0.0;
            // Der Rest, weich gemacht, ist die neue Richtung; `q` ist so lange frei
            for ((z, r), s) in self.q.iter_mut().zip(&self.r).zip(&self.soft) {
                *z = [s[0] * r[0], s[1] * r[1]];
                rz += z[0].dot(r[0]) + z[1].dot(r[1]);
            }
            let keep = rz / self.rz;
            for (p, z) in self.p.iter_mut().zip(&self.q) {
                *p = [z[0] + p[0] * keep, z[1] + p[1] * keep];
            }
            self.rz = rz;
        }
        self.done()
    }
    pub fn rounds(&self) -> usize {
        self.rounds
    }
    /// Was die Bindung trägt, so gezählt wie in `links`
    pub fn stress(&self, link: usize) -> Stress {
        self.ties[link].stress(&self.x)
    }
    /// Verschiebungen, mit denen die nächste Rechnung beginnen kann
    pub fn moves(self) -> Vec<Move> {
        self.x
    }
}
