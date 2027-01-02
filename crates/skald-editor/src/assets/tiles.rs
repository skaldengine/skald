use super::{
    order::Order,
    work::{Assets, Hit},
};
use crate::{
    asset::AssetKind,
    named::Named,
    pictures::fit,
    projects::settings::note,
    theme::{self, icons, widgets},
};
use egui::{Align2, Button, CornerRadius, FontId, Frame, Margin, OpenUrl, Role, Sense, Stroke, StrokeKind, Ui, vec2};
use std::path::Path;

const WIDE: f32 = 150.0;
const GAP: f32 = 8.0;
const EDGE: u32 = 256;

fn icon(kind: &str) -> &'static str {
    match kind {
        "surface" => AssetKind::Material.icon(),
        "sky" => AssetKind::Sky.icon(),
        _ => AssetKind::Model.icon(),
    }
}
pub fn facts(hit: &Hit) -> String {
    let mut out = vec![];
    if hit.triangles > 0 {
        out.push(format!("{} triangles", hit.triangles));
    }
    let metres: Vec<String> = hit.metres.iter().map(|m| format!("{m}")).collect();
    if !metres.is_empty() {
        out.push(format!("{} m", metres.join(" × ")));
    }
    out.join(", ")
}

impl Assets {
    pub fn tiles(&mut self, ui: &mut Ui, all: &[Hit]) {
        let wide = ui.available_width();
        let across = (((wide + GAP) / (WIDE + GAP)) as usize).max(1);
        let each = (wide - GAP * (across - 1) as f32) / across as f32;
        for row in all.chunks(across) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for hit in row {
                    ui.vertical(|ui| {
                        ui.set_width(each);
                        self.tile(ui, hit, each);
                    });
                }
            });
            if let Some(hit) = row.iter().find(|h| h.name == self.chosen) {
                self.card(ui, hit);
            }
            ui.add_space(GAP);
        }
    }
    fn tile(&mut self, ui: &mut Ui, hit: &Hit, wide: f32) {
        ui.spacing_mut().item_spacing.y = 3.0;
        let on = self.chosen == hit.name;
        let (r, resp) = ui.allocate_exact_size(vec2(wide, wide * 0.75), Sense::click());
        resp.named(Role::Cell, &hit.title).on(on);
        if ui.is_rect_visible(r) {
            let g = ui.painter().clone();
            g.rect_filled(r, CornerRadius::same(6), if resp.hovered() { theme::hover() } else { theme::raised() });
            let picture = Some(&hit.picture).filter(|p| !p.is_empty());
            match picture.and_then(|p| self.pictures.get(ui.ctx(), Path::new(p), EDGE)) {
                Some(t) => {
                    fit(ui, &t, r.shrink(4.0));
                }
                None => {
                    let font = FontId::proportional(wide * 0.3);
                    g.text(r.center(), Align2::CENTER_CENTER, icon(&hit.kind), font, theme::edge());
                }
            }
            if on || resp.hovered() {
                let ink = if on { theme::accent() } else { theme::accent_dim() };
                g.rect_stroke(r, 6.0, Stroke::new(1.0, ink), StrokeKind::Inside);
            }
        }
        if resp.clicked() {
            self.chosen = if on { String::new() } else { hit.name.clone() };
        }
        let title = widgets::cut(ui, &hit.title, 12.0, theme::text(), wide);
        let (line, _) = ui.allocate_exact_size(vec2(wide, 16.0), Sense::hover());
        ui.painter().galley(line.min, title, theme::text());
        let there = !hit.in_game.is_empty();
        let text = if there { format!("{} In the game", icons::CHECK) } else { format!("{} Take it", icons::PLUS) };
        let take = ui.add_enabled(!there && !self.is_busy(), Button::new(text).truncate());
        take.named(Role::Button, &format!("{} {}", if there { "In the game:" } else { "Take" }, hit.title));
        if take.clicked() {
            self.take(Order::Add { hit: hit.clone(), size: self.size, name: None });
        }
    }
    fn card(&mut self, ui: &mut Ui, hit: &Hit) {
        ui.add_space(4.0);
        let frame = Frame::new().fill(theme::well()).corner_radius(8).inner_margin(Margin::same(8));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(theme::strong(&hit.title).size(13.0).color(theme::bright()));
            if !hit.about.is_empty() {
                note(ui, theme::text(), &hit.about);
            }
            let by = if hit.by.is_empty() { String::new() } else { format!("By {}. ", hit.by.join(", ")) };
            note(ui, theme::text(), &format!("{by}CC0: free for every use, also in games that are sold"));
            let facts = facts(hit);
            if !facts.is_empty() {
                note(ui, theme::weak(), &facts);
            }
            if !hit.in_game.is_empty() {
                note(ui, theme::good(), &format!("In the game as {}", hit.in_game));
                let text = format!("Load it again with pictures of {}", self.size);
                if ui.add_enabled(!self.is_busy(), Button::new(text)).clicked() {
                    let name = Some(hit.in_game.clone());
                    self.take(Order::Add { hit: hit.clone(), size: self.size, name });
                }
            }
            if ui.link("Look at it on polyhaven.com").clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(format!("https://polyhaven.com/a/{}", hit.name)));
            }
        });
    }
}
