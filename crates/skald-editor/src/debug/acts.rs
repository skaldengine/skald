use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    prompt::Prompt,
    theme::icons,
    toast::Tone,
};
use skald_core::script::{
    self,
    debug::{self, Break, Go, nearest},
};

pub enum Aim {
    Value(u32, String),
    When(String, u32),
    From(String, u32),
    Log(String, u32),
}

const fn step(id: &'static str, title: &'static str, keys: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, keys, run).menu("Play").when(|cx| cx.ed.debug.is_stopped())
}
pub const ACTIONS: &[Action] = &[
    step("debug.over", "Run to the next line", "F10", |cx| cx.ed.ask(Ask::Go(Go::Over)))
        .icon(icons::ARROW_BEND_DOWN_RIGHT)
        .gap(),
    step("debug.into", "Go into the function", "F11", |cx| cx.ed.ask(Ask::Go(Go::Into))).icon(icons::ARROW_LINE_DOWN),
    step("debug.out", "Run until the function ends", "Shift+F11", |cx| cx.ed.ask(Ask::Go(Go::Out)))
        .icon(icons::ARROW_LINE_UP),
    Action::new("debug.pause", "Stop at the next line of a script", "", |_| debug::pause())
        .icon(icons::HAND_PALM)
        .menu("Play")
        .when(|cx| cx.ed.play.runs() && debug::attached()),
    Action::new("debug.mark", "Set or remove a breakpoint", "", |cx| {
        let file = cx.ed.code.file.clone();
        let (at, line) = &cx.ed.debug.cursor;
        let line = if *at == file { *line } else { 1 };
        cx.ed.turn_mark(&file, line);
    })
    .icon(icons::RECORD)
    .menu("Play")
    .when(|cx| cx.ed.code.file.ends_with(".luau")),
    Action::new("debug.clear", "Remove all breakpoints", "", |cx| {
        for f in cx.ed.debug.marks.clear() {
            cx.ed.marks_changed(&f);
        }
    })
    .icon(icons::TRASH)
    .menu("Play")
    .when(|cx| !cx.ed.debug.marks.is_empty()),
    Action::new("debug.errors", "Stop where a script goes wrong", "", |cx| {
        let on = !cx.ed.debug.marks.errors;
        cx.ed.debug.marks.errors = on;
        cx.ed.keep_marks();
        if debug::attached() {
            debug::catch(on, false);
        } else if on && cx.ed.play.on() {
            cx.ed.toasts.add(Tone::Info, "This counts from the next start of the game");
        }
    })
    .icon(icons::BUG)
    .menu("Play")
    .toggle(|cx| cx.ed.debug.marks.errors),
];

impl Editor {
    pub(super) fn turn_mark(&mut self, file: &str, line: u32) {
        let text = self.docs.p.text(file).unwrap_or_default();
        let marks = &mut self.debug.marks;
        marks.follow(file, &text);
        if marks.at(file, line).is_some() {
            marks.remove(file, line);
        } else {
            let at = match nearest(file, &text, line) {
                Ok(Some(n)) => n,
                Ok(None) => {
                    let t = format!("There is no code in line {line} or after it, so nothing could stop there");
                    return self.toasts.add(Tone::Info, t);
                }
                Err(_) => line,
            };
            marks.set(file, at, |_| {});
        }
        self.marks_changed(file);
    }
    fn write_mark(&mut self, file: &str, line: u32, f: impl FnOnce(&mut Break)) {
        self.debug.marks.set(file, line, f);
        self.marks_changed(file);
    }
}

pub(super) fn ask(cx: &mut Cx, aim: Aim, now: &str) {
    let (title, hint) = match &aim {
        Aim::Value(_, name) => (format!("Change {name}"), "Any piece of Luau: 100, \"red\" or v3(0, 1, 0)"),
        Aim::When(_, n) => (format!("Line {n}: stop only when"), "This has to be true, for example hp < 10"),
        Aim::From(_, n) => (format!("Line {n}: stop from which time on"), "5 lets it pass four times. Empty: always"),
        Aim::Log(_, n) => {
            (format!("Line {n}: write instead of stopping"), "Into the console, for example hp is {hp} at {hero.pos}")
        }
    };
    cx.ed.prompt = Some(Prompt::new(&title, hint, now, told));
    cx.ed.debug.aim = Some(aim);
}
fn told(cx: &mut Cx, text: &str) {
    let some = Some(text.trim().to_string()).filter(|t| !t.is_empty());
    match cx.ed.debug.aim.take() {
        Some(Aim::Value(inside, name)) => match debug::change(inside, &name, text) {
            Ok(_) => cx.ed.debug.seen.renew(),
            Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{name} stays as it is: {e:#}")),
        },
        Some(Aim::When(file, line)) => {
            if let Some(Err(e)) = some.as_ref().map(|t| script::syntax("condition", &format!("return {t}"))) {
                return cx.ed.toasts.add(Tone::Bad, format!("This is not a condition: {e:#}"));
            }
            cx.ed.write_mark(&file, line, |b| b.condition = some);
        }
        Some(Aim::From(file, line)) => {
            let n = some.as_ref().map(|t| t.parse::<u32>());
            if matches!(n, Some(Err(_))) {
                return cx.ed.toasts.add(Tone::Bad, "Write a whole number, for example 5");
            }
            cx.ed.write_mark(&file, line, |b| b.hits = n.and_then(|n| n.ok()).filter(|n| *n > 1));
        }
        Some(Aim::Log(file, line)) => cx.ed.write_mark(&file, line, |b| b.log = some),
        None => {}
    }
}
