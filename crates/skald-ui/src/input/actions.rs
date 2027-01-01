mod example;
mod wheel;

use super::Bits;
use crate::{Folder, words::Words};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_packages::Packages;
use std::collections::BTreeSet;

const MOST: usize = Bits::BITS as usize;
pub const PULLS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Device {
    Keys,
    Pad,
    Wheel,
}
impl Device {
    pub const ALL: [Self; 3] = [Self::Keys, Self::Pad, Self::Wheel];
    pub fn name(self) -> &'static str {
        ["keys", "pad", "wheel"][self as usize]
    }
    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == name)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Action {
    pub name: String,
    pub label: Words,
    pub group: String,
    pub keys: Vec<String>,
    pub keys2: Vec<String>,
    pub pad: Vec<String>,
    pub wheel: Vec<String>,
    pub hold: bool,
    pub analog: bool,
    pub fixed: bool,
    pub off: bool,
    pub touch: Option<Words>,
    #[serde(skip)]
    pub(super) rank: usize,
    #[serde(skip)]
    told: bool,
}
pub(super) const ALWAYS: [&str; 5] = ["left", "right", "up", "down", "pause"];
impl Action {
    pub fn on(&self, d: Device) -> &[String] {
        match d {
            Device::Keys => &self.keys,
            Device::Pad => &self.pad,
            Device::Wheel => &self.wheel,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    name: String,
    label: Option<Words>,
    group: Option<String>,
    keys: Option<Vec<String>>,
    keys2: Option<Vec<String>>,
    pad: Option<Vec<String>>,
    wheel: Option<Vec<String>>,
    hold: Option<bool>,
    analog: Option<bool>,
    fixed: Option<bool>,
    touch: Option<Words>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Group {
    pub name: String,
    pub label: Words,
    pub alone: bool,
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LookSpeed {
    pub mouse: f32,
    pub pad: [f32; 2],
}
impl Default for LookSpeed {
    fn default() -> Self {
        Self { mouse: 0.075, pad: [190.0, 133.0] }
    }
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct LookChange {
    mouse: Option<f32>,
    pad: Option<[f32; 2]>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    only: Option<Vec<String>>,
    #[serde(default)]
    look: LookChange,
    #[serde(default)]
    group: Vec<Group>,
    #[serde(default)]
    action: Vec<Change>,
}

#[derive(Clone, Debug, Default)]
pub struct Actions {
    pub list: Vec<Action>,
    pub groups: Vec<Group>,
    pub look: LookSpeed,
}
impl Actions {
    pub fn builtin() -> Self {
        let mut a = Self::default();
        a.add(include_str!("actions.toml")).expect("actions.toml");
        a.list.iter_mut().for_each(|a| a.rank = 0);
        a
    }
    pub fn of(a: &Folder) -> Result<Self> {
        let text = if a.has("input.toml") { a.text("input.toml")? } else { String::new() };
        let mut all = Self::under(&a.packs)?;
        all.add(&text).with_context(|| format!("error in {}", a.game.join("input.toml").display()))?;
        Ok(all)
    }
    pub(crate) fn under(packs: &Packages) -> Result<Self> {
        let engine = Self::builtin();
        let mut all = engine.clone();
        for (at, text) in packs.layers("input.toml")? {
            let by = packs.owner(&at).unwrap_or_default();
            let may = |kind: &str, name: &str| packs.may_replace(kind, name, by);
            all.add_package(&text, &engine, may).with_context(|| format!("error in {}", at.display()))?;
        }
        Ok(all)
    }
    fn add_package(&mut self, text: &str, engine: &Self, may: impl Fn(&str, &str) -> Result<()>) -> Result<()> {
        let f: File = toml::from_str(text)?;
        ensure!(f.only.is_none(), "a package cannot say only, that is for input.toml of the game. Leave it out");
        let fixed = f.action.iter().find(|c| c.fixed.is_some());
        ensure!(
            fixed.is_none(),
            "Action '{}': a package cannot say fixed, the player may always change its keys. Leave it out",
            fixed.map_or("", |c| c.name.as_str())
        );
        ensure!(
            f.look.mouse.is_none() && f.look.pad.is_none(),
            "a package cannot say [look], how fast the view turns is for input.toml of the game. Leave it out"
        );
        let groups = f.group.iter().filter(|g| engine.groups.iter().any(|o| o.name == g.name));
        groups.map(|g| may("groups", &g.name)).collect::<Result<()>>()?;
        let actions = f.action.iter().filter(|c| engine.index(&c.name).is_some());
        actions.map(|c| may("actions", &c.name)).collect::<Result<()>>()?;
        self.add(text)
    }
    pub fn with(text: &str) -> Result<Self> {
        let mut all = Self::builtin();
        all.add(text)?;
        Ok(all)
    }
    pub(crate) fn add(&mut self, text: &str) -> Result<()> {
        self.take(toml::from_str(text)?)
    }
    fn take(&mut self, f: File) -> Result<()> {
        self.look =
            LookSpeed { mouse: f.look.mouse.unwrap_or(self.look.mouse), pad: f.look.pad.unwrap_or(self.look.pad) };
        for g in f.group {
            match self.groups.iter_mut().find(|h| h.name == g.name) {
                Some(h) => *h = Group { alone: g.alone || h.alone, ..g },
                None => self.groups.push(g),
            }
        }
        if let Some(only) = f.only {
            only.iter().try_for_each(|n| self.bit(n).map(|_| ()))?;
            let named = |n: &String| only.contains(n) || f.action.iter().any(|c| c.name == *n);
            let builtin = Self::builtin().list.len();
            for a in self
                .list
                .iter_mut()
                .take(builtin)
                .filter(|a| !a.fixed && !ALWAYS.contains(&&a.name[..]) && !named(&a.name))
            {
                (a.keys, a.pad, a.wheel, a.off) = (vec![], vec![], vec![], true);
            }
        }
        for c in f.action {
            let k = self.index(&c.name).unwrap_or_else(|| {
                let label = Words::One(c.name.clone());
                self.list.push(Action { name: c.name.clone(), label, group: "world".into(), ..Default::default() });
                self.list.len() - 1
            });
            self.change(k, c)?;
        }
        let known: BTreeSet<_> = self.groups.iter().map(|g| &g.name).collect();
        for a in &self.list {
            ensure!(known.contains(&a.group), "Action '{}': there is no [[group]] named '{}'", a.name, a.group);
        }
        ensure!(self.list.len() <= MOST, "There are {} actions, at most {MOST} are possible", self.list.len());
        let pulls = self.list.iter().filter(|a| a.analog).count();
        ensure!(pulls <= PULLS, "{pulls} actions are analog, at most {PULLS} are possible");
        Ok(())
    }
    fn change(&mut self, k: usize, c: Change) -> Result<()> {
        let word = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let number = c.name.starts_with(|x: char| x.is_ascii_digit());
        ensure!(
            word(&c.name) && !number && !["pad", "touch", "x", "y", "look_x", "look_y", "wheel"].contains(&&c.name[..]),
            "'{}' is not a possible name for an action, use letters, digits and _",
            c.name
        );
        let last = self.list.iter().map(|a| a.rank).max().unwrap_or(0);
        let a = &mut self.list[k];
        (a.rank, a.touch) = (last + 1, c.touch.or(a.touch.take()));
        let own = !a.fixed;
        let same = c.keys.is_none() && c.pad.is_none() && c.wheel.is_none();
        ensure!(own || same, "The keys of '{}' cannot be changed", c.name);
        (a.label, a.group) = (c.label.unwrap_or(a.label.clone()), c.group.unwrap_or(a.group.clone()));
        (a.keys, a.pad) = (c.keys.unwrap_or(a.keys.clone()), c.pad.unwrap_or(a.pad.clone()));
        a.keys2 = c.keys2.unwrap_or(a.keys2.clone());
        a.told |= c.wheel.is_some();
        match c.wheel {
            Some(w) => a.wheel = w,
            None if !a.told => a.wheel = wheel::usual(&a.name, &a.pad),
            None => {}
        }
        (a.hold, a.analog) = (c.hold.unwrap_or(a.hold), c.analog.unwrap_or(a.analog));
        a.fixed = c.fixed.unwrap_or(a.fixed);
        let keys = a.keys.iter().chain(&a.keys2);
        let more = [(Device::Pad, &a.pad), (Device::Wheel, &a.wheel)];
        let more = more.into_iter().flat_map(|(d, all)| all.iter().map(move |n| (d, n)));
        for (d, n) in keys.map(|n| (Device::Keys, n)).chain(more) {
            super::button::check(d, n).with_context(|| format!("Action '{}'", a.name))?;
        }
        Ok(())
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|a| a.name == name)
    }
    pub fn get(&self, name: &str) -> Option<&Action> {
        self.list.iter().find(|a| a.name == name)
    }
    pub fn bit(&self, name: &str) -> Result<Bits> {
        let i = self.index(name);
        i.map(|i| 1 << i).with_context(|| format!("Unknown action '{name}'. Allowed: {}", self.names().join(", ")))
    }
    pub fn names(&self) -> Vec<&str> {
        self.list.iter().map(|a| &a.name[..]).collect()
    }
    pub fn pull(&self, name: &str) -> Option<usize> {
        self.list.iter().filter(|a| a.analog).position(|a| a.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_actions_keep_their_place() {
        let a = Actions::builtin();
        for (i, n) in super::super::ACTIONS.iter().enumerate() {
            assert_eq!(a.index(n), Some(i));
        }
        assert!(a.get("menu_ok").unwrap().fixed);
    }
    #[test]
    fn a_game_changes_and_adds() {
        let mut a = Actions::builtin();
        let n = a.list.len();
        a.add(
            "[[action]]\nname = 'jump'\nkeys = ['KeyC']\n[[action]]\nname = 'throttle'\nanalog = true\n\
             group = 'move'\npad = ['RightTrigger2']",
        )
        .unwrap();
        assert_eq!((a.list.len(), a.index("throttle"), a.pull("throttle")), (n + 1, Some(n), Some(0)));
        assert_eq!((&a.get("jump").unwrap().keys[0][..], &a.get("jump").unwrap().pad[0][..]), ("KeyC", "South"));
    }
    #[test]
    fn a_game_keeps_only_what_it_has() {
        let mut a = Actions::builtin();
        a.add("only = ['use']\n[[action]]\nname = 'jump'\nkeys = ['Space']").unwrap();
        let off = |n: &str| a.get(n).unwrap().off;
        assert!(off("attack") && off("dodge") && a.get("dodge").unwrap().keys.is_empty());
        assert!(!off("use") && !off("jump") && !off("left") && !off("pause") && !off("menu_ok"));
        assert_eq!(a.index("attack"), Some(0));
        assert!(Actions::builtin().add("only = ['fly']").is_err());
    }
    #[test]
    fn mistakes_are_named() {
        let bad = |t: &str| format!("{:#}", Actions::builtin().add(t).unwrap_err());
        assert!(bad("[[action]]\nname='a b'").contains("possible name"));
        assert!(bad("[[action]]\nname='roll'\nkeys=['KeyÄ']").contains("KeyÄ"));
        assert!(bad("[[action]]\nname='roll'\ngroup='nowhere'").contains("[[group]]"));
        assert!(bad("[[action]]\nname='menu_ok'\nkeys=['KeyX']").contains("cannot be changed"));
        assert!(bad("[[action]]\nname='roll'\nkey=['KeyX']").contains("key"));
    }
}
