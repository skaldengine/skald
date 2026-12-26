use super::{ALL, Answer, Args, act, find};
use crate::Project;
use anyhow::Result;
use serde_json::json;

pub const DELETES: [&str; 2] = ["object.delete", "file.delete"];

pub type Leave = (String, String);

impl Answer {
    pub fn deleted(&self) -> usize {
        self.changed.iter().filter(|c| c.key.is_empty() && !c.object.is_empty() && c.new.is_null()).count()
    }
}
fn is_in_files(name: &str) -> bool {
    name.starts_with("file.")
}
impl Project {
    pub fn rehearse(&mut self, before: &[(String, Args)], name: &str, args: &Args) -> Result<Answer> {
        if is_in_files(name) {
            let mut args = args.clone();
            args.0.insert("dry".into(), true.into());
            return act(ALL, self, name, &args);
        }
        find(ALL, name)?.check(args)?;
        let mut last = Answer::default();
        self.attempt(true, |p| {
            for (name, args) in before.iter().filter(|b| !is_in_files(&b.0)) {
                p.attempt(false, |p| p.carried(find(ALL, name)?, args)).ok();
            }
            p.nameless();
            last = p.attempt(false, |p| p.carried(find(ALL, name)?, args))?;
            Ok(Answer::default())
        })?;
        Ok(last)
    }
    pub fn act_without(&mut self, name: &str, args: &Args, leave: &[Leave]) -> Result<Answer> {
        if leave.is_empty() {
            return self.act(name, args);
        }
        find(ALL, name)?.check(args)?;
        self.attempt(false, |p| {
            let whole = p.attempt(false, |p| p.carried(find(ALL, name)?, args))?;
            for c in &whole.changed {
                if !leave.iter().any(|(object, key)| *object == c.object && *key == c.key) {
                    continue;
                }
                let mut back = json!({"what": c.object, "key": c.key, "scene": args.text("scene")});
                let undo = if c.old.is_null() { "object.unset" } else { "object.set" };
                if !c.old.is_null() {
                    back["value"] = c.old.clone();
                }
                act(ALL, p, undo, &back.into())?;
            }
            Ok(Answer { more: whole.more, warnings: whole.warnings, ..Answer::default() })
        })
    }
}
