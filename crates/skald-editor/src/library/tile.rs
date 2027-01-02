use super::{
    Entry,
    cards::{Card, last},
    carry, deed, menu,
};
use crate::named::Named;
use crate::{
    asset::AssetKind,
    drag::{self, Load},
    editor::Cx,
    files::size_text,
    theme::{self, icons, widgets},
    viewport,
};
use egui::{
    Align2, Area, Color32, CornerRadius, FontId, Id, LayerId, Order, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};
use skald_edit::Shelf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Did {
    Nothing,
    Click,
    Over,
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, c: &Card, size: Vec2, on: bool) -> Did {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    resp.named(egui::Role::Cell, &c.name).on(on);
    let pack = c.pack().filter(|_| !c.folder);
    if let Some(pack) = pack {
        resp.holds(pack);
    }
    if !ui.is_rect_visible(r) {
        return Did::Nothing;
    }
    let hot = resp.hovered() || resp.dragged();
    let g = ui.painter().clone();
    g.rect_filled(r, 9.0, if hot { theme::hover() } else { theme::raised() });
    let pic = Rect::from_min_size(r.min, vec2(r.width(), r.width())).shrink(1.0);
    match &c.entry {
        Some(e) => picture(ui, cx, e, pic),
        None => sign(ui, c, pic),
    }
    if let Some(pack) = pack {
        badge(ui, pack, pic);
    }
    let name = Rect::from_min_max(pos2(r.left(), pic.bottom()), r.max).shrink2(vec2(7.0, 0.0));
    let ink = if hot { theme::bright() } else { theme::text() };
    g.text(name.left_center(), Align2::LEFT_CENTER, c.icon(), FontId::proportional(12.0), theme::faint());
    let text = fitting(ui, &c.name, name.width() - 17.0);
    g.text(name.left_center() + vec2(17.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(11.5), ink);
    if hot || on {
        let ink = if on { theme::accent() } else { theme::accent_dim() };
        g.rect_stroke(r, 9.0, Stroke::new(if on { 2.0 } else { 1.0 }, ink), StrokeKind::Inside);
    }
    if resp.drag_started() {
        drag::start(ui.ctx(), carry::load(cx, c));
    }
    if resp.double_clicked() {
        match &c.entry {
            Some(e) => menu::run(cx, &e.asset),
            None => deed::open(cx, c),
        }
    }
    if resp.secondary_clicked() && !cx.ed.library.desk.has(c) {
        cx.ed.library.desk.picked = vec![c.clone()];
    }
    resp.context_menu(|ui| menu::ui(ui, cx, c));
    if let Some(dir) = c.path.as_deref().filter(|_| c.folder)
        && carry::target(ui, cx, r, dir)
    {
        return Did::Over;
    }
    let hit = resp.clicked();
    if drag::held(ui.ctx()).is_none() {
        resp.on_hover_ui(|ui| match &c.entry {
            Some(e) => facts(ui, cx, e),
            None => about(ui, c),
        });
    }
    if hit { Did::Click } else { Did::Nothing }
}
fn sign(ui: &Ui, c: &Card, r: Rect) {
    ui.painter().rect_filled(r, CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 }, theme::well());
    let ink = if c.folder { theme::weak() } else { theme::edge() };
    let font = FontId::proportional(r.width() * 0.4);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, c.icon(), font, ink);
}
fn badge(ui: &Ui, pack: &str, r: Rect) {
    let text = widgets::cut(ui, &format!("{} {pack}", icons::PACKAGE), 10.5, theme::text(), r.width() - 16.0);
    let back = Align2::LEFT_BOTTOM.anchor_size(r.left_bottom() + vec2(4.0, -4.0), text.size() + vec2(8.0, 4.0));
    ui.painter().rect_filled(back, 3.0, theme::popup().gamma_multiply(0.9));
    ui.painter().galley(back.min + vec2(4.0, 2.0), text, theme::text());
}
fn about(ui: &mut Ui, c: &Card) {
    ui.label(theme::strong(&c.name));
    let path = c.path.as_deref().unwrap_or_default();
    let text = match Shelf::title_of(path) {
        _ if c.folder => "folder".to_string(),
        _ if path.ends_with(".toml") => format!("{}, {}", crate::data::title(path), size_text(c.bytes)),
        what => format!("{what}, {}", size_text(c.bytes)),
    };
    ui.label(RichText::new(text).size(11.5).color(theme::weak()));
    ui.label(RichText::new(path).monospace().size(10.5).color(theme::faint()));
    ui.label(RichText::new("Double click: open it").size(11.0).color(theme::faint()));
}
fn picture(ui: &Ui, cx: &mut Cx, e: &Entry, r: Rect) {
    let round = CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 };
    ui.painter().rect_filled(r, round, theme::well());
    let Some(t) = cx.ed.library.thumbs.get(ui.ctx(), e) else {
        let c = theme::edge().gamma_multiply(0.8);
        let font = FontId::proportional(r.width() * 0.34);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, e.asset.kind.icon(), font, c);
        return;
    };
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let k = t.resolution_vec2();
    let r = Rect::from_center_size(r.center(), r.size() * (k / k.max_elem()));
    ui.painter().add(egui::epaint::RectShape::filled(r, round, Color32::WHITE).with_texture(t.id(), uv));
}
fn fitting(ui: &Ui, t: &str, w: f32) -> String {
    let wide = |t: &str| ui.painter().layout_no_wrap(t.into(), FontId::proportional(11.5), theme::text()).size().x;
    if wide(t) <= w {
        return t.into();
    }
    let c: Vec<char> = t.chars().collect();
    let cut = |keep: usize| {
        let back = keep / 3;
        let (a, b) = (&c[..keep - back], &c[c.len() - back..]);
        a.iter().chain(&['…']).chain(b).collect::<String>()
    };
    (3..c.len()).rev().map(cut).find(|t| wide(t) <= w).unwrap_or_else(|| "…".into())
}
fn facts(ui: &mut Ui, cx: &Cx, e: &Entry) {
    ui.label(theme::strong(&e.asset.name));
    let line = |ui: &mut Ui, t: String| drop(ui.label(RichText::new(t).size(11.5).color(theme::weak())));
    let model =
        cx.live.as_ref().filter(|_| e.asset.kind == AssetKind::Model).and_then(|l| l.a.models.get(&e.asset.name));
    if let Some(m) = model {
        let s = m.max - m.min;
        line(ui, format!("{:.2} × {:.2} × {:.2} m", s.x, s.y, s.z));
        if !m.materials.is_empty() {
            line(ui, format!("Materials: {}", m.materials.join(", ")));
        }
    }
    if e.asset.kind == AssetKind::Effect && !e.own && e.pack.is_none() {
        line(ui, "Comes with the engine. Changing it makes a copy in this game".into());
    } else {
        let whose = match &e.pack {
            Some(pack) => format!("from the package {pack}"),
            None if e.own => "in this game".into(),
            None => "shared by all games".into(),
        };
        line(ui, format!("{}, {whose}", size_text(e.bytes)));
        let short = e.file.strip_prefix(&cx.ed.root).unwrap_or(&e.file).to_string_lossy().replace('\\', "/");
        ui.label(RichText::new(short).monospace().size(10.5).color(theme::faint()));
    }
    let what = match e.asset.kind {
        AssetKind::Material if viewport::stick::sticks(cx, &e.asset.name) => {
            "Drag it onto any surface. Double click: stick it where the camera looks"
        }
        AssetKind::Material => "Drag it onto a thing. Double click: put it on the selection",
        AssetKind::Sound => "Double click: listen",
        k if k.stands() => "Drag it into the picture. Double click: place it where the camera looks",
        _ => "Drag it onto a field of the inspector",
    };
    ui.label(RichText::new(what).size(11.0).color(theme::faint()));
}
pub fn ghost(ui: &Ui, cx: &mut Cx) {
    let Some(m) = ui.ctx().pointer_latest_pos() else { return };
    let many = match drag::held(ui.ctx()) {
        Some(Load::Files(all)) if all.len() == 1 => last(&all[0]).to_string(),
        Some(Load::Files(all)) => format!("{} files", all.len()),
        Some(Load::Component { name, .. }) => name,
        Some(Load::Assets(all)) if all.len() > 1 => format!("{} things", all.len()),
        _ => String::new(),
    };
    if !many.is_empty() {
        let g = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("dragged files")));
        return viewport::label(&g, m + vec2(18.0, 6.0), &many);
    }
    let Some(a) = drag::asset(ui.ctx()) else { return };
    if cx.ed.look.at.is_some() && cx.ed.look.rect.contains(m) && !ui.max_rect().contains(m) {
        return;
    }
    let Some(e) = cx.ed.library.get(&a).cloned() else { return };
    let area = Area::new(Id::unique("dragged asset")).order(Order::Tooltip).interactable(false);
    area.fixed_pos(m + vec2(12.0, 12.0)).show(ui.ctx(), |ui| {
        ui.set_opacity(0.9);
        let r = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover()).0;
        picture(ui, cx, &e, r);
        ui.painter().rect_stroke(r, 5.0, Stroke::new(1.0, theme::accent()), StrokeKind::Inside);
    });
}
