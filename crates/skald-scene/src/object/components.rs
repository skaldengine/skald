use super::{CALLS, Component, Owner, closest, engine, look, own};

const TAKEN: [&str; 7] = ["name", "prefab", "set", "without", "root", "object", "active"];
const PLAYER: &str = "there is no component 'player': a player is an object with a character, and the script of the scene \
                      controls it with skald/player. See: skald docs \"make a figure walk\"";
const SELF: [&str; 3] = ["object", "active", "listen"];

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Components {
    list: Vec<Component>,
    open: bool,
}

impl Components {
    pub fn engine() -> Self {
        Self { list: engine::all(), open: false }
    }
    pub fn open() -> Self {
        Self { open: true, ..Self::engine() }
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn iter(&self) -> impl Iterator<Item = &Component> {
        self.list.iter()
    }
    pub fn add(&mut self, new: Component) -> Result<(), String> {
        let (name, from) = (&new.name, &new.from);
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        if name.is_empty() || !name.chars().all(plain) {
            return Err(format!("'{name}' cannot be a component: its name may only have a-z, 0-9 and _"));
        }
        if TAKEN.contains(&name.as_str()) || own().field(name).or(look().field(name)).is_some() {
            return Err(format!("'{name}' cannot be a component: every object already has a key with this name"));
        }
        if let Some(f) = new.fields.iter().find(|f| CALLS.contains(&&*f.name) || SELF.contains(&&*f.name)) {
            return Err(format!("{name}.{0}: a component cannot have a key '{0}', the engine uses this name", f.name));
        }
        if let Some(old) = self.list.iter().find(|c| c.name == *name) {
            if old.from == *from {
                return Err(format!("the component '{name}' exists twice: {} and {}", old.file, new.file));
            }
            if [from, &old.from].contains(&&Owner::Engine) {
                let file = if *from == Owner::Engine { &old.file } else { &new.file };
                return Err(format!("the engine already has a component '{name}'. Rename {file}"));
            }
        }
        self.list.push(new);
        Ok(())
    }
    pub fn find(&self, word: &str) -> Result<&Component, String> {
        if let Some((from, name)) = word.split_once(':') {
            let one = self.list.iter().find(|c| c.name == name && c.from.to_string() == from);
            return one.ok_or_else(|| format!("there is no component '{name}' in '{from}'"));
        }
        let all: Vec<&Component> = self.list.iter().filter(|c| c.name == word).collect();
        match all[..] {
            [one] => Ok(one),
            [] if word == "player" => Err(PLAYER.into()),
            [] => Err(match closest(word, self.list.iter().map(|c| c.name.as_str())) {
                Some(near) => format!("there is no component '{word}', did you mean '{near}'?"),
                None => format!("there is no component '{word}'. List them with: skald component list"),
            }),
            [one, ..] => {
                let from: Vec<String> = all.iter().map(|c| c.from.to_string()).collect();
                let from = from.join(" and ");
                Err(format!("the component '{word}' comes from {from}. Say which one: \"{}:{word}\"", one.from))
            }
        }
    }
    pub fn word(&self, one: &Component) -> String {
        let alone = self.list.iter().filter(|c| c.name == one.name).count() < 2;
        if alone { one.name.clone() } else { format!("{}:{}", one.from, one.name) }
    }
}
