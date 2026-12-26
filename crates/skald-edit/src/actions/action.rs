use super::{Answer, Arg, Args, Kind, screen};
use crate::Project;
use anyhow::{Result, anyhow, bail};
use skald_core::scene::object::closest;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Reads,
    Changes,
    Runs,
    Shows,
}

pub struct Action<C: 'static = Project> {
    pub name: &'static str,
    pub help: &'static str,
    pub args: &'static [Arg],
    pub effect: Effect,
    pub run: Option<fn(&mut C, &Args) -> Result<Answer>>,
}

const DRY: Arg = Arg::flag("dry", Kind::YesNo, "Only say what would change");
const OVER: Arg =
    Arg::flag("over", Kind::YesNo, "Also where somebody else changed the same value since you last looked");
const SCENE: Arg = Arg::flag("scene", Kind::Text, "Scene in which the address is looked up");

impl<C> Action<C> {
    pub fn group(&self) -> &'static str {
        self.name.split_once('.').map_or(self.name, |(group, _)| group)
    }
    pub fn all_args(&self) -> impl Iterator<Item = &Arg> {
        let is_address = |a: &Arg| matches!(a.kind, Kind::Address | Kind::Several | Kind::Addresses);
        let scene = self.args.iter().any(is_address).then_some(&SCENE);
        let screen = screen::knows(self.name).then_some(&screen::IN);
        let changes = self.effect == Effect::Changes;
        let values = changes && !matches!(self.group(), "assets" | "editor" | "file" | "git" | "package");
        let common = changes.then_some(&DRY).into_iter().chain(values.then_some(&OVER));
        self.args.iter().chain(scene).chain(screen).chain(common)
    }
    pub fn check(&self, args: &Args) -> Result<()> {
        for (key, value) in &args.0 {
            let Some(arg) = self.all_args().find(|a| a.name == key) else {
                let near = closest(key, self.all_args().map(|a| a.name));
                let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
                bail!("{} has no argument '{key}'{near}", self.name);
            };
            arg.check(value).map_err(|e| anyhow!("{}: {e}", self.name))?;
        }
        match self.args.iter().find(|a| a.must && !args.0.contains_key(a.name)) {
            Some(a) => bail!("{} needs '{}': {}", self.name, a.name, a.help),
            None => Ok(()),
        }
    }
}

const OTHER_WORDS: [(&str, &str); 3] =
    [("file.rename", "file.move"), ("file.remove", "file.delete"), ("scene.rename", "file.move")];

pub fn meant<'a>(name: &str, among: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let word = OTHER_WORDS.iter().find(|w| w.0 == name).map_or(name, |w| w.1);
    closest(word, among)
}
pub fn find<'a, C>(table: &'a [Action<C>], name: &str) -> Result<&'a Action<C>> {
    table.iter().find(|a| a.name == name).ok_or_else(|| match meant(name, table.iter().map(|a| a.name)) {
        Some(near) => anyhow!("there is no command '{name}', did you mean '{near}'?"),
        None => anyhow!("there is no command '{name}'"),
    })
}
pub fn act<C>(table: &[Action<C>], on: &mut C, name: &str, args: &Args) -> Result<Answer> {
    let action = find(table, name)?;
    action.check(args)?;
    match action.run {
        Some(run) => run(on, args),
        None => bail!("'{name}' is not built yet"),
    }
}
