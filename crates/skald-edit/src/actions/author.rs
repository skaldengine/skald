use serde::{Deserialize, Serialize};

const LONGEST: usize = 40;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    #[default]
    Human,
    Agent,
    File,
    Game,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Author {
    pub kind: Who,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
}
impl Author {
    pub fn human() -> Self {
        Self::default()
    }
    pub fn agent(name: &str) -> Self {
        let name = name.trim().chars().filter(|c| !c.is_control()).take(LONGEST).collect();
        Self { kind: Who::Agent, name, task: None }
    }
    pub fn file() -> Self {
        Self { kind: Who::File, ..Self::default() }
    }
    pub fn game() -> Self {
        Self { kind: Who::Game, ..Self::default() }
    }
    pub fn within(self, task: &str) -> Self {
        Self { task: Some(task.into()), ..self }
    }
    pub fn is(&self, other: &Self) -> bool {
        self.kind == other.kind && self.name == other.name
    }
    pub fn title(&self) -> &str {
        match self.kind {
            _ if !self.name.is_empty() => &self.name,
            Who::Human => "You",
            Who::Agent => "An agent",
            Who::File => "Another program",
            Who::Game => "The game",
        }
    }
    pub fn person(&self) -> &str {
        match self.kind {
            Who::Human => "the human",
            Who::File => "somebody who changed the files by hand",
            _ if self.name.is_empty() => "another agent",
            _ => &self.name,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Review {
    #[default]
    After,
    Ask,
    Off,
}
impl Review {
    pub const ALL: [Self; 3] = [Self::After, Self::Ask, Self::Off];
    pub fn title(self) -> &'static str {
        match self {
            Self::After => "Review afterwards",
            Self::Ask => "Ask first",
            Self::Off => "Off",
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            Self::After => "Changes count at once. You look through them afterwards.",
            Self::Ask => "Nothing changes before you say yes.",
            Self::Off => "Changes count at once and wait for nothing. History still says who made them.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fate {
    Open,
    Waiting,
    None,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Agents {
    pub review: Review,
    pub ask_before_large_delete: bool,
    pub large_delete: usize,
}
impl Default for Agents {
    fn default() -> Self {
        Self { review: Review::After, ask_before_large_delete: true, large_delete: 20 }
    }
}
impl Agents {
    pub fn asks_outside(&self) -> bool {
        self.review != Review::Off
    }
    pub fn is_large(&self, objects: usize, files: usize) -> bool {
        self.ask_before_large_delete && (objects > self.large_delete || files > 0)
    }
    pub fn fate(&self, deleted_objects: usize, deleted_files: usize) -> Fate {
        match self.review {
            _ if self.is_large(deleted_objects, deleted_files) => Fate::Waiting,
            Review::After => Fate::Open,
            Review::Ask => Fate::Waiting,
            Review::Off => Fate::None,
        }
    }
}
