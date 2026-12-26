use super::desk::Desk;
use skald_editor::{quality, toast::Tone};
use skald_render::PRESETS;
use std::env::var_os;

pub(super) const SCALE: f32 = 0.75;
const PRESET: &str = "graphics.preset";

impl Desk {
    pub(super) fn draw_as_chosen(&mut self) {
        let Some(s) = &mut self.game else { return };
        let prefs = &mut self.shell.ed.prefs;
        let small = s.e.gpu.limits.is_small() && (!self.shell.fixed || var_os("SKALD_AS").is_some());
        let wish = quality::of(&prefs.quality, small);
        if self.quality == Some(wish) {
            return;
        }
        let first = self.quality.replace(wish).is_none();
        let own = prefs.quality.is_empty() && s.e.a.desk.settings.chosen(PRESET);
        if first && (wish.is_empty() || own) {
            return;
        }
        for g in self.parked.iter().chain([&s.e.game]) {
            g.world.borrow_mut().desk.settings.begin_with(wish);
        }
        s.e.obey(true);
        if wish != PRESETS[0] {
            s.e.r.quality.scale = SCALE;
        }
        self.views.stir(60);
        if prefs.quality.is_empty() && small && !prefs.quality_told {
            prefs.quality_told = true;
            self.shell.ed.toasts.add(Tone::Info, quality::SAID);
        }
    }
}
