use super::{
    proposals::Proposal,
    proposed::{accept, reject},
    ways::small,
};
use crate::{
    editor::{Cx, Editor},
    named::Named,
    theme::{self, icons},
    toast::Tone,
};
use anyhow::Result;
use egui::{Align2, Area, Context, Frame, Id, Margin, Order, Pos2, RichText, Role, Stroke, Ui, vec2};
use glam::Vec3;
use skald_edit::Seen;

const TITLE: usize = 40;
const AROUND: f32 = 2.0;

pub struct Look {
    all: Vec<u32>,
    title: String,
    scene: String,
    after: bool,
    stand: Option<(u64, u64)>,
}

pub(super) fn can(p: &Proposal) -> bool {
    !p.changed.is_empty() && !p.is_outside() && !p.cmd.starts_with("file.") && p.cmd != "scene.new"
}
pub(super) fn start(cx: &mut Cx, all: &[Proposal], title: &str) {
    let all: Vec<&Proposal> = all.iter().filter(|p| can(p)).collect();
    let here = cx.ed.docs.scene.clone();
    let problem = if cx.ed.play.on() {
        Some("The game is running. Stop it, then the proposal can be looked at".into())
    } else if all.is_empty() {
        Some("Nothing of this can be seen in a scene".into())
    } else {
        let elsewhere = all.iter().map(|p| p.elsewhere(&here)).collect::<Option<Vec<_>>>();
        elsewhere.map(|scenes| format!("This is about the scene {}. Open it, then look at it there", scenes[0]))
    };
    if let Some(problem) = problem {
        return cx.ed.toasts.add(Tone::Info, problem);
    }
    let nrs: Vec<u32> = all.iter().map(|p| p.nr).collect();
    let items: Vec<_> = nrs.iter().flat_map(|nr| cx.ed.review.proposals.items(&cx.ed.docs.p, *nr)).collect();
    let places: Vec<Vec3> = all.iter().flat_map(|p| p.places()).map(Vec3::from).collect();
    cx.ed.stop_looking();
    if !items.is_empty() {
        cx.ed.select.set(items);
    }
    match places[..] {
        [] => cx.ed.run("view.focus"),
        [first, ..] => {
            let (lo, hi) = places.iter().fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let look = &mut cx.ed.look;
            look.goal = Some(look.cam.focus((lo + hi) * 0.5, lo.distance(hi) * 0.5 + AROUND));
        }
    }
    cx.ed.show.push("viewport".into());
    cx.ed.review.look = Some(Look { all: nrs, title: brief(title), scene: here, after: true, stand: None });
}
pub(super) fn brief(title: &str) -> String {
    if title.chars().count() <= TITLE {
        return title.into();
    }
    let start: String = title.chars().take(TITLE - 1).collect();
    format!("{}…", start.trim_end())
}
pub(super) fn compare(cx: &mut Cx) {
    if let Some(l) = &cx.ed.review.look {
        let after = !l.after;
        return cx.ed.look_at(after);
    }
    let first = cx.ed.review.proposals.open().find(|p| can(p)).cloned();
    if let Some(p) = first {
        start(cx, std::slice::from_ref(&p), &p.label);
    }
}

impl Editor {
    fn look_at(&mut self, after: bool) {
        let Some(l) = self.review.look.as_mut().filter(|l| l.after != after) else { return };
        (l.after, l.stand) = (after, None);
        if !after {
            self.show_as_if(None);
        }
    }
    pub(crate) fn shows_as_if(&self) -> bool {
        self.review.look.as_ref().is_some_and(|l| l.after)
    }
    pub(crate) fn stop_looking(&mut self) {
        if self.shows_as_if() {
            self.show_as_if(None);
        }
        self.review.look = None;
    }
    pub fn to_look_at(&mut self) -> Option<Vec<Proposal>> {
        let (held, revision) = (self.docs.p.is_open(), self.docs.p.revision());
        let look = self.review.look.as_mut()?;
        let all: Vec<Proposal> =
            self.review.proposals.waiting().filter(|p| look.all.contains(&p.nr)).cloned().collect();
        if all.is_empty() || self.play.on() || look.scene != self.docs.scene {
            self.stop_looking();
            return None;
        }
        if held {
            self.look_at(false);
            return None;
        }
        let now = Some((self.review.proposals.turn(), revision));
        if !look.after || look.stand == now {
            return None;
        }
        look.stand = now;
        Some(all)
    }
    pub fn looked_at(&mut self, seen: Result<Seen>) {
        match seen {
            Ok(seen) => self.show_as_if(Some(seen)),
            Err(e) => {
                let one = self.review.look.as_ref().is_some_and(|l| l.all.len() == 1);
                let help = if one { ". If it builds on another one that waits, preview the whole task" } else { "" };
                self.toasts.add(Tone::Bad, format!("This cannot be shown: {e:#}{help}"));
                self.stop_looking();
            }
        }
    }
}

pub(super) fn button(ui: &mut Ui, name: &str) -> bool {
    small(ui, icons::EYE, name, "Look at it in the scene, before and after. Nothing happens yet")
}
pub(super) fn bar(ctx: &Context, cx: &mut Cx) -> bool {
    let Some(l) = &cx.ed.review.look else { return false };
    let (all, title, after) = (l.all.clone(), l.title.clone(), l.after);
    above(ctx, below_tools(ctx, cx), "preview of a proposal", |ui| {
        ui.label(RichText::new(icons::EYE).size(16.0).color(theme::agent()));
        ui.label(theme::strong(title));
        ui.add_space(6.0);
        for (word, is, tip) in [
            ("Before", false, "The scene as it is"),
            ("After", true, "The scene as it would be. Nothing has happened yet"),
        ] {
            if ui.selectable_label(after == is, word).on_hover_text(tip).clicked() {
                cx.ed.look_at(is);
            }
        }
        ui.add_space(6.0);
        let b = ui.button("Accept").on_hover_text("It happens now");
        b.named(Role::Button, "Accept the preview");
        if b.clicked() {
            accept(cx, &all);
        }
        let b = ui.button("Reject").on_hover_text("Nothing happens");
        b.named(Role::Button, "Reject the preview");
        if b.clicked() {
            reject(cx, &all);
        }
        if small(ui, icons::X, "End the preview", "End the preview. The proposal still waits") {
            cx.ed.stop_looking();
        }
    });
    true
}
pub(super) fn below_tools(ctx: &Context, cx: &Cx) -> Pos2 {
    let (look, all) = (&cx.ed.look, ctx.content_rect());
    let is_seen = look.at == Some(0) && all.contains_rect(look.rect) && look.rect.width() > 1.0;
    let down = if cx.ed.docs.inside.is_some() { 84.0 } else { 46.0 };
    if is_seen { look.rect.center_top() + vec2(0.0, down) } else { all.center_top() + vec2(0.0, 113.0) }
}
pub(super) fn above(ctx: &Context, at: Pos2, id: &str, inside: impl FnOnce(&mut Ui)) {
    let area = Area::new(Id::unique(id)).order(Order::Foreground);
    area.pivot(Align2::CENTER_TOP).fixed_pos(at).show(ctx, |ui| {
        let look = Frame::new().fill(theme::popup()).corner_radius(8).stroke(Stroke::new(1.0, theme::agent()));
        look.inner_margin(Margin::symmetric(12, 8)).shadow(ui.visuals().window_shadow).show(ui, |ui| {
            ui.horizontal(inside);
        });
    });
}
