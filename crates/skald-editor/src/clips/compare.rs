//! Zwei Animationen vergleichen: die zweite als Umriss über der ersten oder als ganze Figur daneben, und was sie trennt.
use super::{doll, read::Clip};
use crate::{
    editor::Cx,
    lens::Lens,
    preview::Pose,
    theme::{self, icon, icons, widgets},
};
use egui::{Align2, Color32, ComboBox, Painter, Ui, vec2};
use glam::Vec3;
use skald_core::world::{Figure, Puppet};

pub const INK: Color32 = theme::AGENT;

#[derive(Clone, Default, Debug)]
pub struct Other {
    pub name: String,
    /// Derselbe Anteil der Dauer statt derselben Sekunde
    pub share: bool,
    /// Als zweite Figur daneben statt als Umriss
    pub beside: bool,
}
/// Knöpfe unter dem Bild
pub fn bar(ui: &mut Ui, cx: &mut Cx, all: &[Clip], c: &Clip) {
    let on = cx.ed.clips.other.is_some();
    let tip = "Compare with another clip of this file";
    if widgets::tool(ui, all.len() > 1, on, icon(icons::SCALES), tip, 26.0).clicked() {
        toggle(&mut cx.ed.clips, all, c);
    }
    let Some(o) = &mut cx.ed.clips.other else { return };
    let list =
        ComboBox::from_id_salt("other").width(110.0).selected_text(&o.name).icon(widgets::caret).show_ui(ui, |ui| {
            for x in all {
                ui.selectable_value(&mut o.name, x.name.clone(), &x.name);
            }
        });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, "Compare with");
    let tip = "Compare the same share of both, not the same second";
    if widgets::tool(ui, true, o.share, icon(icons::ARROWS_HORIZONTAL), tip, 26.0).clicked() {
        o.share ^= true;
    }
    let tip = "Show it as a second character instead of an outline";
    if widgets::tool(ui, true, o.beside, icon(icons::COLUMNS), tip, 26.0).clicked() {
        o.beside ^= true;
    }
}
/// Der Vergleich beginnt mit der ersten anderen der Datei
pub fn toggle(k: &mut super::Clips, all: &[Clip], c: &Clip) {
    let next = all.iter().find(|x| x.name != c.name).filter(|_| k.other.is_none());
    k.other = next.map(|x| Other { name: x.name.clone(), ..Default::default() });
}
/// Zeit in der zweiten zu einer Zeit in der ersten. Sie bleibt am Ende stehen
pub fn match_time(share: bool, t: f32, (a, b): (f32, f32)) -> f32 {
    if share { t / a.max(1e-3) * b } else { t.min(b) }
}
/// Die zweite Animation, ihre Dauer und ihr Augenblick
pub fn other<'a>(cx: &Cx, all: &'a [Clip], (secs, t): (f32, f32)) -> Option<(&'a Clip, f32, f32)> {
    let o = cx.ed.clips.other.as_ref()?;
    let c = all.iter().find(|c| c.name == o.name)?;
    let b = super::length(cx, c);
    Some((c, b, match_time(o.share, t, (secs, b))))
}
/// Für das Studio: Haltung der zweiten Figur und ihr Platz
pub fn beside(cx: &mut Cx, all: &[Clip], at: (f32, f32)) -> Option<(Pose, f32)> {
    let (c, _, t) = other(cx, all, at).filter(|_| cx.ed.clips.other.as_ref().is_some_and(|o| o.beside))?;
    let p = doll::ready(cx)?;
    // Von vorn gesehen steht sie rechts im Bild
    let gap = p.unit() * if p.rig().human() { -1.3 } else { -2.4 };
    Some((Pose { clip: c.name.clone(), t }, gap))
}
/// Umriss der zweiten über der ersten, dazu die Abstände in Zentimetern
pub fn show(g: &Painter, cx: &mut Cx, l: &Lens, p: &Puppet, all: &[Clip], c: &Clip, at: (f32, f32)) {
    let Some((o, _, t)) = other(cx, all, at) else { return };
    let (Some(a), Some(b)) = (doll::at(cx, p, &c.name, at.1), doll::at(cx, p, &o.name, t)) else { return };
    if !cx.ed.clips.other.as_ref().is_some_and(|o| o.beside) {
        doll::outline(g, l, p, &b, INK, 2.0);
    }
    let mut y = 6.0;
    for (n, far, place) in apart(p, &a, &b) {
        let text = format!("{n}  {:.0} cm", far * 100.0);
        let strong = if far > 0.1 * p.unit() { theme::WARN } else { theme::WEAK };
        doll::label(g, l.rect.right_top() + vec2(-6.0, y), Align2::RIGHT_TOP, &text, strong);
        // Von einer Haltung zur anderen
        if far > 0.02 {
            doll::stroke(g, l, place.0, place.1, (1.0, INK.gamma_multiply(0.7)));
        }
        y += 14.0;
    }
}
/// Name, Abstand und beide Stellen, das Größte zuerst
type Gap = (&'static str, f32, (Vec3, Vec3));
fn apart(p: &Puppet, a: &Figure, b: &Figure) -> Vec<Gap> {
    const PARTS: &[(&str, &str)] = &[
        ("Hips", "hips"),
        ("Head", "head"),
        ("Right hand", "hand_r"),
        ("Left hand", "hand_l"),
        ("Right foot", "foot_r"),
        ("Left foot", "foot_l"),
    ];
    let one = |(n, b2): &(&'static str, &str)| {
        let i = p.rig().bone(b2)?;
        Some((*n, a.bones[i].1, b.bones[i].1))
    };
    let tip = p.blade(a).zip(p.blade(b)).map(|(a, b)| ("Tip of the weapon", a.1, b.1));
    let all = PARTS.iter().filter_map(one).chain(tip);
    let mut all: Vec<Gap> = all.map(|(n, a, b)| (n, a.distance(b), (a, b))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_match_by_second_or_by_share() {
        assert_eq!(match_time(false, 0.8, (1.0, 0.5)), 0.5);
        assert_eq!(match_time(true, 0.5, (1.0, 3.0)), 1.5);
    }
}
