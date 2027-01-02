use super::state::{Profile, Source};
use crate::{
    named::Named,
    theme::{self, icons},
};
use egui::{Label, RichText, Role, Sense, Ui};
use skald_profile::{Cause, steady};

const SHOWN: usize = 2;

pub fn causes(p: &Profile) -> (String, Vec<Cause>) {
    if let Some(k) = p.why() {
        let mut all: Vec<Cause> = k.causes.iter().take(SHOWN).cloned().collect();
        let file = matches!(p.source, Source::File(_));
        for c in all.iter_mut().filter(|c| c.id == "outside" && !file) {
            c.text = "Nothing in the game was slower. The editor around it, another program or the operating \
                      system took the time"
                .into();
        }
        let title = format!("Frame {} took {:.1} ms, usually {:.1} ms", k.frame.nr, k.frame.ms, k.usual_ms);
        return (title, all);
    }
    let played = p.shown().frames.last().is_some_and(|f| !f.scene.is_empty());
    if p.pick.is_some() || !played {
        return Default::default();
    }
    let mut all = steady(p.listed().into_iter(), p.target_ms());
    all.truncate(SHOWN);
    ("In every frame".into(), all)
}
pub fn ui(ui: &mut Ui, p: &Profile) -> Option<String> {
    let (title, all) = causes(p);
    if all.is_empty() {
        return None;
    }
    let mut go = None;
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let title = RichText::new(format!("{}  {title}", icons::WARNING_CIRCLE)).size(12.0).color(theme::warn());
            ui.label(title);
            for c in &all {
                let text = RichText::new(&c.text).size(12.0).color(theme::bright());
                match c.at {
                    Some(at) => {
                        let r = ui.add(Label::new(text.underline()).wrap().sense(Sense::click()));
                        r.named(Role::Link, &c.text);
                        if r.on_hover_text(format!("Open {at}")).clicked() {
                            go = Some(at.to_string());
                        }
                    }
                    None => {
                        ui.add(Label::new(text).wrap());
                    }
                }
                ui.add(Label::new(RichText::new(&c.help).size(11.5).color(theme::weak())).wrap());
            }
        });
    });
    ui.add_space(3.0);
    go
}
