mod context;
pub mod object;
mod target;

pub use context::Context;
pub use target::{Target, targets};

use crate::{action, actions, editor::Cx, keys::Chord};
use anyhow::Result;
use skald_edit::actions::{self as project, Answer, Args, Author};
use std::collections::BTreeMap;

pub struct Button {
    pub id: &'static str,
    pub run: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub menu: &'static str,
    pub gap: bool,
    pub keys: &'static [(Context, &'static str)],
    pub fill: fn(&Cx) -> Option<Args>,
    pub checked: Option<fn(&Cx) -> bool>,
}
impl Button {
    pub const fn new(run: &'static str, title: &'static str) -> Self {
        Self {
            id: run,
            run,
            title,
            icon: "",
            menu: "",
            gap: false,
            keys: &[],
            fill: |_| Some(Args::default()),
            checked: None,
        }
    }
    pub const fn id(self, id: &'static str) -> Self {
        Self { id, ..self }
    }
    pub const fn icon(self, icon: &'static str) -> Self {
        Self { icon, ..self }
    }
    pub const fn menu(self, menu: &'static str) -> Self {
        Self { menu, ..self }
    }
    pub const fn gap(self) -> Self {
        Self { gap: true, ..self }
    }
    pub const fn keys(self, keys: &'static [(Context, &'static str)]) -> Self {
        Self { keys, ..self }
    }
    pub const fn fill(self, fill: fn(&Cx) -> Option<Args>) -> Self {
        Self { fill, ..self }
    }
    pub const fn toggle(self, checked: fn(&Cx) -> bool) -> Self {
        Self { checked: Some(checked), ..self }
    }
    pub fn press(&self, cx: &mut Cx) -> Result<Option<Answer>> {
        match (self.fill)(cx) {
            Some(args) => run(cx, self.run, &args).map(Some),
            None => Ok(None),
        }
    }
}

pub const LISTS: &[&[Button]] = &[
    crate::play::BUTTONS,
    crate::drag::BUTTONS,
    crate::library::BUTTONS,
    crate::screens::BUTTONS,
    crate::packages::BUTTONS,
    crate::versions::BUTTONS,
    crate::build::BUTTONS,
    crate::debug::BUTTONS,
];

pub fn all() -> impl Iterator<Item = &'static Button> {
    LISTS.iter().copied().flatten()
}

pub fn run(cx: &mut Cx, name: &str, args: &Args) -> Result<Answer> {
    if let Some(a) = action::find(name).filter(|_| !is_command(name)) {
        cx.act(a);
        return Ok(Answer::default());
    }
    if name.starts_with("editor.") {
        cx.ed.review.news.speaker = Author::human();
        project::act(actions::ALL, cx.ed, name, args)
    } else {
        cx.ed.docs.p.act(name, args)
    }
}

pub fn is_built(name: &str) -> bool {
    let of_editor = actions::ALL.iter().any(|a| a.name == name && a.run.is_some());
    let of_project = project::ALL.iter().any(|a| a.name == name && a.run.is_some());
    of_editor || of_project || !is_command(name) && action::find(name).is_some()
}
fn is_command(name: &str) -> bool {
    actions::ALL.iter().any(|a| a.name == name) || project::ALL.iter().any(|a| a.name == name)
}

pub fn faults<'a>(buttons: impl IntoIterator<Item = &'a Button>) -> Vec<String> {
    let mut out = vec![];
    let mut taken: BTreeMap<(Context, String), &str> = BTreeMap::new();
    let mut ids: Vec<&str> = vec![];
    for b in buttons {
        if ids.contains(&b.id) {
            out.push(format!("Two buttons are called '{}', give one of them another id", b.id));
        }
        ids.push(b.id);
        if !is_command(b.run) && action::find(b.run).is_none() {
            out.push(format!("The button '{}' runs '{}', which does not exist", b.title, b.run));
        }
        for (context, keys) in b.keys {
            let Some(chord) = Chord::parse(keys) else {
                out.push(format!("The button '{}' has the key '{keys}', which does not exist", b.title));
                continue;
            };
            if let Some(other) = taken.insert((*context, chord.name()), b.title) {
                out.push(format!("'{other}' and '{}' share {} in {}", b.title, chord.name(), context.title()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::actions::Effect;
    #[test]
    fn every_button_names_something_that_exists() {
        assert_eq!(faults(all()), Vec::<String>::new());
    }
    #[test]
    fn the_same_key_may_mean_two_things_in_two_windows() {
        const GOOD: &[Button] = &[
            Button::new("object.group", "Group").keys(&[(Context::Scene, "Ctrl+Shift+G"), (Context::Global, "Ctrl+G")]),
            Button::new("editor.show", "Show").keys(&[(Context::Hierarchy, "Ctrl+Shift+G")]),
            Button::new("palette", "Search"),
        ];
        assert_eq!(faults(GOOD), Vec::<String>::new());
        const BAD: &[Button] = &[
            Button::new("object.copy", "Copy").keys(&[(Context::Scene, "Ctrl+Shift+G")]),
            Button::new("object.fly", "Fly").keys(&[(Context::Scene, "Shift+Ctrl+G"), (Context::Files, "Ctrl+Nose")]),
        ];
        assert_eq!(
            faults(BAD),
            [
                "The button 'Fly' runs 'object.fly', which does not exist",
                "'Copy' and 'Fly' share Ctrl+Shift+G in Scene",
                "The button 'Fly' has the key 'Ctrl+Nose', which does not exist",
            ]
        );
    }
    #[test]
    fn the_window_with_the_focus_is_asked_first() {
        let order = |c: Context| c.order().collect::<Vec<_>>();
        assert_eq!(order(Context::Files), [Context::Files, Context::Global]);
        assert_eq!(order(Context::Global), [Context::Global]);
        assert_eq!(Context::ALL.map(|c| c as usize), [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!((Context::of("outline"), Context::of("console")), (Context::Hierarchy, Context::Global));
    }
    #[test]
    fn the_manual_names_every_command_and_context() {
        let page = include_str!("../../../../docs/en/editor-commands.md");
        for a in actions::ALL {
            assert!(page.contains(&format!("`{}", a.name.replace('.', " "))), "{}", a.name);
        }
        for c in Context::ALL {
            let id = serde_json::to_value(c).unwrap();
            assert!(page.contains(&format!("| `{}` |", id.as_str().unwrap())), "{}", c.title());
        }
    }
    #[test]
    fn commands_of_the_editor_change_no_file_but_what_was_played() {
        for a in actions::ALL {
            assert!(a.name.starts_with("editor.") && !a.help.is_empty(), "{}", a.name);
            let chooses = ["editor.keep", "editor.discard"].contains(&a.name);
            assert_eq!(a.effect == Effect::Changes, chooses, "{}", a.name);
            assert!(a.all_args().all(|x| !x.help.is_empty()), "{}", a.name);
            assert!(project::ALL.iter().all(|p| p.name != a.name), "{}", a.name);
        }
    }
}
