//! Auflösung nachregeln, damit die Bildrate hält, und Messwerte für das Menü.
use super::Session;
use skald_core::settings::Stats;

/// Anteile, zwischen denen gewechselt wird
const STEPS: [f32; 11] = [0.33, 0.39, 0.45, 0.5, 0.56, 0.62, 0.67, 0.75, 0.85, 0.92, 1.0];
/// So weit über den Anteil der Stufe darf es hinausgehen, wenn die Karte Zeit übrig hat
const MORE: f32 = 1.13;

impl Session {
    /// Bilder je Sekunde, die gehalten werden sollen
    pub(super) fn goal(&self) -> f32 {
        let own = self.e.a.info.fps.max(1) as f32;
        let limit = self.e.game.world.borrow().desk.settings.get("display.fps_limit").num();
        if limit > 0.0 { own.min(limit) } else { own }
    }
    /// Zeit auf der Karte je Bild (ms)
    pub fn budget(&self) -> f32 {
        let i = &self.e.a.info;
        if i.gpu_budget_ms > 0.0 { i.gpu_budget_ms } else { 1000.0 / self.goal() * 0.9 }
    }
    pub(super) fn regulate(&mut self) {
        self.calm += 1;
        if self.calm < 45 {
            return;
        }
        let [real, _, g] = self.meter.avg(30);
        // Eine wenig belastete Karte taktet herunter und braucht dann länger, ohne dass ein Bild ausfällt:
        // erst weniger zeichnen, wenn die Bildrate wirklich leidet und die Karte der Grund dafür ist.
        // Ein schlafender Bildschirm nimmt nur vier Bilder je Sekunde an, daran ändert die Auflösung nichts.
        let late = real > 1000.0 / self.goal() * 1.03;
        let (b, now) = (self.budget(), self.e.r.quality.scale);
        let most = (self.e.a.desk.settings.quality().scale * MORE).min(1.0) + 0.01;
        let i = STEPS.iter().position(|s| *s >= now - 0.01).unwrap_or(STEPS.len() - 1);
        let next = if late && g > b && g > real * 0.5 && i > 0 {
            STEPS[i - 1]
        } else if self.calm > 240
            && i + 1 < STEPS.len()
            && STEPS[i + 1] <= most
            && g * (STEPS[i + 1] / now).powi(2) < b * 0.86
        {
            STEPS[i + 1]
        } else {
            return;
        };
        log::info!(
            "Resolution {:.0} % → {:.0} % (GPU {g:.1} ms, target {b:.1} ms, frame interval {real:.1} ms)",
            now * 100.0,
            next * 100.0
        );
        self.e.r.quality.scale = next;
        self.calm = 0;
    }
    /// Messwerte dahin, wo das Skript sie findet
    pub(super) fn tell(&self) {
        let [real, _, gpu_ms] = self.meter.avg(30);
        let (used, total) = self.e.gpu.memory();
        self.e.game.world.borrow_mut().desk.stats = Stats {
            gpu_ms,
            fps: 1000.0 / real.max(0.1),
            memory: [used as f32 / 1048576.0, total as f32 / 1048576.0],
            render: self.e.r.render_size(),
            output: self.e.size,
        };
    }
}
