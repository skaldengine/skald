use crate::{
    editor::Cx,
    named::Named,
    panel::{self, PanelInfo, TOPICS},
    shell::Order,
    theme::{self, widgets},
};
use egui::{Align2, FontId, Key, Popup, PopupCloseBehavior, Response, RichText, Role, Sense, Ui, vec2};

const WIDE: f32 = 208.0;
const GAP: f32 = 10.0;
const COLUMNS: usize = 3;
pub const ROOM: f32 = COLUMNS as f32 * (WIDE + GAP) - GAP;

pub(super) fn popup(b: &Response, cx: &mut Cx, beside: &str) {
    let id = b.id.with("search");
    if b.clicked() {
        b.ctx.data_mut(|d| d.remove::<String>(id));
    }
    let popup = Popup::menu(b).width(ROOM).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    popup.show(|ui| {
        ui.named(Role::Menu, "Panels");
        let old: Option<String> = ui.data(|d| d.get_temp(id));
        let mut search = old.clone().unwrap_or_default();
        let field = widgets::field(ui, &mut search, "Which panel? For example light, sound or menu");
        if old.is_none() {
            field.request_focus();
        }
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(4.0);
        let hit = grid(ui, cx, &search);
        let hit = hit.or_else(|| first(&search).filter(|_| enter));
        ui.data_mut(|d| d.insert_temp(id, search));
        if let Some(hit) = hit {
            cx.ed.order(Order::Beside(hit.into(), beside.into()));
            ui.close();
        }
    });
}
pub fn grid(ui: &mut Ui, cx: &Cx, search: &str) -> Option<&'static str> {
    let mut chosen = None;
    let fits = |t: &usize| TOPICS[*t].1.iter().any(|p| is_hit(search, p.0, p.1));
    let (editor, topics) = TOPICS.split_last()?;
    let all: Vec<usize> = (0..topics.len()).filter(fits).collect();
    ui.spacing_mut().item_spacing = vec2(GAP, 0.0);
    for row in all.chunks(COLUMNS) {
        ui.horizontal_top(|ui| {
            for t in row {
                let (title, panels) = topics[*t];
                ui.vertical(|ui| {
                    ui.set_width(WIDE);
                    head(ui, title);
                    for p in panels.iter().filter(|p| is_hit(search, p.0, p.1)).filter_map(|p| panel::find(p.0)) {
                        chosen = line(ui, cx, p).then_some(p.id).or(chosen);
                    }
                });
            }
        });
        ui.add_space(8.0);
    }
    let rest: Vec<&PanelInfo> =
        editor.1.iter().filter(|p| is_hit(search, p.0, p.1)).filter_map(|p| panel::find(p.0)).collect();
    if !rest.is_empty() {
        head(ui, editor.0);
        ui.horizontal(|ui| {
            for p in &rest {
                ui.scope(|ui| {
                    ui.set_width(WIDE);
                    chosen = line(ui, cx, p).then_some(p.id).or(chosen);
                });
            }
        });
    } else if all.is_empty() {
        ui.label(RichText::new("No panel is called like this").color(theme::weak()));
    }
    chosen
}
fn head(ui: &mut Ui, title: &str) {
    let (r, resp) = ui.allocate_exact_size(vec2(WIDE, 22.0), Sense::hover());
    resp.says(title);
    let at = r.left_center() + vec2(8.0, 0.0);
    ui.painter().text(at, Align2::LEFT_CENTER, title, FontId::proportional(12.0), theme::weak());
}
fn line(ui: &mut Ui, cx: &Cx, p: &PanelInfo) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(WIDE, 27.0), Sense::click());
    let open = cx.ed.show.is_open(p.id);
    resp.named(Role::Button, p.title).on(open);
    if resp.hovered() {
        ui.painter().rect_filled(r, theme::ROUND, theme::raised());
    }
    let (g, left) = (ui.painter(), Align2::LEFT_CENTER);
    let ink = if open { theme::weak() } else { theme::text() };
    let middle = Align2::CENTER_CENTER;
    g.text(r.left_center() + vec2(16.0, 0.0), middle, p.icon, FontId::proportional(15.0), theme::weak());
    g.text(r.left_center() + vec2(33.0, 0.0), left, p.title, FontId::proportional(13.0), ink);
    if open {
        let at = r.right_center() - vec2(8.0, 0.0);
        g.text(at, Align2::RIGHT_CENTER, "open", FontId::proportional(11.5), theme::faint());
    }
    resp.on_hover_text(p.help).clicked()
}
fn is_hit(search: &str, id: &str, words: &str) -> bool {
    let Some(p) = panel::find(id) else { return false };
    let text = format!("{} {words} {}", p.title, p.help).to_lowercase();
    search.to_lowercase().split_whitespace().all(|w| text.contains(w))
}
fn first(search: &str) -> Option<&'static str> {
    let all = || TOPICS.iter().flat_map(|t| t.1).filter(|p| is_hit(search, p.0, p.1)).map(|p| p.0);
    let low = search.trim().to_lowercase();
    let named = |id: &&'static str| panel::find(id).is_some_and(|p| p.title.to_lowercase().starts_with(&low));
    let told = || TOPICS.iter().flat_map(|t| t.1).find(|p| p.1.split(' ').any(|w| w == low)).map(|p| p.0);
    (!low.is_empty()).then(|| all().find(named).or_else(told).or_else(|| all().next()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_word_finds_the_panel_one_means() {
        for (word, id) in [
            ("light", "environment"),
            ("sound", "sound"),
            ("menu", "screens"),
            ("Insp", "inspector"),
            ("git", "versions"),
            ("quest", "story"),
        ] {
            assert_eq!(first(word), Some(id), "{word}");
        }
        assert_eq!((first(""), first("dinosaur")), (None, None));
    }
}
