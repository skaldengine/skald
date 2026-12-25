//! Kacheln: ein Bild mit zwei Zeilen darunter, für die Arten von Spielen und für zuletzt benutzte Projekte.
use super::recent::Known;
use crate::named::Named;
use crate::{
    pictures::{self, Pictures},
    start::ago,
    theme::{self, icons, widgets},
};
use egui::{
    Align2, ColorImage, Context, CornerRadius, FontId, Id, Rect, Response, Sense, Stroke, TextureHandle,
    TextureOptions, Ui, vec2,
};
use skald_start::Kind;

pub struct Tile<'a> {
    pub title: &'a str,
    pub about: &'a str,
    /// Wenn es kein Bild gibt
    pub icon: &'a str,
    pub on: bool,
}
/// `picture` wird nur gefragt, wenn die Kachel zu sehen ist
pub fn tile(ui: &mut Ui, wide: f32, t: &Tile, picture: impl FnOnce(&Ui) -> Option<TextureHandle>) -> Response {
    let pic = vec2(wide, (wide * 9.0 / 16.0).round());
    let (r, resp) = ui.allocate_exact_size(pic + vec2(0.0, 62.0), Sense::click());
    resp.named(egui::Role::Cell, t.title).on(t.on);
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let img = Rect::from_min_size(r.min, pic);
    ui.painter().rect_filled(r, 7.0, if resp.hovered() || t.on { theme::HOVER } else { theme::RAISED });
    match picture(ui) {
        Some(p) => pictures::cover_round(ui, &p, img, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }),
        None => {
            ui.painter().rect_filled(img, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, theme::WELL);
            let font = FontId::proportional(38.0);
            ui.painter().text(img.center(), Align2::CENTER_CENTER, t.icon, font, theme::ACCENT_DIM);
        }
    }
    let (line, w) = match (t.on, resp.hovered()) {
        (true, _) => (theme::ACCENT, 2.0),
        (_, true) => (theme::EDGE, 1.0),
        _ => (theme::LINE, 1.0),
    };
    ui.painter().rect_stroke(r, 7.0, Stroke::new(w, line), egui::StrokeKind::Inside);
    let at = img.left_bottom() + vec2(10.0, 7.0);
    let title = widgets::cut(ui, t.title, 13.5, theme::BRIGHT, wide - 20.0);
    ui.painter().galley(at, title, theme::BRIGHT);
    // Zwei Zeilen, der ganze Satz steht im Hinweis
    let mut job = egui::text::LayoutJob::simple(capital(t.about), FontId::proportional(11.0), theme::WEAK, wide - 20.0);
    job.wrap.max_rows = 2;
    let about = ui.painter().layout_job(job);
    ui.painter().galley(at + vec2(0.0, 19.0), about, theme::WEAK);
    resp.on_hover_text(capital(t.about))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|a| a.to_uppercase().chain(c).collect()).unwrap_or_default()
}
/// Das eingebaute Bild einer Art, beim ersten Zeigen gelesen
pub fn kind_picture(ctx: &Context, k: &Kind) -> Option<TextureHandle> {
    let id = Id::unique(("kind", k.name));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let i = image::load_from_memory(k.picture?).ok()?.to_rgba8();
    let i = ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i);
    let t = ctx.load_texture(k.name, i, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Was jemand mit einer Karte tut
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Click {
    Open,
    Forget,
}
/// Ein zuletzt benutztes Projekt: Titel, Ordner, wann. Das Kreuz nimmt es nur von der Liste
pub fn project(ui: &mut Ui, wide: f32, k: &Known, all: &mut Pictures) -> Option<Click> {
    let when = if k.here { ago(k.ago) } else { "This folder is gone".into() };
    let path = k.path.display().to_string();
    let t = Tile { title: &k.title, about: &path, icon: icons::GAME_CONTROLLER, on: false };
    let r = tile(ui, wide, &t, |ui| k.picture.as_ref().and_then(|p| all.get(ui.ctx(), p, 512)));
    let font = FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(when, font, if k.here { theme::TEXT } else { theme::BAD });
    let back = Rect::from_min_size(r.rect.min + vec2(8.0, 8.0), galley.size() + vec2(12.0, 6.0));
    ui.painter().rect_filled(back, 4.0, theme::shade(170));
    ui.painter().galley(back.min + vec2(6.0, 3.0), galley, theme::TEXT);
    let cross = Rect::from_min_size(r.rect.right_top() + vec2(-32.0, 8.0), vec2(24.0, 24.0));
    let x = ui.interact(cross, r.id.with("forget"), Sense::click());
    x.named(egui::Role::Button, &format!("Take {} off the list", k.title));
    if r.hovered() || x.hovered() || !k.here {
        ui.painter().rect_filled(cross, 4.0, if x.hovered() { theme::PRESSED } else { theme::shade(170) });
        ui.painter().text(cross.center(), Align2::CENTER_CENTER, icons::X, FontId::proportional(13.0), theme::BRIGHT);
    }
    let x = x.on_hover_text("Take it off this list. The folder stays as it is");
    if x.clicked() {
        return Some(Click::Forget);
    }
    (r.clicked() && k.here).then_some(Click::Open)
}
