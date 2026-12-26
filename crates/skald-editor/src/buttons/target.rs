use super::{Button, Context, all, is_built};
use crate::{
    action::{self, Action},
    editor::Cx,
    keys::Chord,
};
use std::borrow::Cow;

const NEW_FILE: &str = "Object/New file";

#[derive(Clone, Copy)]
pub enum Target {
    Action(&'static Action),
    Button(&'static Button),
}
impl Target {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Action(a) => a.id,
            Self::Button(b) => b.id,
        }
    }
    pub fn title(&self) -> &'static str {
        match self {
            Self::Action(a) => a.title,
            Self::Button(b) => b.title,
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Action(a) => a.icon,
            Self::Button(b) => b.icon,
        }
    }
    pub fn menu(&self) -> Cow<'static, str> {
        let menu = match self {
            Self::Action(a) => a.menu,
            Self::Button(b) => b.menu,
        };
        if menu == "Create" && self.title().starts_with("New ") && self.id() != "model.new" {
            return Cow::Borrowed(NEW_FILE);
        }
        let moved = |from: &str, to: &str| menu.strip_prefix(from).map(|rest| format!("{to}{rest}"));
        moved("Create", "Object").or_else(|| moved("Play", "Tools/Play")).map_or(Cow::Borrowed(menu), Cow::Owned)
    }
    pub fn rank(&self) -> u8 {
        match self.id() {
            "make.empty" | "make.child" => 0,
            id if id.starts_with("edit.") => 3,
            _ if self.menu() == NEW_FILE => 2,
            _ => 1,
        }
    }
    pub fn has_gap(&self) -> bool {
        match self {
            Self::Action(a) => a.gap,
            Self::Button(b) => b.gap,
        }
    }
    pub fn is_checked(&self, cx: &Cx) -> Option<bool> {
        match self {
            Self::Action(a) => a.checked.map(|c| c(cx)),
            Self::Button(b) => b.checked.map(|c| c(cx)),
        }
    }
    pub fn is_ready(&self, cx: &Cx) -> bool {
        match self {
            Self::Action(a) => (a.on)(cx),
            Self::Button(b) => is_built(b.run) && (b.fill)(cx).is_some(),
        }
    }
    pub fn usual(&self) -> Vec<(Context, Chord)> {
        match self {
            Self::Action(a) => {
                let everywhere = Chord::parse(a.keys).map(|c| (Context::Global, c));
                everywhere.into_iter().chain(all().filter(|b| b.id == a.id).flat_map(keys_of)).collect()
            }
            Self::Button(b) => keys_of(b).collect(),
        }
    }
}
fn keys_of(b: &'static Button) -> impl Iterator<Item = (Context, Chord)> {
    b.keys.iter().filter_map(|(w, c)| Some((*w, Chord::parse(c)?)))
}
pub fn targets() -> impl Iterator<Item = Target> {
    let more = all().filter(|b| action::find(b.id).is_none());
    action::all().iter().copied().map(Target::Action).chain(more.map(Target::Button))
}
