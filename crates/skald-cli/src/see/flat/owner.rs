//! Wem jeder Punkt eines 2D-Bildes gehört: dieselben Bilder in derselben Reihenfolge wie auf der Karte, nur gröber und
//! auf der CPU. So weiß `describe`, was zu sehen ist und wer wen verdeckt.
use glam::Vec2;
use skald_render::{Brush, Camera, FlatView, Pick, Picked, S_ADD, S_DOT, S_MIRROR, S_PLAIN, S_REPEAT, Seen, SpriteGpu};
use std::collections::BTreeMap;

/// Breite des groben Bildes
const WIDE: u32 = 480;
/// Ab dieser Deckkraft verdeckt ein Punkt, was dahinter liegt
const COVER: u8 = 110;

#[derive(Default)]
pub struct Owners {
    pub owner: Vec<u32>,
    /// Höhe des Ausschnitts in Metern
    pub high: f32,
    /// So viele Punkte hätte jedes Ding, wenn nichts davor wäre
    pub whole: BTreeMap<u32, u32>,
    /// Wer die meisten Punkte eines Dings verdeckt
    pub over: BTreeMap<u32, BTreeMap<u32, u32>>,
}

impl Owners {
    /// Anteil eines Dings, der verdeckt ist, wenn `px` davon zu sehen sind, und wer am meisten davor steht
    pub fn hidden(&self, id: u32, px: u32) -> Option<(f32, Option<u32>)> {
        let whole = *self.whole.get(&id)?;
        let by = self.over.get(&id).and_then(|o| o.iter().max_by_key(|o| o.1)).map(|o| *o.0);
        Some((1.0 - px as f32 / whole.max(1) as f32, by))
    }
}
pub fn owners(v: &FlatView, cam: &Camera) -> (Seen, Owners) {
    let size = Vec2::from(v.fit.size);
    let (w, h) = (WIDE, (WIDE as f32 * size.y / size.x).round().max(1.0) as u32);
    let mut o = Owners { owner: vec![0; (w * h) as usize], high: size.y, ..Default::default() };
    let step = size.x / w as f32;
    for r in v.runs.iter().filter(|r| matches!(r.brush, Brush::Plain | Brush::Effect(_))) {
        for i in r.first..r.first + r.count {
            let (s, who) = (&v.sprites[i as usize], v.owner[i as usize]);
            let clear = v.layers.get(s.layer as usize).is_some_and(|l| l.tint[3] < 0.4);
            if s.flags & (S_DOT | S_ADD | S_MIRROR) == 0 && s.tint[3] > 0.4 && s.dissolve < 0.6 && !clear {
                draw(v, s, who, [w, h], step, &mut o);
            }
        }
    }
    let mid = Vec2::new(w as f32, h as f32) * 0.5;
    let far = |i: usize| (Vec2::new((i as u32 % w) as f32, (i as u32 / w) as f32) - mid).length() * step;
    let depth = o.owner.iter().enumerate().map(|(i, o)| if *o == 0 { f32::INFINITY } else { far(i) }).collect();
    let seen = Seen::flat([w, h], size.into(), cam, o.owner.clone(), depth);
    (seen, o)
}
/// Was liegt in diesem Rechteck des fertigen Bildes, und was unter seinem ersten Punkt?
pub fn pick(v: &FlatView, cam: &Camera, p: Pick, size: [u32; 2]) -> Picked {
    let (_, o) = owners(v, cam);
    let high = o.owner.len() / WIDE as usize;
    let at = |q: [f32; 2]| {
        let x = (q[0] / size[0].max(1) as f32 * WIDE as f32) as usize;
        let y = (q[1] / size[1].max(1) as f32 * high as f32) as usize;
        (x.min(WIDE as usize - 1), y.min(high.saturating_sub(1)))
    };
    let who = |x: usize, y: usize| o.owner.get(y * WIDE as usize + x).copied().filter(|i| *i != 0);
    let (a, b) = (at(p.from), at(p.to));
    let mut ids: Vec<u32> = (a.1.min(b.1)..=a.1.max(b.1))
        .flat_map(|y| (a.0.min(b.0)..=a.0.max(b.0)).map(move |x| (x, y)))
        .filter_map(|(x, y)| who(x, y))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    Picked { tag: p.tag, id: who(a.0, a.1), at: None, ids }
}
fn draw(v: &FlatView, s: &SpriteGpu, who: u32, [w, h]: [u32; 2], step: f32, o: &mut Owners) {
    let (ax, ay) = (Vec2::from(s.ax), Vec2::from(s.ay));
    let det = ax.perp_dot(ay);
    if det.abs() < 1e-9 {
        return;
    }
    let mid = Vec2::new(s.pos[0] / step + w as f32 * 0.5, h as f32 * 0.5 - s.pos[1] / step);
    let reach = (ax.abs() + ay.abs()) / step;
    let span = |m: f32, r: f32, n: u32| ((m - r).floor().max(0.0) as u32, (m + r).ceil().clamp(0.0, n as f32) as u32);
    let ((x0, x1), (y0, y1)) = (span(mid.x, reach.x, w), span(mid.y, reach.y, h));
    let art = (s.flags & S_PLAIN == 0).then(|| v.art.get(s.color as usize)).flatten();
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Vec2::new(x as f32 + 0.5 - mid.x, mid.y - y as f32 - 0.5) * step;
            // Stelle im Bild, −1 bis 1
            let (a, b) = (p.perp_dot(ay) / det, ax.perp_dot(p) / det);
            if a.abs() > 1.0 || b.abs() > 1.0 {
                continue;
            }
            if let Some(t) = art {
                let mut u = s.uv[0] + (s.uv[2] - s.uv[0]) * (a * 0.5 + 0.5);
                let mut q = s.uv[1] + (s.uv[3] - s.uv[1]) * (0.5 - b * 0.5);
                if s.flags & S_REPEAT != 0 {
                    u = s.cell[0] + (u - s.cell[0]).rem_euclid((s.cell[2] - s.cell[0]).max(1.0));
                    q = s.cell[1] + (q - s.cell[1]).rem_euclid((s.cell[3] - s.cell[1]).max(1.0));
                }
                let (u, q) = ((u.max(0.0) as u32).min(t.size[0] - 1), (q.max(0.0) as u32).min(t.size[1] - 1));
                if t.color.px[((q * t.size[0] + u) * 4 + 3) as usize] < COVER {
                    continue;
                }
            }
            let place = &mut o.owner[(y * w + x) as usize];
            if *place != who && *place != 0 {
                *o.over.entry(*place).or_default().entry(who).or_default() += 1;
            }
            if *place != who {
                *o.whole.entry(who).or_default() += 1;
            }
            *place = who;
        }
    }
}
