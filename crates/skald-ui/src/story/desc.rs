use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CastDesc {
    pub name: String,
    pub entity: Option<String>,
    pub player: bool,
    pub color: Option<[f32; 4]>,
    pub head: Option<String>,
    pub anim: BTreeMap<String, String>,
    pub gestures: Vec<String>,
    pub pace: Option<f32>,
    pub picture: Option<String>,
    pub pitch: Option<f32>,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Spot {
    Thing(String),
    At([f32; 3]),
    Many(Vec<Spot>),
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct QuestDesc {
    pub title: String,
    pub text: String,
    pub after: String,
    pub main: bool,
    pub order: i32,
    pub start: Option<String>,
    pub fail: Option<String>,
    pub reward: Option<String>,
    pub step: Vec<StepDesc>,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StepDesc {
    pub id: String,
    pub text: String,
    pub done: Option<String>,
    pub count: Option<String>,
    pub of: Option<f32>,
    pub mark: Option<Spot>,
    pub note: String,
    pub hint: String,
    pub hint_after: Option<f32>,
    pub together: bool,
    pub optional: bool,
    pub run: Option<String>,
    pub next: Option<String>,
}
impl QuestDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.title.is_empty(), "'title' is missing");
        ensure!(!self.step.is_empty(), "a quest needs at least one [[step]]");
        for (i, s) in self.step.iter().enumerate() {
            ensure!(!s.id.is_empty() && !s.text.is_empty(), "[[step]] {} needs 'id' and 'text'", i + 1);
            ensure!(!self.step[..i].iter().any(|o| o.id == s.id), "the step '{}' exists twice", s.id);
            ensure!(s.of.is_none() || s.count.is_some(), "step '{}': 'of' needs 'count'", s.id);
            if let Some(n) = s.next.as_ref().filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_')) {
                ensure!(n == "end" || self.step.iter().any(|o| o.id == *n), "step '{}': there is no step '{n}'", s.id);
            }
        }
        Ok(())
    }
    pub fn code(&self) -> Vec<(bool, &str)> {
        let mut out: Vec<(bool, &Option<String>)> =
            vec![(true, &self.start), (true, &self.fail), (false, &self.reward)];
        for s in &self.step {
            out.extend([(true, &s.done), (true, &s.count), (false, &s.run)]);
        }
        out.into_iter().filter_map(|(c, s)| Some((c, s.as_deref()?))).collect()
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ItemDesc {
    pub name: String,
    pub text: String,
    pub icon: Option<String>,
    pub picture: Option<String>,
    pub kind: String,
    pub stack: u32,
    pub slot: Option<String>,
    pub stats: BTreeMap<String, f32>,
    #[serde(rename = "use")]
    pub on_use: Option<String>,
    pub used: bool,
    pub key: bool,
    pub weight: f32,
    pub value: f32,
    pub rare: Option<String>,
}
impl Default for ItemDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            text: String::new(),
            icon: None,
            picture: None,
            kind: "things".into(),
            stack: 99,
            slot: None,
            stats: BTreeMap::new(),
            on_use: None,
            used: false,
            key: false,
            weight: 0.0,
            value: 0.0,
            rare: None,
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CodexDesc {
    pub title: String,
    pub text: String,
    pub group: String,
    pub picture: Option<String>,
    pub order: i32,
    pub unlock: Option<String>,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SkillDesc {
    pub name: String,
    pub text: String,
    pub icon: Option<String>,
    pub group: String,
    pub cost: u32,
    pub levels: Option<u32>,
    pub needs: Vec<String>,
    pub stats: BTreeMap<String, f32>,
    pub from: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quests_are_checked() {
        let q = |t: &str| toml::from_str::<QuestDesc>(t).unwrap().check().map_err(|e| e.to_string());
        assert_eq!(q("title = 'A'\n[[step]]\nid = 'a'\ntext = 'x'\nmark = ['fire', [1, 2, 3]]"), Ok(()));
        assert!(q("title = 'A'").unwrap_err().contains("[[step]]"));
        assert!(q("title='A'\n[[step]]\nid='a'\ntext='x'\nnext='end'").is_ok());
        assert!(q("title='A'\n[[step]]\nid='a'\ntext='x'\nnext='b'").unwrap_err().contains("no step 'b'"));
        assert!(toml::from_str::<QuestDesc>("titel = 'A'").is_err());
    }
}
