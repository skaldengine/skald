use crate::{
    buttons::{Context, Target, targets},
    editor::Cx,
    fuzzy,
    named::Named,
    prompt::Prompt,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Align2, Color32, ComboBox, FontId, Rect, Sense, Stroke, StrokeKind, Ui, vec2};

#[derive(Default)]
pub struct Shortcuts {
    search: String,
    window: Option<Context>,
}
impl Shortcuts {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add_space(4.0);
        profile(ui, cx);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label("Window");
            let title = |w: Option<Context>| w.map_or("All", Context::title);
            let list = ComboBox::from_id_salt("window").width(150.0).selected_text(title(self.window));
            let list = list.icon(widgets::caret).show_ui(ui, |ui| {
                for w in std::iter::once(None).chain(Context::ALL.map(Some)) {
                    ui.selectable_value(&mut self.window, w, title(w));
                }
            });
            list.response.named(egui::Role::ComboBox, "Window");
        });
        ui.add_space(4.0);
        widgets::search(ui, &mut self.search, "Search the commands");
        ui.add_space(4.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        let here = |t: &Target| self.window.is_none_or(|w| cx.ed.keys.chords(t.id()).any(|(c, _)| c == w));
        let all: Vec<Target> =
            targets().filter(|t| fuzzy::score(&self.search, t.title()).is_some()).filter(here).collect();
        for (nr, t) in all.into_iter().enumerate() {
            row(ui, cx, t, nr);
        }
    }
}
fn profile(ui: &mut Ui, cx: &mut Cx) {
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label("Profile");
        let now = cx.ed.keys.profile_id().to_string();
        let list = ComboBox::from_id_salt("profile").width(150.0).selected_text(cx.ed.keys.profile_title());
        let picked = list.icon(widgets::caret).show_ui(ui, |ui| {
            let mut picked = None;
            for (id, title) in cx.ed.keys.profiles() {
                if ui.selectable_label(id == now, title).clicked() {
                    picked = Some(id);
                }
            }
            picked
        });
        picked.response.named(egui::Role::ComboBox, "Profile");
        if let Some(id) = picked.inner.flatten() {
            cx.ed.keys.choose(&id);
        }
        if ui.button("Save as …").on_hover_text("A profile of your own, for every project").clicked() {
            let hint = "All shortcuts as they are now, for every project";
            cx.ed.prompt = Some(Prompt::new("Save the shortcuts", hint, "", |cx, title| {
                if let Err(e) = cx.ed.keys.save_as(title) {
                    cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }));
        }
    });
}
fn row(ui: &mut Ui, cx: &mut Cx, t: Target, nr: usize) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::click());
    let waiting = cx.ed.keys.waiting == Some(t.id());
    let fill = match (waiting, resp.hovered(), nr % 2) {
        (true, ..) => theme::select(),
        (_, true, _) => theme::hover(),
        (.., 1) => theme::stripe(),
        _ => Color32::TRANSPARENT,
    };
    let (g, left) = (ui.painter(), Align2::LEFT_CENTER);
    g.rect_filled(r, theme::ROUND, fill);
    g.text(r.left_center() + vec2(10.0, 0.0), left, t.icon(), FontId::proportional(14.0), theme::weak());
    g.text(r.left_center() + vec2(34.0, 0.0), left, t.title(), FontId::proportional(12.5), theme::text());
    let mut right = r.right() - 28.0;
    if waiting {
        cap(ui, r, &mut right, "Press a key …", theme::accent());
    }
    let mut chords: Vec<(Context, String)> =
        cx.ed.keys.chords(t.id()).filter(|_| !waiting).map(|(w, c)| (w, c.name())).collect();
    chords.reverse();
    let mut texts = vec![];
    for (window, name) in chords {
        let text = if window == Context::Global { name } else { format!("{}: {name}", window.title()) };
        cap(ui, r, &mut right, &text, theme::bright());
        texts.insert(0, text);
    }
    let keys = if waiting { "Press a key …".into() } else { texts.join(", ") };
    resp.named(egui::Role::Row, t.title()).holds(&keys);
    let own = cx.ed.keys.is_own(t.id());
    let back = r.with_min_x(r.right() - 24.0);
    let b = ui.interact(back, ui.scope_id().with((t.id(), "back")), Sense::click());
    b.named(egui::Role::Button, &format!("Usual keys of {}", t.title()));
    if own {
        let font = FontId::proportional(12.5);
        ui.painter().text(back.center(), Align2::CENTER_CENTER, icons::ARROW_U_UP_LEFT, font, theme::weak());
    }
    if own && b.on_hover_text("Back to the shortcut of the profile").clicked() {
        cx.ed.keys.set(t.id(), None);
    } else if resp.on_hover_text("Click, then press the new shortcut. Escape keeps the old one").clicked() {
        cx.ed.keys.waiting = if waiting { None } else { Some(t.id()) };
    }
}
fn cap(ui: &Ui, r: Rect, right: &mut f32, text: &str, ink: Color32) {
    let g = ui.painter();
    let job = g.layout_no_wrap(text.into(), FontId::proportional(11.5), ink);
    let size = job.size() + vec2(12.0, 4.0);
    let k = Align2::RIGHT_CENTER.anchor_size(egui::pos2(*right, r.center().y), size);
    g.rect(k, 4.0, theme::well(), Stroke::new(1.0, theme::edge()), StrokeKind::Inside);
    g.galley(k.min + vec2(6.0, 2.0), job, ink);
    *right = k.left() - 4.0;
}
