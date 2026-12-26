use crate::{
    Editor, action,
    actions::{run, ways},
    editor::{Ask, Cx},
    play::{Mode, Start},
};
use anyhow::{Result, bail, ensure};
use skald_edit::{
    Value,
    actions::{Answer, Args, Who},
    json,
};

const MOST: u32 = 36_000;
const TELL: &str = "'skald editor state' says how it goes, also when the game stops with an error";

fn speaks(ed: &Editor) -> Option<String> {
    let by = &ed.review.news.speaker;
    (by.kind == Who::Agent).then(|| by.title())
}
fn free(ed: &Editor) -> Result<()> {
    let is_agent = speaks(ed).is_some();
    ensure!(!is_agent || !run::is_busy(ed), "the human is typing or moving something. Try again in a moment");
    ensure!(
        !is_agent || !ed.play.captured || ed.play.by_agent,
        "the human is playing right now, so the game is theirs. Try again when they have stopped"
    );
    Ok(())
}
fn plays(ed: &Editor) -> Result<()> {
    ensure!(ed.play.on(), "the game does not run in the editor. Start it with: skald editor play");
    Ok(())
}
fn told(playing: &str) -> Answer {
    let mut answer = Answer::with("playing", json!(playing));
    answer.more.insert("next".into(), json!(TELL));
    answer
}
pub(super) fn play(ed: &mut Editor, args: &Args) -> Result<Answer> {
    free(ed)?;
    match ed.play.mode {
        Mode::Paused => ed.ask(Ask::Pause(false)),
        Mode::Running => {}
        Mode::Edit => {
            ed.play.by_agent = speaks(ed).is_some();
            ed.ask(Ask::Play(if args.text("from") == Some("camera") { Start::Camera } else { Start::Scene }));
        }
    }
    Ok(told("yes"))
}
pub(super) fn stop(ed: &mut Editor, _: &Args) -> Result<Answer> {
    free(ed)?;
    plays(ed)?;
    ed.ask(Ask::Stop);
    let mut answer = Answer::with("playing", json!("no"));
    let next = "what was changed meanwhile waits: skald editor changes, then skald editor keep or discard";
    answer.more.insert("next".into(), json!(next));
    Ok(answer)
}
pub(super) fn pause(ed: &mut Editor, _: &Args) -> Result<Answer> {
    free(ed)?;
    plays(ed)?;
    ed.ask(Ask::Pause(true));
    Ok(told("paused"))
}
pub(super) fn step(ed: &mut Editor, args: &Args) -> Result<Answer> {
    free(ed)?;
    plays(ed)?;
    let frames = args.number("seconds").map(|s| s * 60.0).or(args.number("frames")).unwrap_or(1.0);
    let frames = (frames.round().max(1.0) as u32).min(MOST);
    if ed.play.mode == Mode::Running {
        ed.ask(Ask::Pause(true));
    }
    ed.ask(Ask::Step(frames));
    let mut answer = told("paused");
    answer.more.insert("frames".into(), json!(frames));
    Ok(answer)
}
pub(super) fn changes(ed: &mut Editor, _: &Args) -> Result<Answer> {
    Ok(Answer::with("changes", ed.told_changes()))
}
pub(super) fn keep(ed: &mut Editor, args: &Args) -> Result<Answer> {
    decides(ed)?;
    let count = ed.told_changes().as_array().map_or(0, Vec::len);
    let mut on = vec![args.get("numbers").is_none(); count];
    let said = match args.get("numbers") {
        Some(Value::Array(all)) => all.clone(),
        Some(one) => vec![one.clone()],
        None => vec![],
    };
    for word in said.iter().filter_map(Value::as_str).flat_map(|w| w.split([',', ' '])).filter(|w| !w.is_empty()) {
        let nr = word.parse::<usize>().ok().filter(|n| (1..=count).contains(n));
        let Some(nr) = nr else {
            bail!("'{word}' is no number from 1 to {count}. List them with: skald editor changes")
        };
        on[nr - 1] = true;
    }
    let kept = on.iter().filter(|on| **on).count();
    ensure!(kept > 0, "nothing was changed while the game ran");
    if !args.yes("dry") {
        by_speaker(ed, |ed| ed.keep_those(on))?;
    }
    Ok(Answer::with("kept", json!(kept)))
}
pub(super) fn discard(ed: &mut Editor, args: &Args) -> Result<Answer> {
    decides(ed)?;
    let all = ed.told_changes();
    if !args.yes("dry") {
        by_speaker(ed, |ed| {
            ed.discard_changes();
            Ok(())
        })?;
    }
    Ok(Answer::with("discarded", all))
}
fn decides(ed: &Editor) -> Result<()> {
    ensure!(!ed.play.on(), "the game still runs. Stop it first: skald editor stop");
    ensure!(
        speaks(ed).is_none() || !ed.review.ways.asks(),
        "here the human looks at every change first, so they choose in the window Play changes what stays"
    );
    ensure!(ed.has_played(), "no changes from playing wait");
    free(ed)
}
fn by_speaker(ed: &mut Editor, work: impl FnOnce(&mut Editor) -> Result<()>) -> Result<()> {
    let (was_dirty, before) = (!ed.was_saved_before_play(), ed.docs.p.newest_step());
    let by = ed.review.news.speaker.clone();
    let voice = ed.docs.p.speak_as(&by);
    let done = work(ed);
    ed.docs.p.end_speaking(voice);
    ed.heed_others(before);
    if !was_dirty {
        ed.save();
    }
    done
}
pub(super) fn go(ed: &mut Editor, args: &Args) -> Result<Answer> {
    let id = args.text("id").unwrap_or_default();
    ways::can_run(id)?;
    if run::is_busy(ed) {
        return Ok(run::note(ed, id));
    }
    let can = action::find(id).is_some_and(|a| (a.on)(&Cx { ed: &mut *ed, live: None }));
    ed.run(id);
    let mut answer = Answer::with("ran", json!(id));
    if !can {
        answer.warnings.push("its button is grey at this moment, so perhaps nothing happened".into());
    }
    Ok(answer)
}
pub(super) fn commands(_: &mut Editor, args: &Args) -> Result<Answer> {
    Ok(Answer::with("commands", ways::table(args.text("find").unwrap_or_default())))
}
