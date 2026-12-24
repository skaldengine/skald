//! Schritte mit einem Shader des Spiels, die zur Szene gehören statt an einen Ort: über das ganze Bild und mit Speicher.
use super::{new, run};
use crate::{action::Action, beside, editor::Cx, theme::icons};
use anyhow::{Context, Result, ensure};
use skald_edit::{ThingId, json};
use skald_render::Hook;
use std::collections::HashSet;

const MENU: &str = "Create/Shaders of the game";

pub const ACTIONS: &[Action] = &[
    new("make.screen", "Step over the whole picture", MENU, icons::FRAME_CORNERS, |cx| {
        run(cx, "Create a step over the picture", |cx| step(cx, "screen", Hook::Screen))
    }),
    new("make.picture", "Picture that a shader draws and others read", MENU, icons::IMAGE, |cx| {
        run(cx, "Create a picture of the game", |cx| step(cx, "screen", Hook::Draw))
    }),
    new("make.light", "Light of your own, for a drawn look", MENU, icons::SUN, |cx| {
        run(cx, "Create a light of the game", |cx| step(cx, "screen", Hook::Light))
    }),
    new("make.compute", "Step with a memory, for waves, tracks and growth", MENU, icons::GRID_FOUR, |cx| {
        run(cx, "Create a step with a memory", |cx| step(cx, "compute", Hook::Cell))
    }),
];

/// Mit dem ersten passenden Shader, den die Szene noch nicht benutzt
fn step(cx: &mut Cx, key: &str, hook: Hook) -> Result<ThingId> {
    ensure!(cx.ed.docs.inside.is_none(), "A prefab cannot contain such a step. Leave it first");
    let live = cx.live.as_ref().context("The scene is still loading, try again in a moment")?;
    let all: Vec<String> = live.game.world.borrow().shaders(|d| hook.has(d)).cloned().collect();
    ensure!(
        !all.is_empty(),
        "No shader of the game has a function `{key}`. Write one into shaders/ first, see `skald docs shaders`",
        key = match hook {
            Hook::Cell => "cell",
            Hook::Light => "light",
            Hook::Draw => "draw",
            _ => "screen",
        }
    );
    let list = cx.ed.docs.list();
    let own = || list.iter().filter(|i| i.key == key && i.file.starts_with("scenes/"));
    let of = |k: &str| -> HashSet<String> {
        own().filter_map(|i| cx.ed.docs.p.get(i.id, k)?.as_str().map(String::from)).collect()
    };
    let (used, names) = (of("shader"), of("name"));
    let shader = all.iter().find(|s| !used.contains(*s)).unwrap_or(&all[0]).clone();
    // Shader lesen einen Speicher unter seinem Namen, Skripte einen zweiten Schritt mit demselben Shader
    let first = called(&shader, key);
    let more = (2..).map(|n| format!("{first}{n}"));
    let taken = |n: &String| names.contains(n) || key == "screen" && used.contains(n);
    let name = std::iter::once(first.to_string()).chain(more).find(|n| !taken(n)).unwrap_or_default();
    let mut v = json!({ "shader": shader });
    if key == "compute" || name != shader {
        v["name"] = name.into();
    }
    if hook == Hook::Draw {
        v["picture"] = json!({});
    }
    if hook == Hook::Light {
        v["at"] = "light".into();
    }
    let file = cx.ed.docs.main();
    Ok(beside::add(&mut cx.ed.docs.p, &[file], key, v)?.thing)
}
/// Name eines neuen Schritts. Ein Speicher heißt wie die Datei: In allen ihren Fassungen steht dasselbe `Grid ripples;`,
/// und `ripples:wide` könnte dort niemand schreiben
fn called<'a>(shader: &'a str, key: &str) -> &'a str {
    if key == "compute" { shader.split(':').next().unwrap_or(shader) } else { shader }
}

#[test]
fn a_memory_has_a_name_that_shaders_can_write() {
    let name = called("ripples:wide", "compute");
    let d = skald_render::ComputeDesc { name: name.into(), shader: "ripples:wide".into(), ..Default::default() };
    skald_render::ComputeDesc::check_all(&[d]).unwrap();
    assert_eq!((name, called("ripples:wide", "screen")), ("ripples", "ripples:wide"));
}
