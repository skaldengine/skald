//! Vor und auf der Kreuzung: Ampel, Vorfahrt, und ob dahinter Platz ist.
use super::{
    agent::{Agent, NONE},
    cross::{Duty, Foe},
    desc::Rule,
    flow::Flow,
    lights::Light,
    net::{Link, LinkKind},
};

/// So viel Zeit lässt er zwischen sich und dem, der Vorfahrt hat, s
const SURE: f32 = 1.2;
/// Früher muss er nicht hinsehen, m
const SOON: f32 = 25.0;
/// Weiter weg kommt keiner rechtzeitig, m
const FAR: f32 = 110.0;
/// So nah an der Linie entscheidet er sich, m
const NEAR: f32 = 5.0;
/// So lange wartet er auf jemanden, der selbst nur wartet, s
const PATIENCE: f32 = 2.5;

impl Flow {
    /// Fährt er jetzt über die Kreuzung vor ihm? Wer sich einmal entschieden hat, zögert nicht mehr, außer etwas hält
    /// ihn an der Linie fest
    pub(super) fn goes(&self, i: usize, gate: Option<(f32, f32)>) -> bool {
        let a = &self.agents[i];
        let link = &self.net.links[a.link as usize];
        let front = link.path.len - a.s - self.kind(a).long;
        let near = link.lane() && a.next != NONE && front < (a.v * 1.5).max(NEAR);
        let held = a.v < 0.1 && gate.is_some_and(|g| g.0 < 3.5);
        near && !held && (a.goes || gate.is_none_or(|g| g.0 > front + 1.5))
    }
    /// Wo er wegen der Kreuzung halten muss: Meter bis dorthin und das Tempo dessen, dem er folgt
    pub(super) fn gate(&self, i: usize) -> Option<(f32, f32)> {
        let a = &self.agents[i];
        let (net, long) = (&*self.net, self.kind(a).long);
        let link = &net.links[a.link as usize];
        if !link.lane() {
            return self.beside(i, a, link, a.s);
        }
        let front = link.path.len - a.s - long;
        if a.next == NONE {
            return Some((front + 1.0, 0.0));
        }
        let turn = &net.links[a.next as usize];
        let LinkKind::Turn { node, from, .. } = turn.kind else { return None };
        let before = a.s - link.path.len;
        // Mit der Nase schon darauf: Zurück kann er nicht mehr
        if front < 0.0 {
            return self.beside(i, a, turn, before);
        }
        let gentle = a.v * a.v / 5.0;
        if front > gentle + SOON {
            return None;
        }
        let late = a.v * a.v / 11.0 > front;
        let n = &net.nodes[node as usize];
        let halt = Some((front + 1.0, 0.0));
        if n.rule == Rule::Lights {
            match n.light(node as usize, from as usize, self.now) {
                Light::Red if !late => return halt,
                Light::Yellow if gentle < front => return halt,
                _ => (),
            }
        }
        if late || a.goes {
            return self.beside(i, a, turn, before);
        }
        let stopped = a.wait > 0.4 && front < 4.0;
        if n.rule == Rule::Stop && !stopped
            || n.arms.len() > 2 && self.full(a, turn)
            || turn.foes.iter().any(|f| self.first(i, a, f, front))
        {
            return halt;
        }
        self.beside(i, a, turn, before)
    }
    /// Hinter der Kreuzung steht noch jemand: Wer jetzt fährt, versperrt sie
    fn full(&self, a: &Agent, turn: &Link) -> bool {
        let Some(to) = turn.next.first() else { return false };
        let need = self.kind(a).long * 2.0 + 1.5;
        self.on(*to).next().is_some_and(|(_, b)| b.v < 1.0 && b.s - self.kind(b).long < need)
    }
    /// Muss er den anderen auf dem Weg `f` vorlassen? `front`: Meter bis zur Haltelinie
    fn first(&self, i: usize, a: &Agent, f: &Foe, front: f32) -> bool {
        if f.duty == Duty::Behind {
            return false;
        }
        let long = self.kind(a).long;
        // Wer schon auf der Kreuzung ist, räumt sie erst
        let here = (front + f.mine[0]) / a.v.max(3.0);
        for (_, b) in self.on(f.link) {
            let left = f.theirs[1] + self.kind(b).long - b.s;
            let stuck = a.wait > 8.0 && b.v < 0.1;
            if left > 0.0 && left / b.v.max(1.5) > here - 0.3 && !stuck {
                return true;
            }
        }
        if f.duty == Duty::Go {
            return false;
        }
        // Bis dahin ist er selbst wieder herunter
        let gone = (front + f.mine[1] + long * 2.0) / (a.v * 0.5 + 4.0);
        let len = self.net.links[f.from as usize].path.len;
        for (j, b) in self.on(f.from).rev() {
            let far = (len - b.s - self.kind(b).long).max(0.0);
            if far > FAR {
                break;
            }
            let waits = b.v < 0.3 && far < 5.0;
            if b.next != f.link {
                if waits {
                    break;
                }
                continue;
            }
            let mine = (a.wait, j) > (b.wait, i);
            let blocks = match f.duty {
                _ if b.goes => true,
                Duty::Order => waits && b.wait > 0.4 && !mine,
                _ if waits && a.wait > PATIENCE && mine => false,
                _ => (far + f.theirs[0]) / b.v.max(3.0) < gone + SURE,
            };
            if blocks {
                return true;
            }
            // An dem, der an der Linie steht, kommt von hinten keiner vorbei
            if waits {
                break;
            }
        }
        false
    }
    /// Auf dem Weg über die Kreuzung: Wer von derselben Spur woandershin abbiegt, ist anfangs noch vor ihm, und wer quer
    /// darin steht, versperrt sie. `at`: seine Mitte auf diesem Weg, davor negativ
    fn beside(&self, i: usize, a: &Agent, turn: &Link, at: f32) -> Option<(f32, f32)> {
        let long = self.kind(a).long;
        let mut out: Option<(f32, f32)> = None;
        for f in &turn.foes {
            for (j, b) in self.on(f.link) {
                let half = self.kind(b).long;
                if b.s - half > f.theirs[1] {
                    continue;
                }
                let gap = if f.duty == Duty::Behind {
                    // Ist er auf seinem Weg weiter als ich auf meinem?
                    if (b.s, j) <= (at, i) {
                        continue;
                    }
                    (b.s - at - half - long, b.v)
                } else {
                    let inside = b.s + half > f.theirs[0];
                    let past = at + long > f.mine[0];
                    if !inside || past || a.wait > 6.0 {
                        continue;
                    }
                    (f.mine[0] - at - long + 1.0, 0.0)
                };
                if out.is_none_or(|o| gap.0 < o.0) {
                    out = Some(gap);
                }
            }
        }
        out
    }
}
