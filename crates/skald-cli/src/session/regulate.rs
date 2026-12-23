//! Auflösung nachregeln, damit die Bildrate hält, und Messwerte für das Menü.
use super::Session;
use skald_core::settings::Stats;
use std::sync::LazyLock;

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
    /// Zeichnen und Rechnen gleichzeitig, wenn der Prozessor die Bildrate bestimmt. Ist die Karte langsamer, brächte es
    /// nichts, und die Eingabe wartete länger
    pub(super) fn share_out(&mut self) {
        // Zum Vergleichen von Hand: `SKALD_APART=1` immer, `0` nie
        static FIXED: LazyLock<Option<bool>> =
            LazyLock::new(|| std::env::var("SKALD_APART").ok().map(|v| v.trim() != "0"));
        if let Some(on) = *FIXED {
            self.apart = on;
            return;
        }
        let k = 0.05;
        let now = [self.real, self.spent[0] + self.spent[1], self.e.gpu_ms()];
        (0..3).for_each(|i| self.load[i] += (now[i] - self.load[i]) * k);
        self.since += 1;
        if self.since < 60 {
            return;
        }
        let [real, cpu, gpu] = self.load;
        let next = if !self.e.a.desk.settings.get("display.beside").on() {
            false
        } else if self.apart {
            // Nacheinander ginge es jetzt genauso schnell
            !(cpu < gpu * 1.05 || cpu < real * 0.8)
        } else {
            // Ein Bild dauert so lange wie beides zusammen und länger als auf der Karte
            cpu > gpu * 1.15 && cpu > 2.0 && real < cpu * 1.25
        };
        if next != self.apart {
            log::info!(
                "Drawing {} the game (processor {cpu:.1} ms, GPU {gpu:.1} ms)",
                if next { "beside" } else { "after" }
            );
            (self.apart, self.since) = (next, 0);
        }
    }
    /// So lange darf die nächste Eingabe noch warten, wenn nebenher gezeichnet wird
    pub fn slack(&self) -> std::time::Duration {
        self.e.aside.slack(self.lead, self.e.gpu_ms())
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
