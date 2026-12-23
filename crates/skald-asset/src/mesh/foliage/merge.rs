//! Zwei benachbarte Halme oder Blattkarten werden zu einem, der Fläche und Farbe von beiden trägt. Dieselbe Rechnung
//! macht shaders/cluster_grow.slang stufenlos: Dort müssen beide am Wechsel auf dasselbe kommen.
use super::blade::Blade;

/// Verschmilzt je zwei Nachbarn. Welcher von beiden stehen bleibt, entscheidet der Zufall.
pub(super) struct Merger {
    pub seed: u32,
    /// Figuren: Halme, die in die Länge wachsen, zählen mehr
    pub skinned: bool,
}

impl Merger {
    /// Dazu ein Bit für jeden Halm, der verschwindet. Bei mehr als 30 Halmen stimmen die Bits nicht
    pub fn halve(&mut self, all: &[Blade]) -> (Vec<Blade>, u32) {
        let mut lost = 0;
        let made = all.chunks(2).enumerate().map(|(k, c)| {
            let [a, b] = c else { return c[0] };
            let second = self.next() & 1 == 0;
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
        // Sehr breite Halme wachsen auch in die Länge, damit sie Halme bleiben.
        let (limit, mut grown) = (len * 0.4, 0.0);
        if w > limit {
            let s = (w / limit).sqrt();
            m.tip = m.root + (m.tip - m.root) * s;
            w /= s;
            grown = len * (s - 1.0);
        }
        m.width = w;
        // Pelzkragen würden sonst in der Ferne stachelig. Bäume dürfen etwas mehr ausfransen.
        // Stehen die beiden weit auseinander, ist die Pflanze licht: dort fiele ein breiter Halm als Pfeilspitze auf.
        let gap = (k.root + k.tip).distance(o.root + o.tip) * 0.5;
        m.err =
            k.err.max(o.err).max(w * 0.5).max((gap - len * 0.5) * 0.3) + if self.skinned { grown * 0.5 } else { 0.0 };
        m.normal = (k.normal + o.normal).normalize_or(k.normal);
        m.color = mean_color(k, o);
        m
    }
}

/// Die verschwundene Karte geht als Größe in die andere ein
fn cards(k: &Blade, o: &Blade) -> Blade {
    let mut m = *k;
    let len = k.root.distance(k.tip);
    let g = (1.0 + (o.width * o.root.distance(o.tip) / (k.width * len).max(1e-9)).min(1.6)).sqrt();
    let c = (k.root + k.tip) * 0.5;
    (m.root, m.tip, m.width) = (c + (k.root - c) * g, c + (k.tip - c) * g, k.width * g);
    m.err = k.err.max(o.err).max((m.width * len * g).sqrt() * 0.5);
    m.color = mean_color(k, o);
    m
}

fn mean_color(a: &Blade, b: &Blade) -> [[f32; 4]; 2] {
    let mut c = a.color;
    for (c, b) in c.iter_mut().zip(&b.color) {
        // Der vierte Wert (Wind, Stoff) bleibt der des stehengebliebenen Halms
        c.iter_mut().zip(b).take(3).for_each(|(c, b)| *c = (*c + b) * 0.5);
    }
    c
}
