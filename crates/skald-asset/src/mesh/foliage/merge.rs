use super::blade::Blade;

const MOST: f32 = 1.6;
const SLIM: f32 = 0.4;

pub(super) struct Merger {
    pub seed: u32,
    pub skinned: bool,
}

impl Merger {
    pub fn halve(&mut self, all: &[Blade]) -> (Vec<Blade>, u32) {
        let mut lost = 0;
        let made = all.chunks(2).enumerate().map(|(k, c)| {
            let [a, b] = c else { return c[0] };
            let (mut second, large, small) = (self.next() & 1 == 0, a.area().max(b.area()), a.area().min(b.area()));
            if a.card.is_some() && b.card.is_some() && large > small * MOST {
                second = b.area() < a.area();
            }
            lost |= 1u32.wrapping_shl(2 * k as u32 + second as u32);
            let (keep, gone) = if second { (a, b) } else { (b, a) };
            if keep.card.is_some() { cards(keep, gone) } else { self.blades(keep, gone) }
        });
        (made.collect(), lost)
    }

    fn next(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    fn blades(&self, k: &Blade, o: &Blade) -> Blade {
        let mut m = *k;
        let len = k.root.distance(k.tip);
        let mut w = k.width + o.width * o.root.distance(o.tip) / len.max(1e-5);
        let (limit, mut grown) = (len * SLIM, 0.0);
        if w > limit {
            let s = (w / limit).sqrt();
            m.tip = m.root + (m.tip - m.root) * s;
            w /= s;
            grown = len * (s - 1.0);
        }
        m.width = w;
        let gap = (k.root + k.tip).distance(o.root + o.tip) * 0.5;
        m.err =
            k.err.max(o.err).max(w * 0.5).max((gap - len * 0.5) * 0.3) + if self.skinned { grown * 0.5 } else { 0.0 };
        m.normal = (k.normal + o.normal).normalize_or(k.normal);
        m.color = mean_color(k, o);
        m
    }
}

fn cards(k: &Blade, o: &Blade) -> Blade {
    let mut m = *k;
    let more = 1.0 + (o.area() / k.area().max(1e-9)).min(MOST);
    let wide = (k.root.distance(k.tip) * SLIM / k.width.max(1e-9)).clamp(1.0, more);
    let g = (more / wide).sqrt();
    let c = (k.root + k.tip) * 0.5;
    (m.root, m.tip, m.width) = (c + (k.root - c) * g, c + (k.tip - c) * g, k.width * wide * g);
    m.err = k.err.max(o.err).max((m.area() * 2.0).sqrt() * 0.5);
    m.color = mean_color(k, o);
    m
}

fn mean_color(a: &Blade, b: &Blade) -> [[f32; 4]; 2] {
    let mut c = a.color;
    for (c, b) in c.iter_mut().zip(&b.color) {
        c.iter_mut().zip(b).take(3).for_each(|(c, b)| *c = (*c + b) * 0.5);
    }
    c
}
