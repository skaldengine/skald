//! Regeln für einzelne Klänge, `[sound.<name>]`. Ohne eine Regel wird die Datei gespielt, wie sie ist.
use super::{files, find, list, quoted, set, within};
use crate::named::Named;
use crate::{
    asset::AssetKind,
    editor::{Ask, Cx},
    fuzzy,
    inspector::{form, hints::Hint, schema::rows},
    theme::{self, ROW, icons, widgets},
};
use egui::{RichText, ScrollArea, Sense, Ui, UiBuilder, vec2};
use serde_json::json;
use std::collections::BTreeSet;

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let files = files(cx);
    let p = &cx.ed.docs.p;
    let mut all: BTreeSet<String> = cx.ed.library.names(AssetKind::Sound).map(version).collect();
    let mut ruled = BTreeSet::new();
    for i in files.iter().flat_map(|f| p.list(f)).filter(|i| i.key == "sound") {
        ruled.extend(p.values(i.id).and_then(|v| v.as_object()).into_iter().flatten().map(|s| s.0.clone()));
    }
    all.extend(ruled.iter().cloned());
    if all.is_empty() {
        let t = "The plus above makes some from stock. Or put WAV, Opus, OGG, FLAC or MP3 files into sounds/";
        return widgets::empty(ui, icons::SPEAKER_HIGH, "This game has no sounds yet", t);
    }
    let hit: Vec<_> = all.iter().filter(|n| fuzzy::score(&cx.ed.sound.find, n).is_some()).collect();
    let (left, right) = list(ui, 0.42);
    within(ui, left, |ui| {
        ScrollArea::vertical().auto_shrink(false).show_rows(ui, ROW + 1.0, hit.len(), |ui, seen| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for n in &hit[seen] {
                row(ui, cx, n, ruled.contains(*n));
            }
        });
    });
    let n = cx.ed.sound.sound.clone();
    if all.contains(&n) {
        within(ui, right, |ui| {
            ScrollArea::vertical().auto_shrink(false).id_salt("rule").show(ui, |ui| rule(ui, cx, &files, &n));
        });
    }
}
/// `schritt_3` ist eine Fassung von `schritt`
fn version(n: &str) -> String {
    match n.rsplit_once('_') {
        Some((a, b)) if !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()) => a.into(),
        _ => n.into(),
    }
}
fn row(ui: &mut Ui, cx: &mut Cx, n: &str, ruled: bool) {
    let (r, back) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 1.0), Sense::click());
    back.named(egui::Role::Row, n).on(cx.ed.sound.sound == n);
    if cx.ed.sound.sound == n {
        ui.painter().rect_filled(r, 0.0, theme::SELECT);
    } else if back.hovered() {
        ui.painter().rect_filled(r, 0.0, theme::HOVER);
    }
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink2(vec2(8.0, 0.0))).id_salt(n), |ui| {
        ui.horizontal_centered(|ui| {
            if widgets::mini(ui, icons::PLAY, "Listen").clicked() {
                cx.ed.ask(Ask::Listen(n.into()));
            }
            ui.label(RichText::new(n).size(12.5).color(if ruled { theme::BRIGHT } else { theme::TEXT }));
        });
    });
    if back.clicked() {
        cx.ed.sound.sound = n.into();
    }
}
fn rule(ui: &mut Ui, cx: &mut Cx, files: &[String], n: &str) {
    let own = find(&cx.ed.docs.p, files, "sound", n);
    ui.horizontal(|ui| {
        ui.label(theme::strong(n));
        if let Some(i) = own
            && widgets::mini(ui, icons::ARROW_U_UP_LEFT, "Without rules, as recorded").clicked()
        {
            cx.ed.edit(&format!("Remove the rules of {n}"), |p| p.unset(i, &quoted(n)));
        }
    });
    let Some(i) = own else {
        ui.label(RichText::new("It plays as recorded.").size(12.0).color(theme::WEAK));
        if ui.button("Set rules").clicked() {
            cx.ed.edit(&format!("Rules of {n}"), |p| set(p, files, "sound", n, "volume", json!(0)));
        }
        return;
    };
    let (level, far, many, from) = ("Level", "Distance", "Many of them", "Where it comes from");
    let size = "Up to this distance it stays equally loud. A cup 0.3, a dragon 6";
    let octave = "2 = an octave higher and twice as fast";
    let mut v = vec![
        ("volume", "Volume", level, Hint::Range(-40.0, 12.0, " dB"), json!(0), "0 = as recorded"),
        ("vary", "Varies by", level, Hint::Range(0.0, 12.0, " dB"), json!(0), "At random, each time it plays"),
        ("pitch", "Pitch", level, Hint::Range(0.25, 4.0, ""), json!(1), octave),
        ("vary_pitch", "Pitch varies by", level, Hint::Range(0.0, 0.5, ""), json!(0), "0.05 = 5 %"),
        ("bus", "Mixer channel", level, Hint::Auto, json!(""), "By its use, if empty"),
        ("size", "Size of the source", far, Hint::Step(0.05, " m"), json!(0), size),
        ("range", "Heard up to", far, Hint::Step(0.5, " m"), json!(30), "60 times the size, if not set"),
        ("doppler", "Pitch follows speed", far, Hint::Range(0.0, 2.0, ""), json!(1), ""),
        ("space", "Echo and reverberation", far, Hint::Range(0.0, 2.0, ""), json!(1), ""),
        ("max", "At once", many, Hint::Step(0.1, ""), json!(12), "So many of these play at the same time"),
        ("every", "Pause between two", many, Hint::Step(0.01, " s"), json!(0), "At least"),
        ("priority", "Importance", many, Hint::Range(0.0, 100.0, ""), json!(50), "Who stays when there are too many"),
        ("files", "Files", from, Hint::Words, json!([]), "They take turns. The file of the same name, if empty"),
    ];
    let made = cx.ed.docs.p.get(i, &format!("{}.files", quoted(n))).is_some_and(|f| f.to_string().contains("synth:"));
    if made || n.starts_with("synth:") {
        let t = "Power, tone, grain and one of its own. See Computed sounds in the handbook";
        v.push(("values", "Values", from, Hint::Step(0.01, ""), json!([0.5, 1, 0.5, 0.5]), t));
    }
    form::show(ui, cx, &[i.into()], &rows(&quoted(n), v), "");
}
#[test]
fn versions_of_a_sound_are_one() {
    assert_eq!([version("step_stone_12"), version("step_stone"), version("a_")], ["step_stone", "step_stone", "a_"]);
}
