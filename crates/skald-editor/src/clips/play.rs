//! Abspielen: Tempo, Bild für Bild, von Haltung zu Haltung, eine Animation oder alle nacheinander.
use super::read::{Clip, time};
use crate::{
    editor::Cx,
    theme::{icon, icons, widgets},
};
use egui::{RichText, Ui};

const PACES: [(f32, &str); 4] = [(1.0, "1×"), (0.5, "0.5×"), (0.25, "0.25×"), (0.1, "0.1×")];
/// Ein Bild weiter
const FRAME: f32 = 1.0 / 30.0;

/// Wie abgespielt wird. Bleibt, wenn eine andere Datei aufgeht
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub speed: f32,
    /// Am Ende wieder von vorn
    pub again: bool,
    /// Am Ende die nächste Animation der Datei
    pub all: bool,
}
impl Default for Pace {
    fn default() -> Self {
        Self { speed: 1.0, again: true, all: false }
    }
}
pub fn bar(ui: &mut Ui, cx: &mut Cx, c: &Clip, secs: f32) {
    let k = &mut cx.ed.clips;
    let (i, tip) = if k.playing { (icons::PAUSE, "Stop") } else { (icons::PLAY, "Play here") };
    if widgets::mini(ui, i, tip).clicked() {
        toggle(k, secs);
    }
    for (i, tip, by) in [
        (icons::SKIP_BACK, "To the pose or marker before", None),
        (icons::CARET_LEFT, "One picture back", Some(-FRAME)),
        (icons::CARET_RIGHT, "One picture on", Some(FRAME)),
        (icons::SKIP_FORWARD, "To the next pose or marker", None),
    ] {
        if widgets::mini(ui, i, tip).clicked() {
            match by {
                Some(s) => (k.time, k.playing) = ((k.time + s).clamp(0.0, secs), false),
                None => jump(k, c, i == icons::SKIP_FORWARD),
            }
        }
    }
    for (s, t) in PACES {
        if ui
            .selectable_label(k.pace.speed == s, RichText::new(t).size(11.5))
            .on_hover_text("How fast it plays")
            .clicked()
        {
            k.pace.speed = s;
        }
    }
    if widgets::tool(ui, true, k.pace.again, icon(icons::REPEAT), "Again from the start at the end", 26.0).clicked() {
        k.pace.again ^= true;
    }
    let tip = "All clips of this file, one after the other";
    if widgets::tool(ui, true, k.pace.all, icon(icons::QUEUE), tip, 26.0).clicked() {
        k.pace.all ^= true;
        k.playing |= k.pace.all;
    }
}
/// Vom Ende aus beginnt sie von vorn
pub fn toggle(k: &mut super::Clips, secs: f32) {
    k.playing ^= true;
    if k.playing && k.time >= secs - 1e-3 {
        k.time = 0.0;
    }
}
/// Zur nächsten Stelle, an der etwas steht
pub fn jump(k: &mut super::Clips, c: &Clip, ahead: bool) {
    let mut all: Vec<f32> = c.keys().iter().chain(c.events()).map(time).collect();
    all.sort_by(f32::total_cmp);
    let to =
        if ahead { all.iter().find(|t| **t > k.time + 2e-3) } else { all.iter().rev().find(|t| **t < k.time - 2e-3) };
    k.playing = false;
    k.time = to.copied().unwrap_or(if ahead { k.time } else { 0.0 });
    k.pick = c.at(k.time).map(|nr| super::Pick { list: "key", nr }).or(k.pick);
}
/// Zeit vergeht nur hier, das Spiel weiß davon nichts
pub fn run(ui: &Ui, cx: &mut Cx, all: &[Clip], c: &Clip, secs: f32) {
    let k = &mut cx.ed.clips;
    if !k.playing {
        k.time = k.time.clamp(0.0, secs.max(0.0));
        return;
    }
    k.time += ui.input(|i| i.stable_dt).min(0.1) * k.pace.speed;
    // Am Ende kurz stehen bleiben, damit man die letzte Haltung sieht
    let end = if c.v["loop"] == true && !k.pace.all { secs } else { secs + 0.5 * k.pace.speed };
    if k.time > end {
        let next = all.iter().position(|x| x.name == c.name).and_then(|i| all.get((i + 1) % all.len()));
        match next.filter(|_| k.pace.all) {
            Some(n) => (k.name, k.pick, k.time) = (n.name.clone(), None, 0.0),
            None if k.pace.again || c.v["loop"] == true => k.time = 0.0,
            None => (k.time, k.playing) = (secs, false),
        }
    }
    ui.ctx().request_repaint();
}
