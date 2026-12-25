use super::{Entry, Outline, Stage};
use crate::{
    ThingId, Value, json,
    project::{LONG, Project},
};
use anyhow::{Result, bail};
use std::collections::{BTreeMap, BTreeSet};

impl Project {
    pub(crate) fn stage_list(&self, stage: &Stage) -> Vec<Value> {
        let one = |file: String| {
            let (lines, rows) = self.length(&file);
            let mut row = json!({ "file": file, "lines": lines, "objects": self.objects_of(&file).count() });
            if rows > 0 {
                row["rows"] = json!(rows);
            }
            row
        };
        self.stage_files(stage).into_iter().map(one).collect()
    }
    pub(crate) fn format_stage(&mut self, stage: &Stage) -> Result<Vec<Value>> {
        self.call(&format!("Put {stage} in order"));
        for file in self.stage_files(stage) {
            self.children_behind(stage, &file)?;
            self.format(&file)?;
        }
        Ok(self.stage_list(stage))
    }
    pub(crate) fn split_stage(&mut self, stage: &Stage, lines: Option<usize>) -> Result<Vec<Value>> {
        let Stage::Scene(name) = stage else { bail!("a prefab has only one file, it cannot be split") };
        self.call(&format!("Split {name}"));
        self.split(name, lines.unwrap_or(LONG))?;
        Ok(self.stage_list(stage))
    }
    fn children_behind(&mut self, stage: &Stage, file: &str) -> Result<()> {
        let outline = self.outline(stage);
        let here: BTreeSet<ThingId> = self.objects_of(file).map(|b| b.id).collect();
        let mut groups: BTreeMap<usize, Vec<ThingId>> = BTreeMap::new();
        for (i, entry) in outline.all.iter().enumerate() {
            if let Some(id) = entry.own().filter(|id| here.contains(id)) {
                groups.entry(top(&outline, &here, i)).or_default().push(id);
            }
        }
        for (_, ids) in groups.into_iter().filter(|(_, ids)| ids.len() > 1) {
            let place = |id: &ThingId| self.files[file].position(*id);
            let places: Vec<usize> = ids.iter().filter_map(place).collect();
            let first = places[0];
            let things = self.files[file].blocks.iter().enumerate().skip(first).filter(|(_, b)| b.is_thing());
            if things.map(|t| t.0).take(places.len()).eq(places.iter().copied()) {
                continue;
            }
            self.place_blocks(&ids[1..], file, first + 1)?;
        }
        Ok(())
    }
}
fn top(outline: &Outline, here: &BTreeSet<ThingId>, i: usize) -> usize {
    let (mut top, mut next) = (i, outline.all[i].parent);
    while let Some(at) = next {
        let entry: &Entry = &outline.all[at];
        match entry.own() {
            Some(id) if here.contains(&id) => top = at,
            Some(_) => break,
            None => {}
        }
        next = entry.parent;
    }
    top
}
