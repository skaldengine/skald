use super::Session;
use crate::engine::Engine;
use skald_core::ui::{Text, Ui};

const WHITE: [f32; 4] = [0.92, 0.95, 1.0, 1.0];

fn line(ui: &mut Ui, x: f32, y: f32, s: &str, color: [f32; 4], size: f32) {
    ui.text(x, y, s, Text { size, color, shadow: 0.9, ..Default::default() });
}

impl Session {
    pub(super) fn draw_overlay(&mut self) {
        let world = self.e.game.world.clone();
        let ui = &mut world.borrow_mut().ui;
        if self.overlay > 0 {
            self.show_speed(ui);
        }
        if self.overlay > 1 {
            self.show_passes(ui);
        }
        if let Some(s) = stopped(&self.e) {
            line(ui, 24.0, 1050.0, &s, [1.0, 0.8, 0.4, 1.0], 18.0);
        } else if self.halts() {
            line(ui, 24.0, 1050.0, "PAUSED", [1.0, 0.8, 0.4, 1.0], 18.0);
        }
        if self.error.is_some() || self.banner.is_some() {
            self.show_error(ui);
        } else {
            let off = if skald_core::files::finished() { vec![] } else { self.e.game.script.faults() };
            if !off.is_empty() {
                show(ui, "A COMPONENT IS OFF, EVERYTHING ELSE KEEPS RUNNING", &off.join("\n"));
            }
            self.show_note(ui);
        }
    }
    fn show_speed(&self, ui: &mut Ui) {
        let m = self.meter.avg(60);
        let color = if m[2] > self.budget() { [1.0, 0.45, 0.3, 1.0] } else { [0.55, 1.0, 0.65, 1.0] };
        let rate = 1000.0 / m[0].max(0.1);
        line(ui, 24.0, 42.0, &format!("{rate:.0} FRAMES/S   GPU {:.1} MS   CPU {:.1} MS", m[2], m[1]), color, 18.0);
        let ([w, h], [ow, oh]) = (self.e.r.render_size(), self.e.size);
        let (used, total) = self.e.gpu.memory();
        let (used, total) = (used as f32 / 1e9, total as f32 / 1e9);
        line(ui, 24.0, 70.0, &format!("{w}×{h} → {ow}×{oh}   {used:.1} OF {total:.1} GB"), WHITE, 14.0);
    }
    fn show_passes(&self, ui: &mut Ui) {
        let mut t = self.e.timings();
        t.retain(|x| x.1 > 0.15);
        t.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (i, (n, v)) in t.iter().enumerate() {
            line(ui, 24.0, 100.0 + i as f32 * 24.0, &format!("{v:.2}   {n}"), WHITE, 13.0);
        }
    }
    fn show_error(&self, ui: &mut Ui) {
        let Some(e) = self.error.as_ref().or(self.banner.as_ref()) else { return };
        let title = if self.error.is_some() {
            "SCRIPT ERROR, THE GAME IS STOPPED"
        } else {
            "ERROR IN A FILE, THE LAST WORKING STATE KEEPS RUNNING"
        };
        show(ui, title, e);
    }
    fn show_note(&mut self, ui: &mut Ui) {
        let Some((n, t)) = &self.note else { return };
        let a = (5.0 - t.elapsed().as_secs_f32()).clamp(0.0, 1.0);
        let look = Text { size: 15.0, align: 1.0, color: [0.7, 0.9, 1.0, a], shadow: 0.9, ..Default::default() };
        ui.text(ui.width - 30.0, 42.0, n, look);
        if a <= 0.0 {
            self.note = None;
        }
    }
}
#[cfg(feature = "dev")]
fn stopped(e: &Engine) -> Option<String> {
    let s = skald_core::script::debug::stopped().filter(|_| e.is_stopped())?;
    let why = s.text.lines().next().filter(|t| !t.is_empty()).map(|t| format!("   {t}")).unwrap_or_default();
    Some(format!("STOPPED AT {}:{}{why}", s.file, s.line))
}
#[cfg(not(feature = "dev"))]
fn stopped(_: &Engine) -> Option<String> {
    None
}
fn show(ui: &mut Ui, title: &str, text: &str) {
    let rows: Vec<String> = text.lines().flat_map(|l| wrap(l, 110)).take(14).collect();
    let h = 70.0 + rows.len() as f32 * 28.0;
    ui.rect(60.0, 120.0, 1400.0, h, [0.16, 0.02, 0.02, 0.92], 12.0, 0.0);
    let look = Text { size: 20.0, color: [1.0, 0.5, 0.4, 1.0], spacing: 2.0, ..Default::default() };
    ui.text(90.0, 162.0, title, look);
    for (i, r) in rows.iter().enumerate() {
        ui.text(90.0, 198.0 + i as f32 * 28.0, r, Text { size: 15.0, ..Default::default() });
    }
}
fn wrap(s: &str, n: usize) -> Vec<String> {
    s.chars().collect::<Vec<_>>().chunks(n).map(|c| c.iter().collect()).collect()
}
