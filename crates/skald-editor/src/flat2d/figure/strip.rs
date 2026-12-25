//! Die Bilder einer gemalten Bewegung nebeneinander, jedes so breit, wie es zu sehen ist. Ziehen stellt sie um, darunter
//! stehen Dauer und Ereignis des gewählten.
use super::{
    film::{self, Film, Shot},
    read::Doc,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    flat2d::Art,
    theme::{self, icons, widgets},
};
use egui::{
    Align2, Color32, DragValue, FontId, Painter, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui,
    pos2, vec2,
};
use skald_core::scene::flat2d::Sheet;

const HIGH: f32 = 60.0;
/// So hoch ist alles zusammen
pub const HEIGHT: f32 = HIGH + 46.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, s: &Sheet, art: &Art) {
    let name = cx.ed.flat.figs.clip.clone();
    let Some(f) = film::of(doc, s, &name) else {
        ui.add_space(8.0);
        ui.label(RichText::new("  Choose a clip on the left, or make one with the plus above").color(theme::WEAK));
        return;
    };
    let shortest = f.shots.iter().map(|s| s.secs).fold(f32::MAX, f32::min);
    ScrollArea::horizontal().id_salt(("strip", &name)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (i, shot) in f.shots.iter().enumerate() {
                let wide = (HIGH * 0.8 * shot.secs / shortest).clamp(HIGH * 0.8, HIGH * 3.0);
                let (r, a) = ui.allocate_exact_size(vec2(wide, HIGH), Sense::click_and_drag());
                a.named(egui::Role::Cell, &format!("Picture {}", i + 1)).holds(&format!("{} s", shot.secs));
                one(ui, cx, s, art, (i, shot), r, a.hovered());
                if a.clicked() || a.drag_started() || a.secondary_clicked() {
                    let start = f.shots[..i].iter().map(|s| s.secs).sum::<f32>();
                    cx.ed.flat.figs.frame = Some(i);
                    cx.ed.flat.figs.run.hold(start + shot.secs * 0.01);
                }
                if a.drag_stopped()
                    && let Some(to) = a.interact_pointer_pos().map(|m| place(&rects_of(&f, r, i, shortest), m.x))
                {
                    let to = if to > i { to - 1 } else { to };
                    change(cx, s, &f, "Move a picture", |v| {
                        let shot = v.remove(i);
                        v.insert(to, shot);
                        Some(to)
                    });
                }
                if a.dragged()
                    && let Some(m) = a.interact_pointer_pos()
                {
                    let all = rects_of(&f, r, i, shortest);
                    let to = place(&all, m.x);
                    let x = all.get(to).map_or(all[all.len() - 1].right(), |r| r.left()) - 1.0;
                    ui.painter().vline(x, r.y_range(), Stroke::new(3.0, theme::ACCENT));
                }
                a.context_menu(|ui| menu(ui, cx, s, &f, i));
                a.on_hover_text(format!("Picture {}, {:.0} ms", shot.cell, shot.secs * 1000.0));
            }
        });
    });
    below(ui, cx, s, &f);
}
/// Alle Bilder nebeneinander, ausgerechnet ab dem einen, das man kennt
fn rects_of(f: &Film, r: Rect, i: usize, shortest: f32) -> Vec<Rect> {
    let wide = |s: &Shot| (HIGH * 0.8 * s.secs / shortest).clamp(HIGH * 0.8, HIGH * 3.0);
    let mut x = r.left() - f.shots[..i].iter().map(|s| wide(s) + 2.0).sum::<f32>();
    let mut out = vec![];
    for s in &f.shots {
        out.push(Rect::from_x_y_ranges(x..=x + wide(s), r.y_range()));
        x += wide(s) + 2.0;
    }
    out
}
/// Vor welches Bild es käme
fn place(all: &[Rect], x: f32) -> usize {
    all.iter().take_while(|r| r.center().x < x).count()
}
/// Eine Zelle des Bogens in diesem Rechteck, so groß wie möglich
pub fn cell(g: &Painter, s: &Sheet, art: &Art, nr: u32, r: Rect) {
    let Some(c) = s.atlas.cells.get(nr as usize) else { return };
    let size = vec2(c[2].max(1) as f32, c[3].max(1) as f32);
    let k = (r.width() / size.x).min(r.height() / size.y);
    g.image(art.tex.id(), Rect::from_center_size(r.center(), size * k), art.uv(*c), Color32::WHITE);
}
fn one(ui: &Ui, cx: &Cx, s: &Sheet, art: &Art, (i, shot): (usize, &Shot), r: Rect, over: bool) {
    let figs = &cx.ed.flat.figs;
    let (g, now) = (ui.painter_at(r), figs.run.play.frame == i);
    g.rect_filled(r, 3.0, if over { theme::HOVER } else { theme::WELL });
    cell(&g, s, art, shot.cell, r.shrink2(vec2(3.0, 9.0)));
    if now {
        // Wie viel von diesem Bild schon vorbei ist
        let part = (figs.run.play.t / shot.secs.max(1e-3)).clamp(0.0, 1.0);
        let bar = Rect::from_min_max(pos2(r.left(), r.bottom() - 3.0), pos2(r.left() + r.width() * part, r.bottom()));
        g.rect_filled(bar, 0.0, theme::ACCENT);
    }
    let small = FontId::proportional(9.5);
    g.text(r.left_top() + vec2(4.0, 2.0), Align2::LEFT_TOP, i, small.clone(), theme::WEAK);
    if !shot.event.is_empty() {
        let t = format!("{} {}", icons::FLAG, shot.event);
        g.text(r.right_top() + vec2(-4.0, 2.0), Align2::RIGHT_TOP, t, small, theme::CODE);
    }
    let line = match (figs.frame == Some(i), now) {
        (true, _) => Stroke::new(2.0, theme::ACCENT),
        (_, true) => Stroke::new(1.0, theme::BRIGHT),
        _ => Stroke::new(1.0, theme::LINE),
    };
    g.rect_stroke(r, 3.0, line, StrokeKind::Inside);
}
/// `f` ändert die Bilder und sagt, welches danach gewählt ist
pub fn change(cx: &mut Cx, s: &Sheet, film: &Film, label: &str, f: impl FnOnce(&mut Vec<Shot>) -> Option<usize>) {
    let Some(own) = film.own else {
        let e = "The pictures of this clip come from Aseprite. Change its tag there";
        return cx.ed.toasts.add(crate::toast::Tone::Bad, e);
    };
    let mut all = film.shots.clone();
    let now = f(&mut all);
    if all != film.shots && cx.ed.edit(label, |p| film::write(p, own, s.columns, &all)).is_some() {
        cx.ed.flat.figs.frame = now;
    }
}
fn menu(ui: &mut Ui, cx: &mut Cx, s: &Sheet, f: &Film, i: usize) {
    ui.set_min_width(150.0);
    if ui.button(format!("{}  Once more", icons::COPY)).clicked() {
        change(cx, s, f, "Repeat a picture", |v| {
            v.insert(i + 1, Shot { event: String::new(), ..v[i].clone() });
            Some(i + 1)
        });
        ui.close();
    }
    if ui.button(format!("{}  And back again", icons::REPEAT)).on_hover_text("0-3 becomes 0-3, 2-1").clicked() {
        change(cx, s, f, "And back again", |v| {
            let back = v[1..v.len().saturating_sub(1).max(1)].iter().rev();
            let back: Vec<Shot> = back.map(|s| Shot { event: String::new(), ..s.clone() }).collect();
            v.extend(back);
            Some(i)
        });
        ui.close();
    }
    if ui.button(format!("{}  Take it out", icons::TRASH)).clicked() {
        take_out(cx, s, f, i);
        ui.close();
    }
}
fn take_out(cx: &mut Cx, s: &Sheet, f: &Film, i: usize) {
    change(cx, s, f, "Take a picture out", |v| {
        v.remove(i);
        i.checked_sub(1).or((!v.is_empty()).then_some(0))
    });
}
/// Dauer und Ereignis des gewählten Bildes
fn below(ui: &mut Ui, cx: &mut Cx, s: &Sheet, f: &Film) {
    let pick = cx.ed.flat.figs.frame.filter(|i| *i < f.shots.len());
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.x = 5.0;
        let weak = |ui: &mut Ui, t: String| ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        let (Some(i), Some(own)) = (pick, f.own) else {
            let secs: f32 = f.shots.iter().map(|s| s.secs).sum();
            let more = if f.own.is_some() { "Click one to change it, drag to move it" } else { "A tag of Aseprite" };
            weak(ui, format!("{} pictures, {secs:.2} s. {more}", f.shots.len()));
            return;
        };
        weak(ui, format!("Picture {i}"));
        let mut ms = (f.shots[i].secs * 1000.0).round();
        let d = DragValue::new(&mut ms).range(1.0..=60000.0).speed(1.0).max_decimals(0).suffix(" ms");
        if ui.add(d).on_hover_text("How long it is seen. With Shift all pictures of the clip").changed() {
            let whole = ui.input(|i| i.modifiers.shift);
            let mut all = f.shots.clone();
            all.iter_mut().enumerate().filter(|s| whole || s.0 == i).for_each(|s| s.1.secs = ms / 1000.0);
            cx.ed.step(ui.ctx(), "How long a picture is seen", |p| film::write(p, own, s.columns, &all));
        }
        let mut event = f.shots[i].event.clone();
        let e = TextEdit::singleline(&mut event).hint_text("Event").desired_width(110.0);
        if ui.add(e).on_hover_text("Scripts hear it as anim when this picture appears: step, hit").changed() {
            let mut all = f.shots.clone();
            all[i].event = event;
            cx.ed.step(ui.ctx(), "Event of a picture", |p| film::write(p, own, s.columns, &all));
        }
        if widgets::mini(ui, icons::TRASH, "Take this picture out of the clip").clicked() {
            take_out(cx, s, f, i);
        }
    });
}
