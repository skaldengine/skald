//! Vorfahrt: welche Wege über eine Kreuzung sich kreuzen, wo, und wer wen vorlässt.
use super::{
    desc::Rule,
    net::{Arm, LinkKind, Net},
};
use glam::Vec3Swizzles;

/// Was einer dem anderen schuldet
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Beide kommen von derselben Spur: Der hintere bleibt hinten
    Behind,
    /// Den anderen vorlassen
    Yield,
    /// Der andere wartet
    Go,
    /// Wer zuerst da war
    Order,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub link: u32,
    /// Von welcher Spur er kommt
    pub from: u32,
    /// Hier berühren sich die beiden, Meter auf meinem Weg und auf seinem
    pub mine: [f32; 2],
    pub theirs: [f32; 2],
    pub duty: Duty,
}
/// Näher kommen sich zwei Spuren nicht, ohne dass sich Autos berühren, m
const WIDE: f32 = 2.5;

struct Way {
    link: u32,
    lane: u32,
    arm: usize,
    way: i8,
}
/// Rechts von dem, der aus `a` kommt: 90, gegenüber: 0
fn side(a: &Arm, b: &Arm) -> f32 {
    let come = -a.dir;
    come.perp_dot(b.dir).atan2(come.dot(b.dir)).to_degrees()
}
fn duty(net: &Net, k: usize, a: &Way, b: &Way) -> Duty {
    let n = &net.nodes[k];
    if a.lane == b.lane {
        return Duty::Behind;
    }
    let (x, y) = (&n.arms[a.arm], &n.arms[b.arm]);
    let first = if a.link < b.link { Duty::Go } else { Duty::Yield };
    let at = side(x, y);
    // Wer abbiegt, lässt den Gegenverkehr durch
    let facing = match (a.way == 1, b.way == 1) {
        (true, false) => Duty::Yield,
        (false, true) => Duty::Go,
        _ => first,
    };
    let right = if a.arm == b.arm || at.abs() > 145.0 {
        first
    } else if at.abs() < 35.0 {
        facing
    } else if at > 0.0 {
        Duty::Yield
    } else {
        Duty::Go
    };
    match n.rule {
        Rule::Lights if x.phase != y.phase => Duty::Go,
        Rule::Lights => facing,
        Rule::Stop => Duty::Order,
        Rule::Priority if (x.rank - y.rank).abs() >= 1.0 => {
            if x.rank < y.rank {
                Duty::Yield
            } else {
                Duty::Go
            }
        }
        _ => right,
    }
}
/// Wer zusammen Grün hat: Arme, die sich gegenüberliegen
fn phases(net: &mut Net, k: usize) {
    let n = &mut net.nodes[k];
    let mut left: Vec<usize> = (0..n.arms.len()).collect();
    let mut phase = 0;
    while !left.is_empty() {
        let a = left.remove(0);
        n.arms[a].phase = phase;
        let at = left.iter().position(|b| side(&n.arms[a], &n.arms[*b]).abs() < 35.0);
        if let Some(b) = at.map(|i| left.remove(i)) {
            n.arms[b].phase = phase;
        }
        phase += 1;
    }
    // Auf einer Straße ohne Querstraße hat dazwischen niemand Grün: Zeit für Leute zu Fuß
    n.phases = phase.max(2);
}
pub(super) fn foes(net: &mut Net, k: usize) {
    phases(net, k);
    let mut ways = vec![];
    for (arm, a) in net.nodes[k].arms.iter().enumerate() {
        for lane in &a.into {
            for link in &net.links[*lane as usize].next {
                if let LinkKind::Turn { way, .. } = net.links[*link as usize].kind {
                    ways.push(Way { link: *link, lane: *lane, arm, way });
                }
            }
        }
    }
    let lines: Vec<Vec<_>> = ways.iter().map(|w| net.links[w.link as usize].path.every(1.5).collect()).collect();
    for (i, a) in ways.iter().enumerate() {
        let mut all = vec![];
        for (j, b) in ways.iter().enumerate().filter(|(j, _)| *j != i) {
            let (mut mine, mut theirs) = ([f32::MAX, f32::MIN], [f32::MAX, f32::MIN]);
            for (s, p) in &lines[i] {
                for (t, q) in &lines[j] {
                    if p.xz().distance_squared(q.xz()) < WIDE * WIDE {
                        mine = [mine[0].min(*s), mine[1].max(*s)];
                        theirs = [theirs[0].min(*t), theirs[1].max(*t)];
                    }
                }
            }
            if mine[0] <= mine[1] {
                all.push(Foe { link: b.link, from: b.lane, mine, theirs, duty: duty(net, k, a, b) });
            }
        }
        net.links[a.link as usize].foes = all;
    }
}
