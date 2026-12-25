//! Alle Bilder des Bogens. Ein Klick hängt eines an die gewählte Bewegung, ohne sie zeigt er es auf der Bühne.
use super::{
    film::{self, Shot},
    read::Doc,
    strip,
};
use crate::named::Named;
use crate::{editor::Cx, flat2d::Art, theme};
use egui::{Align2, FontId, ScrollArea, Sense, Stroke, StrokeKind, Ui, vec2};
use skald_core::scene::flat2d::Sheet;

/// Längste Kante eines Bildes hier
const EDGE: f32 = 58.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, s: &Sheet, art: &Art) {
    let name = cx.ed.flat.figs.clip.clone();
    let film = film::of(doc, s, &name);
    let used = |c: u32| film.as_ref().is_some_and(|f| f.shots.iter().any(|s| s.cell == c));
    let grows = film.as_ref().filter(|f| f.own.is_some());
    let pick = cx.ed.flat.figs.frame;
    let k = EDGE / s.size[0].max(s.size[1]).max(1.0);
    let size = vec2(s.size[0] * k, s.size[1] * k).max(vec2(26.0, 26.0));
    ScrollArea::vertical().auto_shrink(false).id_salt("cells").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for c in 0..s.atlas.cells.len() as u32 {
                let (r, a) = ui.allocate_exact_size(size, Sense::click());
                a.named(egui::Role::Cell, &format!("Cell {c}")).on(used(c));
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let g = ui.painter_at(r);
                g.rect_filled(r, 2.0, if a.hovered() { theme::HOVER } else { theme::WELL });
                strip::cell(&g, s, art, c, r.shrink(2.0));
                g.text(r.left_top() + vec2(3.0, 1.0), Align2::LEFT_TOP, c, FontId::proportional(9.0), theme::WEAK);
                let own = cx.ed.flat.figs.cell == Some(c) && name.is_empty();
                let ink = if own || used(c) { theme::ACCENT } else { theme::LINE };
                g.rect_stroke(r, 2.0, Stroke::new(1.0, ink), StrokeKind::Inside);
                if a.clicked() {
                    match grows {
                        Some(f) => strip::change(cx, s, f, "Add a picture", |v| {
                            let at = pick.map_or(v.len(), |i| i + 1).min(v.len());
                            v.insert(at, Shot { cell: c, secs: v[at - 1].secs, event: String::new() });
                            Some(at)
                        }),
                        None => cx.ed.flat.figs.cell = Some(c),
                    }
                }
                a.on_hover_text(match grows {
                    Some(_) => format!("Picture {c}. A click adds it to {name}, behind the selected one"),
                    None => format!("Picture {c}. A click shows it"),
                });
            }
        });
    });
}
