use crate::{editor::Cx, naming, question::Question, toast::Tone};
use skald_edit::{Left, Over, Turned, actions::Author, left_alone};

const NAMED: usize = 4;

pub fn turn(cx: &mut Cx, forward: bool) {
    go(cx, forward, Over::Ask);
}
fn go(cx: &mut Cx, forward: bool, over: Over) {
    match naming::turn_of(cx, &Author::human(), forward, over) {
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        Ok(Turned::Nothing) => cx.ed.toasts.add(Tone::Info, nothing(cx, forward)),
        Ok(Turned::Clash { label, left }) => ask(cx, &label, &left),
        Ok(Turned::Done { label, left }) => {
            let verb = if forward { "Redone" } else { "Undone" };
            cx.ed.toasts.add(Tone::Info, format!("{verb}: {label}"));
            if let Some(text) = left_alone(&left) {
                let text = text[..1].to_uppercase() + &text[1..];
                cx.ed.toasts.add(Tone::Info, text);
            }
        }
    }
}
fn nothing(cx: &Cx, forward: bool) -> String {
    let (all, done) = cx.ed.docs.p.steps();
    let others = if forward { all.len() > done } else { done > 0 };
    match (others, forward) {
        (true, false) => "Nothing of yours to undo. History takes back what others did".into(),
        (true, true) => "Nothing of yours to redo. A click in History brings back the rest".into(),
        (false, false) => "Nothing to undo".into(),
        (false, true) => "Nothing to redo".into(),
    }
}
fn ask(cx: &mut Cx, label: &str, left: &[Left]) {
    let mut by: Vec<&str> = left.iter().map(|l| l.by.title()).collect();
    by.sort();
    by.dedup();
    let by = by.join(" and ");
    let mut what: Vec<String> = left.iter().take(NAMED).map(Left::what).collect();
    if left.len() > NAMED {
        what.push(format!("{} more", left.len() - NAMED));
    }
    cx.ed.question = Some(Question {
        title: format!("{by} changed this after you"),
        text: format!(
            "You want to take back: {label}. Since then {by} changed {}. Everything else goes back either way.",
            what.join(", ")
        ),
        answers: vec![
            ("Take back anyway", |cx| go(cx, false, Over::Take)),
            ("Leave that alone", |cx| go(cx, false, Over::Leave)),
            ("Cancel", |_| {}),
        ],
    });
}
