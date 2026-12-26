use super::Pick;
use crate::{editor::Cx, edits::objects::run, question::Question, toast::Tone};
use anyhow::Result;
use skald_edit::{Foreign, Item, Objects, Project, ThingId, json};
use std::collections::BTreeSet;

const NAMED: usize = 4;

pub struct Asked {
    all: Vec<Foreign>,
    picks: Vec<Pick>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Below {
    Nothing,
    MovesUp,
    GoesToo,
}

pub fn accept(cx: &mut Cx, picks: &[Pick], key: Option<&str>) {
    let all = cx.ed.review.chosen(picks);
    cx.ed.accepted(&all, key);
    cx.ed.review.accept(picks, key);
}
pub fn reject(cx: &mut Cx, picks: Vec<Pick>, key: Option<&str>) {
    let all = cx.ed.review.chosen(&picks);
    match key {
        Some(_) => back(cx, &all, &picks, key, Below::Nothing),
        None => ask(cx, all, picks),
    }
}
pub fn step_back(cx: &mut Cx, all: Vec<Foreign>) {
    let mut joined: Vec<Foreign> = vec![];
    for f in all {
        match joined.iter_mut().find(|j| j.thing == f.thing) {
            Some(j) => j.join(f),
            None => joined.push(f),
        }
    }
    joined.retain(|f| !f.is_nothing());
    ask(cx, joined, vec![]);
}
fn ask(cx: &mut Cx, all: Vec<Foreign>, picks: Vec<Pick>) {
    let kept = hanging(&cx.ed.docs.p, &all);
    if kept.is_empty() {
        return back(cx, &all, &picks, None, Below::Nothing);
    }
    let names: Vec<String> = kept.iter().take(NAMED).map(|i| cx.ed.docs.name(*i)).collect();
    let more = kept.len().saturating_sub(NAMED);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    cx.ed.review.asked = Some(Asked { all, picks });
    cx.ed.question = Some(Question {
        title: "Keep what stands below it?".into(),
        text: format!(
            "Something that goes away has objects below it that came from somebody else: {}{more}. They can move up to \
             what stands above it, and stay where they are in the world.",
            names.join(", ")
        ),
        answers: vec![
            ("Move them up", |cx| go_on(cx, Below::MovesUp)),
            ("Delete them too", |cx| go_on(cx, Below::GoesToo)),
            ("Cancel", |cx| cx.ed.review.asked = None),
        ],
    });
}
fn go_on(cx: &mut Cx, below: Below) {
    if let Some(Asked { all, picks }) = cx.ed.review.asked.take() {
        back(cx, &all, &picks, None, below);
    }
}
fn back(cx: &mut Cx, all: &[Foreign], picks: &[Pick], key: Option<&str>, below: Below) {
    let title = |f: &Foreign| f.name().unwrap_or_else(|| f.key.clone());
    let label = match (all, key) {
        ([], _) => return,
        ([one], Some(key)) => format!("Take back {key} of {}", title(one)),
        ([one], None) => format!("Take back the change to {}", title(one)),
        _ => format!("Take back {} changes", all.len()),
    };
    let left = cx.ed.edit(&label, |p| {
        match below {
            Below::Nothing => {}
            Below::MovesUp => move_up(p, all)?,
            Below::GoesToo => {
                for item in made(p, all) {
                    run(p, "object.delete", &[item], json!({}))?;
                }
            }
        }
        let mut left = vec![];
        for f in all.iter().rev() {
            left.extend(p.take_back(f, key)?.into_iter().map(|key| format!("{} {key}", title(f))));
        }
        Ok(left)
    });
    let Some(left) = left else { return };
    cx.ed.review.accept(picks, key);
    cx.ed.review.tidy(&cx.ed.docs.p);
    if !left.is_empty() {
        let text = format!("Left alone, because somebody changed it since: {}", left.join(", "));
        cx.ed.toasts.add(Tone::Info, text);
    }
}
fn new(all: &[Foreign]) -> BTreeSet<ThingId> {
    all.iter().filter(|f| f.added()).map(|f| f.thing).collect()
}
fn made(p: &Project, all: &[Foreign]) -> Vec<Item> {
    let gone = new(all);
    let is_below = |i: &Item| {
        let Some((o, at)) = p.object_at(*i) else { return true };
        let mut above = gone.iter().filter_map(|t| p.object_at(*t)).filter(|(other, _)| other.file() == o.file());
        above.any(|(_, above)| o.is_below(at, above))
    };
    gone.iter().map(|t| Item::from(*t)).filter(|i| !is_below(i)).collect()
}
fn hanging(p: &Project, all: &[Foreign]) -> Vec<Item> {
    let gone = new(all);
    let mut kept = vec![];
    for thing in &gone {
        let Some((o, i)) = p.object_at(*thing) else { continue };
        let mut open = o.below(i).to_vec();
        while let Some(i) = open.pop() {
            match o.own(i) {
                Some(id) if gone.contains(&id) => {}
                Some(id) => kept.push(id.into()),
                None => open.extend(o.below(i)),
            }
        }
    }
    kept
}
fn goes(o: &Objects, i: usize, gone: &BTreeSet<ThingId>) -> bool {
    let is_gone = |i: usize| o.own(i).is_some_and(|id| gone.contains(&id));
    is_gone(i) || (0..o.len()).any(|above| is_gone(above) && o.is_below(i, above))
}
fn move_up(p: &mut Project, all: &[Foreign]) -> Result<()> {
    let gone = new(all);
    for item in hanging(p, all) {
        let Some((o, i)) = p.object_at(item) else { continue };
        let mut above = o.parent(i);
        while let Some(at) = above.filter(|at| goes(&o, *at, &gone)) {
            above = o.parent(at);
        }
        let to = match above.filter(|at| !o.is_root(*at)) {
            Some(at) => json!({"to": p.object_address(&o, at)}),
            None => json!({"root": true}),
        };
        run(p, "object.move", &[item], to)?;
    }
    Ok(())
}
