//! Schichten: eine Zahl je Zelle, die wächst, vergeht, sich ausbreitet und mit dem Wind zieht.
use crate::{ground::Ground, rule::Formula};
use glam::Vec2;
use serde::Deserialize;
use skald_work::chunks;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    pub start: Formula,
    pub min: f32,
    pub max: f32,
    /// Anteil je Sekunde, logistisch auf `max` zu
    pub grow: f32,
    pub fade: f32,
    /// m² je Sekunde
    pub spread: f32,
    /// Meter je Sekunde bei Windstärke 1
    pub wind: f32,
    pub every: f32,
    pub colors: Vec<[f32; 3]>,
    /// Material, das in einer Fabrik auf dem Boden liegt, wo es davon etwas gibt
    pub look: String,
}
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            start: Formula("0".into()),
            min: 0.0,
            max: 1.0,
            grow: 0.0,
            fade: 0.0,
            spread: 0.0,
            wind: 0.0,
            every: 1.0,
            colors: vec![],
            look: String::new(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Layer {
    pub desc: LayerDesc,
    /// Spalte in der Tabelle der Zellen
    pub col: usize,
    /// Alle so viele Schritte
    pub period: u32,
    /// Regeln ändern sie, darum müssen die Grenzen in jedem Schritt geprüft werden
    pub touched: bool,
}
impl LayerDesc {
    fn still(&self) -> bool {
        self.grow == 0.0 && self.fade == 0.0 && self.spread == 0.0 && self.wind == 0.0
    }
}
impl Layer {
    /// Ein Schritt der Schicht. `sec`: Länge eines Schrittes, `wind`: Richtung mal Stärke
    pub fn step(&self, g: &Ground, v: &mut [f32], tick: u32, sec: f32, wind: Vec2) {
        let d = &self.desc;
        let due = !d.still() && (tick + self.col as u32) % self.period == 0;
        if due {
            let dt = self.period as f32 * sec;
            if d.spread > 0.0 || d.wind > 0.0 {
                self.carry(g, v, dt, wind * d.wind);
            }
            let (keep, top) = (crate::exact::exp(-d.fade * dt), d.max.max(1e-6));
            // Ein Hauch von selbst, sonst wächst aus nichts nie wieder etwas
            let seed = top * 1e-4;
            let push = crate::exact::exp(d.grow * dt);
            chunks(v, 8192, 4, |_, v| {
                for x in v {
                    if d.grow > 0.0 {
                        let p = (*x).max(seed) * push;
                        *x = p / (1.0 + p.min(1e9) / top - p.min(1e9) / (push * top));
                    }
                    *x *= keep;
                }
            });
        }
        if due || self.touched {
            chunks(v, 8192, 4, |_, v| v.iter_mut().for_each(|x| *x = x.max(d.min).min(d.max)));
        }
    }
    /// Ausbreiten und verwehen, in so vielen Teilschritten, wie es stabil bleibt
    fn carry(&self, g: &Ground, v: &mut [f32], dt: f32, wind: Vec2) {
        let k = self.desc.spread * dt / (g.cell * g.cell);
        let c = wind * dt / g.cell;
        let n = (k / 0.2).max(c.abs().max_element() / 0.5).ceil().clamp(1.0, 16.0);
        let (k, c) = ((k / n).min(0.2), (c / n).clamp(Vec2::splat(-0.5), Vec2::splat(0.5)));
        let (w, h) = (g.w, g.h);
        let mut old = v.to_vec();
        for _ in 0..n as usize {
            chunks(v, w, 16_384 / w + 1, |j, row| {
                let line = |j: usize| &old[j * w..(j + 1) * w];
                // Am Rand zählt die Zelle selbst: Dort geht nichts verloren
                let (up, mid, down) = (line(j.saturating_sub(1)), line(j), line((j + 1).min(h - 1)));
                for i in 0..w {
                    let (m, l, r) = (mid[i], mid[i.saturating_sub(1)], mid[(i + 1).min(w - 1)]);
                    let flow = if c.x > 0.0 { (l - m) * c.x } else { (m - r) * c.x }
                        + if c.y > 0.0 { (up[i] - m) * c.y } else { (m - down[i]) * c.y };
                    row[i] = m + k * (l + r + up[i] + down[i] - 4.0 * m) + flow;
                }
            });
            old.copy_from_slice(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layer(d: LayerDesc) -> Layer {
        Layer { desc: d, col: 0, period: 1, touched: false }
    }
    #[test]
    fn spreading_loses_nothing() {
        let g = Ground::new([0.0, 0.0, 80.0, 60.0], 2.0);
        let mut v = vec![0.0; g.cells()];
        v[g.at(40.0, 30.0)] = 100.0;
        let l = layer(LayerDesc { spread: 9.0, max: 1e9, ..Default::default() });
        (0..50).for_each(|t| l.step(&g, &mut v, t, 0.5, Vec2::ZERO));
        assert!((v.iter().sum::<f32>() - 100.0).abs() < 0.01);
        assert!(v[g.at(30.0, 30.0)] > 0.01 && v.iter().all(|x| *x >= 0.0));
    }
    #[test]
    fn growth_is_logistic() {
        let g = Ground::new([0.0, 0.0, 10.0, 10.0], 5.0);
        let mut v = vec![0.1; g.cells()];
        let l = layer(LayerDesc { grow: 0.5, ..Default::default() });
        (0..10).for_each(|t| l.step(&g, &mut v, t, 1.0, Vec2::ZERO));
        let want = 1.0 / (1.0 + 9.0 * (-5.0f32).exp());
        assert!((v[0] - want).abs() < 1e-3, "{} {want}", v[0]);
    }
}
