//! Die Figur in der Mitte: das Bild aus dem Studio, darüber Umrisse, Wege und Griffe, darunter die Knöpfe zum Abspielen.
use super::{compare, doll, gear, grips, onion, play, read::Clip};
use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
    preview,
    theme::{self, icon, icons, widgets},
};
use egui::{Align2, Rect, ScrollArea, Ui, UiBuilder, vec2};

const BAR: f32 = 28.0;

pub fn show(ui: &mut Ui, cx: &mut Cx, all: &[Clip], c: &Clip, secs: f32) {
    let area = ui.available_rect_before_wrap();
    let (top, bar) = area.split_top_bottom_at_y(area.bottom() - BAR);
    ui.scope_builder(UiBuilder::new().max_rect(bar.shrink2(vec2(6.0, 1.0))), |ui| {
        ScrollArea::horizontal().id_salt("bar").auto_shrink(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                play::bar(ui, cx, c, secs);
                ui.separator();
                over(ui, cx);
                ui.separator();
                compare::bar(ui, cx, all, c);
            });
        });
    });
    let who = cx.ed.clips.who.clone();
    if who.is_empty() {
        let t = "Set anims in characters/<name>.toml to this file, then that character shows it here";
        ui.scope_builder(UiBuilder::new().max_rect(top), |ui| {
            widgets::empty(ui, icons::PERSON, "Nobody to show it", t);
        });
        return;
    }
    picture(ui, cx, all, c, (secs, who), top.shrink(6.0));
}
fn picture(ui: &mut Ui, cx: &mut Cx, all: &[Clip], c: &Clip, (secs, who): (f32, String), r: Rect) {
    let t = cx.ed.clips.time.min(secs);
    let two = compare::beside(cx, all, (secs, t));
    let pose = preview::Pose { clip: c.name.clone(), t };
    let lens = preview::posed(ui, cx, &Asset { kind: AssetKind::Character, name: who }, pose, two, r);
    let g = ui.painter_at(r);
    let mut low = r.left_bottom() + vec2(4.0, -4.0);
    doll::label(&g, low, Align2::LEFT_BOTTOM, &format!("{t:.2} / {secs:.2} s"), theme::WEAK);
    if let Some(o) = &cx.ed.clips.other {
        low.y -= 14.0;
        doll::label(&g, low, Align2::LEFT_BOTTOM, &format!("and {}", o.name), compare::INK);
    }
    let k = &cx.ed.clips;
    let (grips, gear) = (k.over.grips && !k.playing, k.gear);
    let idle = k.over.ghosts == 0 && !k.over.trails && k.other.is_none() && !grips && !gear;
    // Wer nur zusieht, braucht keine Knochen
    let Some(l) = lens.filter(|_| !idle) else { return };
    let Some(p) = doll::ready(cx) else { return };
    let g = ui.painter_at(l.rect);
    onion::show(&g, cx, &l, &p, c, (secs, t));
    compare::show(&g, cx, &l, &p, all, c, (secs, t));
    if gear {
        onion::sweep(&g, cx, &l, &p, c);
        gear::show(ui, cx, &l, &p, c, t);
    } else if grips {
        grips::show(ui, cx, &l, &p, c, t);
    }
}
/// Was über der Figur liegt
fn over(ui: &mut Ui, cx: &mut Cx) {
    let k = &mut cx.ed.clips;
    let tip = "Handles on the character: drag hands, feet, hips and the weapon";
    if widgets::tool(ui, true, k.over.grips, icon(icons::HAND_GRABBING), tip, 26.0).clicked() {
        k.over.grips ^= true;
    }
    let tip = "Outlines of the poses before and after. Again: more of them, then none";
    if widgets::tool(ui, true, k.over.ghosts > 0, icon(icons::GHOST), tip, 26.0).clicked() {
        k.over.ghosts = (k.over.ghosts + 1) % 4;
    }
    let tip = "The way of hands, feet and weapon, and what the blade sweeps while it hits";
    if widgets::tool(ui, true, k.over.trails, icon(icons::PATH), tip, 26.0).clicked() {
        k.over.trails ^= true;
    }
    let tip = "What it holds and where it can be hit";
    if widgets::tool(ui, true, k.gear, icon(icons::SWORD), tip, 26.0).clicked() {
        k.gear ^= true;
    }
}
