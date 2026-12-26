use crate::{named::Named, prefs::Prefs, theme::widgets};
use egui::{ComboBox, Role, Ui};
use skald_render::PRESETS;

pub const SAID: &str = "On this small graphics card the editor draws in low quality. The settings (Ctrl+,) change it";
pub const TIP: &str = "What the editor and Play draw with. By the card: low on a small card in the processor, \
                       otherwise what the game starts with. A finished game chooses for itself";
const BY_CARD: &str = "By the card";

pub fn of(chosen: &str, small: bool) -> &'static str {
    let least = if small { PRESETS[0] } else { "" };
    PRESETS.into_iter().find(|p| *p == chosen).unwrap_or(least)
}
fn title(preset: &str) -> String {
    let mut c = preset.chars();
    c.next().map_or(BY_CARD.into(), |first| first.to_uppercase().chain(c).collect())
}
pub fn choice(ui: &mut Ui, p: &mut Prefs) {
    let shown = title(of(&p.quality, false));
    let list = ComboBox::from_id_salt("quality").width(130.0).selected_text(shown).icon(widgets::caret);
    let list = list.show_ui(ui, |ui| {
        for q in [""].into_iter().chain(PRESETS) {
            ui.selectable_value(&mut p.quality, q.into(), title(q));
        }
    });
    list.response.named(Role::ComboBox, "Quality of the pictures");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_card_begins_low_and_a_chosen_quality_stays() {
        assert_eq!((of("", true), of("", false)), ("low", ""));
        assert_eq!((of("high", true), of("low", false), of("best", true)), ("high", "low", "low"));
    }
    #[test]
    fn every_quality_has_a_title() {
        assert_eq!((title(""), title("medium")), (BY_CARD.into(), "Medium".into()));
    }
}
