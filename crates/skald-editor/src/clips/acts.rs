//! Befehle des Bereichs. Was über und neben der Figur liegt, geht so auch ohne Maus.
use super::{Clips, compare, create, create_file, play, read};
use crate::{action::Action, editor::Cx, prompt::Prompt, theme::icons};

pub const ALL: &[Action] = &[
    Action::new("clips.new", "New animation …", "", |cx| {
        let hint = "Name of the clip in this file. Scripts play it with e:play(\"name\")";
        cx.ed.prompt = Some(Prompt::new("New animation", hint, "", create));
    })
    .icon(icons::PLUS)
    .when(open),
    Action::new("clips.file", "New animation file …", "", |cx| {
        let hint = "File in anims/. A character names it under anims";
        cx.ed.prompt = Some(Prompt::new("New animation file", hint, "", create_file));
    })
    .icon(icons::PERSON_ARMS_SPREAD)
    .menu("Create"),
    Action::new("clips.play", "Animation: play or stop", "", |cx| with(cx, |k, _, _, s| play::toggle(k, s)))
        .icon(icons::PLAY)
        .when(open),
    Action::new("clips.next", "Animation: next pose or marker", "", |cx| {
        with(cx, |k, _, c, _| play::jump(k, c, true));
    })
    .icon(icons::SKIP_FORWARD)
    .when(open),
    Action::new("clips.back", "Animation: pose or marker before", "", |cx| {
        with(cx, |k, _, c, _| play::jump(k, c, false));
    })
    .icon(icons::SKIP_BACK)
    .when(open),
    Action::new("clips.handles", "Animation: handles on the character", "", |cx| cx.ed.clips.over.grips ^= true)
        .icon(icons::HAND_GRABBING)
        .toggle(|cx| cx.ed.clips.over.grips)
        .when(open),
    Action::new("clips.outlines", "Animation: poses before and after", "", |cx| cx.ed.clips.over.more())
        .icon(icons::GHOST)
        .toggle(|cx| cx.ed.clips.over.ghosts > 0)
        .when(open),
    Action::new("clips.ways", "Animation: ways of hands, feet and weapon", "", |cx| cx.ed.clips.over.trails ^= true)
        .icon(icons::PATH)
        .toggle(|cx| cx.ed.clips.over.trails)
        .when(open),
    Action::new("clips.compare", "Animation: compare with another clip", "", |cx| {
        with(cx, |k, all, c, _| compare::toggle(k, all, c));
    })
    .icon(icons::SCALES)
    .toggle(|cx| cx.ed.clips.other.is_some())
    .when(open),
    Action::new("clips.gear", "Animation: weapon and where it can be hit", "", |cx| cx.ed.clips.gear ^= true)
        .icon(icons::SWORD)
        .toggle(|cx| cx.ed.clips.gear)
        .when(open),
];
fn open(cx: &Cx) -> bool {
    !cx.ed.clips.file.is_empty()
}
/// Etwas mit der gezeigten Animation tun: alle der Datei, diese, ihre Dauer
fn with(cx: &mut Cx, f: impl FnOnce(&mut Clips, &[read::Clip], &read::Clip, f32)) {
    let file = format!("anims/{}.toml", cx.ed.clips.file);
    let all = read::read(&cx.ed.docs.p, &file, cx.ed.clips.beast);
    let Some(c) = all.iter().find(|c| c.name == cx.ed.clips.name) else { return };
    let secs = super::length(cx, c);
    f(&mut cx.ed.clips, &all, c, secs);
}
