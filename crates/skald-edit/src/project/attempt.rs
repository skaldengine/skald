use super::{
    Project,
    file::{Blocks, File},
    objects::{Stage, own_field},
};
use crate::{
    Value,
    actions::{Answer, Change},
    text::Path,
};
use anyhow::{Result, bail};
use skald_core::scene::object::{Components, Fault, Want};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Mark {
    pub files: BTreeMap<String, File>,
    before: BTreeMap<String, Option<Blocks>>,
    depth: u32,
    label: String,
    revision: u64,
    components: Components,
}

impl Project {
    pub fn in_one_step(&mut self, dry: bool, run: impl FnOnce(&mut Self) -> Result<Answer>) -> Result<Answer> {
        self.attempt(dry, run)
    }
    pub(crate) fn attempt(&mut self, dry: bool, run: impl FnOnce(&mut Self) -> Result<Answer>) -> Result<Answer> {
        let mut mark = Mark {
            files: self.files.clone(),
            before: self.history.before.clone(),
            depth: self.history.depth,
            label: self.history.label.clone(),
            revision: self.revision,
            components: self.components.clone(),
        };
        self.begin("");
        let done = self.tried(&mut mark, run);
        if dry || done.is_err() {
            self.back_to(mark);
        } else {
            self.commit();
        }
        done
    }
    fn tried(&mut self, mark: &mut Mark, run: impl FnOnce(&mut Self) -> Result<Answer>) -> Result<Answer> {
        let mut answer = run(self)?;
        answer.changed = self.difference(mark);
        answer.warnings.extend(self.proof(mark, &answer.changed)?);
        if !answer.changed.is_empty() {
            answer.undo = Some(self.history.label.clone()).filter(|l| !l.is_empty());
        }
        Ok(answer)
    }
    fn back_to(&mut self, mut mark: Mark) {
        for (name, file) in std::mem::take(&mut self.files) {
            if let Some(disk) = file.disk.filter(|_| !mark.files.contains_key(&name)) {
                mark.files.insert(name, File { blocks: disk.blocks.clone(), disk: Some(disk) });
            }
        }
        self.files = mark.files;
        self.components = mark.components;
        self.revision = mark.revision;
        self.index = Default::default();
        self.held.forget();
        (self.history.before, self.history.depth, self.history.label) = (mark.before, mark.depth, mark.label);
    }
    fn proof(&mut self, mark: &mut Mark, changed: &[Change]) -> Result<Vec<String>> {
        if changed.iter().all(is_plain) {
            return Ok(vec![]);
        }
        let mut stages: BTreeSet<Stage> = changed.iter().filter_map(|c| Stage::of(&c.file)).collect();
        let moved = changed.iter().filter(|c| c.key == "file").filter_map(|c| Stage::of(c.old.as_str()?));
        stages.extend(moved);
        let prefabs = stages.iter().filter(|s| s.is_prefab()).cloned().collect::<Vec<_>>();
        stages.extend(self.users(&prefabs));
        let mut warnings = vec![];
        for stage in stages {
            if !self.has(&stage.main()) {
                continue;
            }
            let Err(fault) = self.read_stage(&stage) else { continue };
            match self.before(mark, &stage) {
                Some(Err(_)) => warnings.push(format!("this was wrong before and still is: {fault}")),
                _ => bail!("{fault}. Nothing was changed"),
            }
        }
        Ok(warnings)
    }
    fn before(&mut self, mark: &mut Mark, stage: &Stage) -> Option<Result<(), Fault>> {
        std::mem::swap(&mut self.files, &mut mark.files);
        let read = self.has(&stage.main()).then(|| self.read_stage(stage));
        std::mem::swap(&mut self.files, &mut mark.files);
        read
    }
    pub(super) fn users(&self, of: &[Stage]) -> Vec<Stage> {
        if of.is_empty() {
            return vec![];
        }
        let mut uses: BTreeMap<Stage, BTreeSet<Stage>> = BTreeMap::new();
        let all: BTreeSet<String> = self.below("scenes").into_iter().chain(self.below("prefabs")).collect();
        for file in all.into_iter().chain(self.files().map(String::from)).collect::<BTreeSet<_>>() {
            let Some(stage) = Stage::of(&file) else { continue };
            uses.entry(stage).or_default().extend(self.prefabs_in(&file));
        }
        let mut found: Vec<Stage> = of.to_vec();
        let mut at = 0;
        while at < found.len() {
            let new = uses.iter().filter(|(user, used)| used.contains(&found[at]) && !found.contains(user));
            let new: Vec<Stage> = new.map(|(user, _)| user.clone()).collect();
            found.extend(new);
            at += 1;
        }
        found.split_off(of.len())
    }
    fn prefabs_in(&self, file: &str) -> Vec<Stage> {
        let name = |v: &Value| Some(Stage::Prefab(v.get("prefab")?.as_str()?.into()));
        if let Some(open) = self.files.get(file) {
            return open.blocks.iter().filter(|b| b.may_copy()).filter_map(|b| name(b.values())).collect();
        }
        let text = self.now(file).filter(|t| t.contains("prefab")).unwrap_or_default();
        let all: Value = toml::from_str(&text).unwrap_or_default();
        let lists = ["object", "place", "prefab"].into_iter().filter_map(|k| all.get(k)?.as_array());
        lists.flatten().chain(all.get("root")).filter_map(name).collect()
    }
}
fn is_plain(change: &Change) -> bool {
    let Ok(path) = Path::parse(&change.key) else { return false };
    let Some(field) = own_field(path.first()) else { return false };
    let numbers = |v: &Value| v.as_array().is_none_or(|l| l.iter().all(Value::is_number));
    match field.want {
        Want::Number | Want::YesNo | Want::Vector | Want::Color => true,
        Want::Any => !change.new.is_string() && !change.new.is_object() && numbers(&change.new),
        _ => false,
    }
}
