//! Ein Bauwerk beurteilen, bevor es in einem Spiel steht: was daran in der Luft hängt, wie nah am Bruch es schon heil
//! ist, und was fällt, wenn eine Stütze fehlt. Gerechnet wird wie in `truss`, nur ohne Welt und ohne Schwung.
use super::{
    grip,
    truss::{Hold, SLIM},
};
use glam::Vec3;
use rayon::prelude::*;
use skald_asset::shatter::{
    Shards,
    frame::{Frame, Link, Node, Stress, tied},
};
use std::collections::BTreeMap;

const G: f32 = 9.81;
/// Der Fuß wird in so viele Felder je Richtung geteilt, jedes ist eine Stütze
const FIELDS: f32 = 3.0;
/// Mehr Stützen probiert niemand, die größten zuerst
const PROPS: usize = 12;
/// So oft bricht höchstens noch etwas nach
const WAVES: usize = 60;
/// Wer kein Bauwerk ist, wird wie eines mit diesem Spielraum beurteilt
const MARGIN: f32 = 2.0;

/// Eine Stütze, die jemand wegschlägt
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub at: Vec3,
    pub kg: f32,
    /// Anteil des Übrigen, der danach herunterkommt
    pub falls: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    pub kg: f32,
    /// Stücke, die mit nichts verbunden sind, was steht
    pub hangs: Vec<usize>,
    /// Die am stärksten belasteten Stellen des heilen Bauwerks: Ort und Anteil dessen, was ihr Stoff aushält
    pub weak: Vec<(Vec3, f32)>,
    pub props: Vec<Prop>,
}

/// Was von einem Bauwerk noch da ist
struct Rest<'a> {
    s: &'a Shards,
    least: f32,
    there: Vec<bool>,
    bonds: Vec<u32>,
}
impl Rest<'_> {
    fn nodes(&self) -> Vec<Node> {
        let one = |(p, there): (&skald_asset::shatter::Shard, usize)| Node {
            at: p.mid,
            force: if self.there[there] { Vec3::NEG_Y * G * self.s.weight(there) } else { Vec3::ZERO },
            held: self.there[there] && p.low <= self.s.anchor,
        };
        self.s.pieces.iter().zip(0..).map(one).collect()
    }
    fn links(&self) -> Vec<Link> {
        let one = |k: &u32| {
            let b = &self.s.bonds[*k as usize];
            Link { a: b.a, b: b.b, at: b.at, dir: b.dir, area: b.area.max(self.least) }
        };
        self.bonds.iter().map(one).collect()
    }
    /// Was an nichts hängt, ist fort, und seine Bindungen auch
    fn drop_loose(&mut self) {
        self.there = tied(&self.nodes(), &self.links());
        let Self { s, there, bonds, .. } = self;
        bonds.retain(|k| {
            let b = &s.bonds[*k as usize];
            there[b.a as usize] && there[b.b as usize]
        });
    }
    /// Was jede Bindung trägt, in der Reihenfolge von `bonds`
    fn stress(&self) -> Vec<Stress> {
        let mut f = Frame::new(&self.nodes(), &self.links(), None);
        f.work(usize::MAX);
        (0..self.bonds.len()).map(|k| f.stress(k)).collect()
    }
    fn kg(&self) -> f32 {
        (0..self.there.len()).filter(|k| self.there[*k]).map(|k| self.s.weight(k)).sum()
    }
    /// Nachgeben, bis nichts mehr überlastet ist
    fn settle(&mut self, holds: &[Hold]) {
        for _ in 0..WAVES {
            self.drop_loose();
            let all = self.stress();
            let over: Vec<f32> = self.bonds.iter().zip(&all).map(|(k, s)| holds[*k as usize].strain(s)).collect();
            let most = over.iter().copied().fold(0.0, f32::max);
            if most <= 1.0 {
                return;
            }
            // Im Spiel reißen die am meisten überlasteten zuerst, und dann trägt manche andere weniger
            let mut over = over.into_iter();
            self.bonds.retain(|_| over.next().is_some_and(|x| x < (most * 0.6).max(1.0)));
        }
    }
}

/// `s` in voller Größe, wie es im Modell steht
pub fn judge(s: &Shards) -> Verdict {
    let new =
        |there: Vec<bool>| Rest { s, least: grip(s).least * SLIM, there, bonds: (0..s.bonds.len() as u32).collect() };
    let mut whole = new(vec![true; s.pieces.len()]);
    let kg = whole.kg();
    whole.drop_loose();
    let hangs: Vec<usize> = (0..s.pieces.len()).filter(|k| !whole.there[*k]).collect();
    // Was sonst an der Luft hängt, zählt ab hier nicht mehr
    let stress = whole.stress();
    let mut holds = vec![Hold::default(); s.bonds.len()];
    let mut weak = vec![];
    for (k, x) in whole.bonds.iter().zip(&stress) {
        let b = &s.bonds[*k as usize];
        let own = Hold::of(s, b);
        weak.push((b.at, own.strain(x)));
        holds[*k as usize] = own.at_least(x, s.margin.unwrap_or(MARGIN));
    }
    weak.sort_by(|a, b| b.1.total_cmp(&a.1));
    weak.truncate(5);
    let one = |foot: &Vec<usize>| {
        let mut rest = new(whole.there.clone());
        foot.iter().for_each(|k| rest.there[*k] = false);
        let gone = |k: &u32| {
            let b = &s.bonds[*k as usize];
            [b.a, b.b].iter().any(|p| !rest.there[*p as usize])
        };
        rest.bonds.retain(|k| !gone(k));
        let before = rest.kg();
        rest.settle(&holds);
        let own: f32 = foot.iter().map(|k| s.weight(*k)).sum();
        let at = foot.iter().map(|k| s.pieces[*k].mid * s.weight(*k)).sum::<Vec3>() / own.max(1e-6);
        Prop { at, kg: own, falls: 1.0 - rest.kg() / before.max(1e-6) }
    };
    let mut props: Vec<Prop> = feet(s, &whole).par_iter().map(one).collect();
    props.sort_by(|a, b| b.falls.total_cmp(&a.falls));
    Verdict { kg, hangs, weak, props }
}
/// Die Stücke, die im Boden stehen, nach Feldern des Grundrisses und darin nach Zusammenhang
fn feet(s: &Shards, whole: &Rest) -> Vec<Vec<usize>> {
    let foot: Vec<usize> = (0..s.pieces.len()).filter(|k| whole.there[*k] && s.pieces[*k].low <= s.anchor).collect();
    let mids = foot.iter().map(|k| s.pieces[*k].mid);
    let (low, high) = mids.fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let field = |k: usize| {
        let p = ((s.pieces[k].mid - low) / (high - low).max(Vec3::splat(1e-3)) * FIELDS).min(Vec3::splat(FIELDS - 0.5));
        (p.x as u32, p.z as u32)
    };
    // Kleinste Nummer im selben Feld, mit der ein Stück zusammenhängt
    let mut of: BTreeMap<usize, usize> = foot.iter().map(|k| (*k, *k)).collect();
    for _ in 0..foot.len() {
        let mut moved = false;
        for b in &s.bonds {
            let (a, b) = (b.a as usize, b.b as usize);
            if let (Some(x), Some(y)) = (of.get(&a).copied(), of.get(&b).copied())
                && x != y
                && field(a) == field(b)
            {
                of.extend([(a, x.min(y)), (b, x.min(y))]);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let mut all: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    of.into_iter().for_each(|(k, first)| all.entry(first).or_default().push(k));
    let mut all: Vec<_> = all.into_values().collect();
    let kg = |f: &Vec<usize>| f.iter().map(|k| s.weight(*k)).sum::<f32>();
    all.sort_by(|a, b| kg(b).total_cmp(&kg(a)));
    all.truncate(PROPS);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::shatter::{Bond, Shard};

    fn cube(at: Vec3) -> Shard {
        Shard { mid: at, volume: 1.0, low: at.y - 0.5, ..Default::default() }
    }
    fn bond(p: &[Shard], a: u32, b: u32) -> Bond {
        let (x, y) = (p[a as usize].mid, p[b as usize].mid);
        Bond { a, b, area: 1.0, at: (x + y) * 0.5, dir: (y - x).normalize(), ..Default::default() }
    }
    #[test]
    fn a_gate_needs_both_of_its_posts_and_a_stray_stone_is_found() {
        // Zwei Pfosten aus je drei Würfeln, darauf ein Balken aus sieben, und einer, der schwebt
        let mut p: Vec<Shard> =
            (0..6).map(|k| cube(Vec3::new((k / 3 * 6) as f32, (k % 3) as f32 + 0.5, 0.0))).collect();
        p.extend((0..7).map(|k| cube(Vec3::new(k as f32, 3.5, 0.0))));
        p.push(cube(Vec3::new(3.0, 9.0, 0.0)));
        let ends = [(0, 1), (1, 2), (3, 4), (4, 5), (2, 6), (5, 12)];
        let bonds = ends.into_iter().chain((6..12).map(|k| (k, k + 1))).map(|(a, b)| bond(&p, a, b)).collect();
        let s = Shards {
            strength: 0.2,
            density: 2400.0,
            anchor: 0.06,
            pieces: p,
            bonds,
            margin: Some(2.0),
            ..Default::default()
        };
        let v = judge(&s);
        assert_eq!((v.hangs, v.props.len()), (vec![13], 2));
        assert!((v.kg - 14.0 * 2400.0).abs() < 1.0);
        assert!(v.props.iter().all(|p| p.falls > 0.5 && p.falls <= 1.0), "{:?}", v.props);
        assert!(v.weak.len() == 5 && v.weak[0].1 > v.weak[4].1);
        // Ein Turm steht ohne eine Ecke seines Fußes noch
        let p: Vec<Shard> =
            (0..12).map(|k| cube(Vec3::new((k % 2) as f32, (k / 4) as f32 + 0.5, (k / 2 % 2) as f32))).collect();
        let near = |a: u32, b: u32| p[a as usize].mid.distance(p[b as usize].mid) < 1.1;
        let bonds = (0..12).flat_map(|a| (a + 1..12).map(move |b| (a, b))).filter(|(a, b)| near(*a, *b));
        let bonds = bonds.map(|(a, b)| bond(&p, a, b)).collect();
        let v = judge(&Shards { strength: 1.0, pieces: p.clone(), bonds, ..s });
        assert!(v.hangs.is_empty() && v.props.iter().all(|p| p.falls < 0.1), "{:?}", v.props);
    }
}
