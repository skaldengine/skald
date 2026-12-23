//! Baum aus Quadern: findet schnell, welche von vielen Dreiecken oder Dingen für einen Strahl oder Ort in Frage kommen.
use glam::Vec3;

pub type Box3 = (Vec3, Vec3);
/// So viele Blätter hängen höchstens zusammen
const LEAF: usize = 4;

pub struct Bvh {
    nodes: Vec<Node>,
    /// Blätter in der Reihenfolge des Baums
    order: Vec<u32>,
}
struct Node {
    lo: Vec3,
    hi: Vec3,
    /// Blatt: erste Stelle in `order`. Sonst der rechte Zweig, der linke folgt direkt
    at: u32,
    /// Blätter hier, 0 = Zweig
    n: u32,
}

impl Bvh {
    pub fn new(boxes: &[Box3]) -> Self {
        let mut t = Self { nodes: vec![], order: (0..boxes.len() as u32).collect() };
        if !boxes.is_empty() {
            t.split(boxes, 0, boxes.len());
        }
        t
    }
    fn split(&mut self, b: &[Box3], from: usize, to: usize) {
        let part = &mut self.order[from..to];
        let (mut lo, mut hi, mut a, mut z) = (Vec3::MAX, Vec3::MIN, Vec3::MAX, Vec3::MIN);
        for i in part.iter() {
            let (l, h) = b[*i as usize];
            (lo, hi, a, z) = (lo.min(l), hi.max(h), a.min(l + h), z.max(l + h));
        }
        let k = self.nodes.len();
        self.nodes.push(Node { lo, hi, at: from as u32, n: (to - from) as u32 });
        if to - from <= LEAF {
            return;
        }
        let axis = (z - a).max_position();
        let mid = part.len() / 2;
        part.select_nth_unstable_by(mid, |x, y| {
            let c = |i: u32| b[i as usize].0[axis] + b[i as usize].1[axis];
            c(*x).total_cmp(&c(*y)).then(x.cmp(y))
        });
        self.split(b, from, from + mid);
        self.nodes[k].at = self.nodes.len() as u32;
        self.nodes[k].n = 0;
        self.split(b, from + mid, to);
    }
    /// Jeder Zweig, für den `cost` einen Wert liefert, wird besucht, der kleinere zuerst. `leaf` sieht die Blätter darin.
    pub fn visit(&self, cost: impl Fn(Vec3, Vec3) -> Option<f32>, mut leaf: impl FnMut(u32)) {
        let mut open = [0u32; 96];
        let mut n = (!self.nodes.is_empty()) as usize;
        while n > 0 {
            n -= 1;
            let k = open[n] as usize;
            let node = &self.nodes[k];
            // Seit dem Vormerken kann ein näherer Treffer dazugekommen sein
            if cost(node.lo, node.hi).is_none() {
                continue;
            }
            if node.n > 0 {
                self.order[node.at as usize..][..node.n as usize].iter().for_each(|i| leaf(*i));
                continue;
            }
            let of = |i: u32| cost(self.nodes[i as usize].lo, self.nodes[i as usize].hi).map(|c| (c, i));
            let (a, b) = (of(k as u32 + 1), of(node.at));
            let (first, second) = match (a, b) {
                (Some(a), Some(b)) if b.0 < a.0 => (Some(b), Some(a)),
                p => p,
            };
            for (_, i) in second.into_iter().chain(first) {
                open[n] = i;
                n += 1;
            }
        }
    }
}
/// Eintritt eines Strahls in einen Quader, `back` = 1 / Richtung
pub fn enter(o: Vec3, back: Vec3, max: f32, lo: Vec3, hi: Vec3) -> Option<f32> {
    let (a, b) = ((lo - o) * back, (hi - o) * back);
    // NaN entsteht, wenn der Strahl in der Seitenfläche liegt: dann zählt diese Achse nicht
    let near = Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)).max_element().max(0.0);
    let far = Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)).min_element().min(max);
    (near <= far * 1.000_01 + 1e-6).then_some(near)
}
