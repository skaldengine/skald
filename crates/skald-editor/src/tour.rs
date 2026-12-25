//! Erste Schritte: eine Karte über dem Bild, die eine Sache nach der anderen zeigt und merkt, wenn sie gelungen ist.
use crate::{
    action::{self, Action},
    editor::{Ask, Cx},
    theme::{self, icons},
};
use egui::{Align, Align2, Button, Context, Frame, Id, Layout, Margin, Order, RichText, Stroke, vec2};
use glam::Vec3;

/// Stand zu Beginn eines Schritts
#[derive(Clone, Copy, Default)]
pub struct Before {
    cam: Vec3,
    edits: usize,
    things: usize,
}
pub struct Tour {
    step: usize,
    before: Before,
    /// Gelungen, seit so vielen Sekunden
    done: Option<f32>,
}
struct Step {
    title: &'static str,
    text: &'static str,
    /// Befehl, dessen Taste darunter steht
    key: &'static str,
    done: fn(&Cx, &Before) -> bool,
}
const fn step(title: &'static str, text: &'static str, key: &'static str, done: fn(&Cx, &Before) -> bool) -> Step {
    Step { title, text, key, done }
}
const STEPS: &[Step] = &[
    step(
        "Fly around",
        "Hold the right mouse button over the picture and move with W A S D. E and Q go up and down, the wheel makes \
         you faster.",
        "",
        |cx, b| cx.ed.look.cam.pos.distance(b.cam) > 2.0,
    ),
    step(
        "Pick something",
        "Click a thing in the picture. The outline on the left shows it too, and the inspector on the right shows \
         everything it is made of.",
        "",
        |cx, _| !cx.ed.select.is_empty(),
    ),
    step(
        "Move it",
        "Press the key and drag one of the coloured arrows. The text file of the scene changes with it.",
        "tool.move",
        |cx, b| edits(cx) > b.edits,
    ),
    step("Take it back", "Every step can be undone, also hours later.", "edit.undo", |cx, _| {
        let (all, at) = cx.ed.docs.p.steps();
        at < all.len()
    }),
    step(
        "Put something in",
        "Drag a picture from the library at the bottom into the scene. It stands on whatever is under the mouse.",
        "",
        |cx, b| things(cx) > b.things,
    ),
    step(
        "Play",
        "The game starts in the panel Game and has mouse and keyboard at once. Shift+F1 gives them back, a click into \
         the picture returns them.",
        "play.start",
        |cx, _| cx.ed.play.on(),
    ),
    step("Stop", "Everything stands where it stood before.", "play.stop", |cx, _| !cx.ed.play.on()),
    step(
        "Find anything",
        "One field searches commands, things in the scene, scenes, models and files.",
        "palette",
        |cx, _| cx.ed.palette.is_some(),
    ),
    step("Keep it", "Saves the text files that changed, and only those.", "file.save", |cx, _| {
        !cx.ed.docs.p.is_dirty()
    }),
];
pub const ACTIONS: &[Action] =
    &[Action::new("tour.start", "First steps", "", start).icon(icons::FOOTPRINTS).menu("Help")];

fn start(cx: &mut Cx) {
    cx.ed.show.push("viewport".into());
    if cx.ed.play.on() {
        cx.ed.ask(Ask::Stop);
    }
    cx.ed.tour = Some(Tour { step: 0, before: before(cx), done: None });
}
fn before(cx: &Cx) -> Before {
    Before { cam: cx.ed.look.cam.pos, edits: edits(cx), things: things(cx) }
}
fn edits(cx: &Cx) -> usize {
    cx.ed.docs.p.steps().1
}
fn things(cx: &Cx) -> usize {
    cx.ed.docs.p.scene(&cx.ed.docs.scene).len()
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut t) = cx.ed.tour.take() else { return };
    let s = &STEPS[t.step];
    if t.done.is_none() && (s.done)(cx, &t.before) {
        t.done = Some(0.0);
    }
    if let Some(d) = &mut t.done {
        // Kurz stehen lassen, damit man sieht, dass es gelungen ist
        *d += ctx.input(|i| i.stable_dt).min(0.1);
        ctx.request_repaint();
        if *d > 0.9 {
            t = Tour { step: t.step + 1, before: before(cx), done: None };
        }
    }
    if t.step >= STEPS.len() {
        cx.ed.toasts.add(crate::toast::Tone::Good, "That was all you need to start. The manual knows the rest");
        return;
    }
    let mut end = false;
    let r = if cx.ed.look.at.is_some() { cx.ed.look.rect } else { cx.ed.play.screen.rect };
    let at = if r.width() > 100.0 { r.left_bottom() + vec2(16.0, -16.0) } else { ctx.content_rect().left_bottom() };
    let area = egui::Area::new(Id::unique("tour")).order(Order::Foreground).pivot(Align2::LEFT_BOTTOM).fixed_pos(at);
    area.show(ctx, |ui| {
        let line = if t.done.is_some() { theme::GOOD } else { theme::ACCENT_DIM };
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, line));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(380.0);
            end = card(ui, cx, &mut t);
        });
    });
    if !end && t.step < STEPS.len() {
        cx.ed.tour = Some(t);
    }
}
/// Rückgabe: beenden
fn card(ui: &mut egui::Ui, cx: &mut Cx, t: &mut Tour) -> bool {
    let s = &STEPS[t.step];
    let mut end = false;
    ui.horizontal(|ui| {
        let (i, c) =
            if t.done.is_some() { (icons::CHECK_CIRCLE, theme::GOOD) } else { (icons::FOOTPRINTS, theme::ACCENT) };
        ui.label(theme::solid(i).size(20.0).color(c));
        ui.label(theme::strong(s.title).size(16.0).color(theme::BRIGHT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let n = format!("{} of {}", t.step + 1, STEPS.len());
            ui.label(RichText::new(n).size(11.5).color(theme::FAINT));
        });
    });
    ui.add_space(4.0);
    ui.label(RichText::new(s.text).size(13.0).color(theme::TEXT));
    if let Some(a) = action::find(s.key) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let f = Frame::new().fill(theme::RAISED).corner_radius(4).inner_margin(Margin::symmetric(8, 3));
            f.show(ui, |ui| ui.label(RichText::new(cx.ed.keys.text(a)).color(theme::CODE)));
            ui.label(RichText::new(a.title).color(theme::WEAK));
        });
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        end = ui.button("End").clicked();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let next = Button::new(RichText::new("Skip").color(theme::WEAK));
            if ui.add(next).clicked() {
                *t = Tour { step: t.step + 1, before: before(cx), done: None };
            }
        });
    });
    end
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_key_of_the_tour_exists() {
        for s in super::STEPS.iter().filter(|s| !s.key.is_empty()) {
            assert!(crate::action::find(s.key).is_some(), "{}", s.key);
        }
    }
}
