//! Zuläufe und Abflüsse: Quellen aus der Szene und Flüsse, die in ein Becken münden oder dort beginnen.
use super::grid::{DRY, Grid};
use glam::{Vec2, Vec3};
use skald_render::WaterDesc;

#[derive(Clone, Debug)]
pub struct Spring {
    pub name: String,
    pub pos: Vec3,
    pub radius: f32,
    /// Kubikmeter je Sekunde
    pub rate: f32,
    pub vel: Vec2,
}

/// Alles, was in das Becken `d` läuft oder heraus. `all`: alle Gewässer der Szene, für die Flüsse
pub fn collect(d: &WaterDesc, all: &[WaterDesc]) -> Vec<Spring> {
    let own = d.springs.iter().map(|s| Spring {
        name: s.name.clone(),
        pos: s.pos,
        radius: s.radius.max(0.1),
        rate: s.rate,
        vel: Vec2::new(s.vel.x, s.vel.z),
    });
    let mut out: Vec<_> = own.collect();
    let Some((corner, n, cell)) = d.area() else { return out };
    let far = corner + Vec2::new(n[0] as f32, n[1] as f32) * cell;
    let (low, high) = (d.bottom.unwrap_or(d.pos.y - 40.0), d.top.unwrap_or(d.pos.y + 8.0));
    for r in all.iter().filter(|r| r.volume > 0.0 && r.path.len() > 1) {
        let end = |a: [f32; 4], b: [f32; 4], sign: f32| {
            let p = Vec3::new(a[0], a[1], a[2]);
            let at = Vec2::new(p.x, p.z);
            let inside = at.cmpgt(corner).all() && at.cmplt(far).all() && p.y > low && p.y < high;
            let dir = (at - Vec2::new(b[0], b[2])).normalize_or_zero() * sign;
            let s = Spring {
                name: r.name.clone(),
                pos: p,
                radius: (a[3] * 0.35).max(0.3),
                rate: r.volume * sign,
                vel: dir * r.flow,
            };
            inside.then_some(s)
        };
        let l = r.path.len();
        out.extend(end(r.path[l - 1], r.path[l - 2], 1.0));
        out.extend(end(r.path[0], r.path[1], -1.0));
    }
    out
}

impl Spring {
    /// Wasser dazugeben oder wegnehmen
    pub fn pour(&self, g: &mut Grid, dt: f32) {
        if self.rate == 0.0 {
            return;
        }
        let at = Vec2::new(self.pos.x, self.pos.z);
        let r = self.radius.max(g.cell * 0.8);
        let open = |g: &Grid, k: usize| g.bed[k] < self.pos.y + 0.5 && (self.rate > 0.0 || g.h[k] > DRY);
        let list: Vec<usize> = g
            .cells(at - r, at + r)
            .filter(|(i, j)| g.at(*i, *j).distance(at) < r)
            .map(|(i, j)| j * g.nx + i)
            .filter(|k| open(g, *k))
            .collect();
        let dh = self.rate * dt / (list.len().max(1) as f32 * g.cell * g.cell);
        for k in list {
            // Ein Abfluss saugt nur, was über seiner Öffnung steht
            if self.rate < 0.0 && g.level(k) < self.pos.y - self.radius {
                continue;
            }
            let old = g.h[k];
            g.h[k] = (old + dh).max(0.0);
            if dh > 0.0 {
                let part = (dh / g.h[k]).min(1.0);
                g.u[k] += (self.vel.x - g.u[k]) * part;
                g.w[k] += (self.vel.y - g.w[k]) * part;
            }
        }
    }
}
