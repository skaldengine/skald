use crate::{
    Editor,
    buttons::object,
    editor::{Ask, Cx},
    find,
    play::Mode,
    toast::Tone,
};
use anyhow::{Result, bail, ensure};
use skald_edit::{
    Item,
    actions::{Answer, Args, Author, Who},
    json,
};
use std::path::{Component, Path};

const LAST: usize = 5;

pub(super) fn drawn(_: &mut Editor, _: &Args) -> Result<Answer> {
    bail!("this needs the window of the editor, and nobody draws it here")
}
pub(super) fn state(ed: &mut Editor, _: &Args) -> Result<Answer> {
    let cam = ed.look.view();
    let round = |v: f32| (f64::from(v) * 1e3).round() / 1e3 + 0.0;
    let place = |v: glam::Vec3| v.to_array().map(round);
    let playing = match ed.play.mode {
        Mode::Edit => "no",
        Mode::Running => "yes",
        Mode::Paused => "paused",
    };
    let ways = &ed.review.ways.now;
    let mut last = ed.docs.p.own(&Author::human(), false);
    last.truncate(LAST);
    let more = Args::from(json!({
        "scene": ed.docs.scene,
        "selected": names(ed, ed.select.items()),
        "window": ed.keys.window,
        "playing": playing,
        "play_error": ed.play.error,
        "camera": {"pos": place(cam.pos), "look": place(cam.pivot()), "fov": round(cam.fov)},
        "size": ed.look.size,
        "unsaved": ed.docs.p.unsaved_files(),
        "to_review": ed.review.waits(),
        "review": ways.review,
        "ask_before_large_delete": ways.ask_before_large_delete,
        "agents_paused": ed.review.news.paused,
        "last_steps": last,
        "rev": ed.review.news.rev(),
    }));
    Ok(Answer { more: more.0, ..Answer::default() })
}
pub(super) fn select(ed: &mut Editor, args: &Args) -> Result<Answer> {
    let items = found(ed, args)?;
    let shown = names(ed, &items);
    if is_busy(ed) {
        return Ok(note(ed, &shown.join(", ")));
    }
    pick(ed, items);
    Ok(Answer::with("selected", json!(shown)))
}
pub(super) fn show(ed: &mut Editor, args: &Args) -> Result<Answer> {
    let items = found(ed, args)?;
    let shown = names(ed, &items);
    if is_busy(ed) {
        return Ok(note(ed, &shown.join(", ")));
    }
    pick(ed, items);
    ed.show.push("viewport".into());
    ed.run("view.focus");
    Ok(Answer::with("shown", json!(shown)))
}
pub(super) fn open(ed: &mut Editor, args: &Args) -> Result<Answer> {
    let place = args.text("place").unwrap_or_default().trim().replace('\\', "/");
    let split = place.rsplit_once(':').and_then(|(file, line)| Some((file, line.parse::<u32>().ok()?)));
    let (file, line) = split.map_or((place.as_str(), None), |(file, line)| (file, Some(line)));
    let inside = Path::new(file).components().all(|c| matches!(c, Component::Normal(_)));
    ensure!(inside && ed.docs.p.has(file), "there is no file '{file}' in the game. List them with: skald file list");
    if is_busy(ed) {
        return Ok(note(ed, &place));
    }
    if !opens(ed, file, line)? {
        bail!("no window of the editor shows {file}");
    }
    Ok(Answer::with("opened", json!(place)))
}
fn opens(ed: &mut Editor, file: &str, line: Option<u32>) -> Result<bool> {
    if ed.open_script(file, line) || ed.open_shader(file, line) {
        return Ok(true);
    }
    let Some(scene) = find::scene(file) else { return Ok(ed.show_file(file)) };
    if scene == ed.docs.scene {
        ed.show.push("viewport".into());
        if let Some(line) = line {
            find::pick(&mut Cx { ed: &mut *ed, live: None }, file, line);
            let by = ed.review.news.speaker.clone();
            ed.picked_by(&by);
        }
        return Ok(true);
    }
    ensure!(!ed.play.on(), "the game is running in the editor, so the scene stays. Try again when it has stopped");
    ed.ask(Ask::Scene(scene.into()));
    Ok(true)
}
fn pick(ed: &mut Editor, items: Vec<Item>) {
    ed.select.set(items);
    let by = ed.review.news.speaker.clone();
    ed.picked_by(&by);
}
fn found(ed: &Editor, args: &Args) -> Result<Vec<Item>> {
    let scene = &ed.docs.scene;
    if let Some(other) = args.text("scene").filter(|s| s != scene) {
        bail!("the editor shows the scene '{scene}'. Open the other one first: skald editor open scenes/{other}.toml");
    }
    let what = args.get("what").cloned().unwrap_or_default();
    let items = ed.docs.p.items_of(scene, &what)?;
    ensure!(!items.is_empty(), "nothing of this can be selected in the scene '{scene}'");
    Ok(items)
}
fn names(ed: &Editor, items: &[Item]) -> Vec<String> {
    let p = &ed.docs.p;
    let place = |i: &Item| p.info(i.thing).map(|i| format!("{}:{}", i.file, i.line));
    items.iter().filter_map(|i| object::named(p, *i).or_else(|| place(i))).collect()
}
pub(super) fn is_busy(ed: &Editor) -> bool {
    let news = &ed.review.news;
    let holds = ed.docs.p.is_open() || ed.editing.is_some() || ed.look.busy;
    news.speaker.kind == Who::Agent && (holds || ed.question.is_some() || news.typing)
}
pub(super) fn note(ed: &mut Editor, what: &str) -> Answer {
    let by = ed.review.news.speaker.clone();
    ed.toasts.add(Tone::Agent, format!("{} wants to show you: {what}", by.title()));
    let warnings = vec!["the human is typing or moving something, so they only got a note about it".into()];
    Answer { warnings, ..Answer::with("noted", json!(what)) }
}
