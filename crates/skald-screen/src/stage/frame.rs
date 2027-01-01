use super::Size;
use serde::Deserialize;
use serde_json::Value;
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Placed {
    pub layer: String,
    pub id: String,
    pub kind: String,
    pub up: Option<usize>,
    pub rect: Option<[f64; 4]>,
    pub clip: Option<[f64; 4]>,
    pub need: Option<[f64; 2]>,
    pub text: Option<String>,
    pub hidden: bool,
    pub disabled: bool,
    pub can_choose: bool,
    pub chosen: bool,
    pub free: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    Outside,
    Sticks,
    Cut,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble {
    pub id: String,
    pub what: Wrong,
    pub by: f64,
}
impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.what {
            Wrong::Outside => "lies outside of the screen",
            Wrong::Sticks => "sticks out of the block around it",
            Wrong::Cut => "has no room for its text",
        };
        write!(f, "'{}' {what}, by {:.0}", self.id, self.by)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub size: Size,
    pub blocks: Vec<Placed>,
    pub drawn: Vec<Value>,
}
fn beyond(r: [f64; 4], around: [f64; 4]) -> f64 {
    let left = around[0] - r[0];
    let top = around[1] - r[1];
    let right = r[0] + r[2] - around[0] - around[2];
    let bottom = r[1] + r[3] - around[1] - around[3];
    left.max(top).max(right).max(bottom)
}

impl Frame {
    pub fn find(&self, id: &str) -> Option<&Placed> {
        self.blocks.iter().find(|b| b.id == id)
    }
    pub fn rect(&self, id: &str) -> Option<[f64; 4]> {
        self.find(id)?.rect
    }
    pub fn chosen(&self) -> Option<&str> {
        self.blocks.iter().find(|b| b.chosen).map(|b| b.id.as_str())
    }
    fn name(&self, at: usize) -> &str {
        let mut at = at;
        while let (true, Some(up)) = (self.blocks[at].id.is_empty(), self.blocks[at].up) {
            at = up;
        }
        &self.blocks[at].id
    }
    pub fn troubles(&self) -> Vec<Trouble> {
        let mut out: Vec<Trouble> = vec![];
        let whole = [0.0, 0.0, self.size.units(), 1080.0];
        for (i, b) in self.blocks.iter().enumerate() {
            let Some(rect) = b.rect else { continue };
            let mut add = |what, by: f64| {
                let one = Trouble { id: self.name(i).into(), what, by };
                if by > 1.0 && !out.iter().any(|o| (&o.id, o.what) == (&one.id, one.what)) {
                    out.push(one);
                }
            };
            if b.clip.is_none() {
                add(Wrong::Outside, beyond(rect, whole));
            }
            let parent =
                b.up.filter(|_| !b.free)
                    .map(|up| &self.blocks[up])
                    .filter(|p| !["scroll", "stack"].contains(&p.kind.as_str()));
            if let Some(around) = parent.and_then(|p| p.rect) {
                add(Wrong::Sticks, beyond(rect, around));
            }
            if let Some(need) = b.need {
                add(Wrong::Cut, (need[0] - rect[2]).max(need[1] - rect[3]));
            }
        }
        out
    }
}
