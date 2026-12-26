use super::{Stage, find::Place};
use crate::{Value, json, project::Project};
use anyhow::{Result, bail, ensure};
use glam::DVec3;
use serde_json::Map;

const STANDS: f64 = 0.002;

#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub path: String,
    pub hangs: bool,
    pub stated: Option<Place>,
    pub made: Option<Place>,
}

impl Project {
    pub(crate) fn standing(&self, stage: &Stage, what: &Value) -> Result<(String, Vec<Standing>)> {
        let Stage::Scene(scene) = stage else {
            bail!(
                "{stage} stands nowhere, so nothing is below it. Name an object of a scene, or say how many metres it \
                 goes down, for example lamp=0.5"
            );
        };
        let outline = self.outline(stage);
        let hits = outline.tops(outline.find_all(self, what)?);
        let one = |i: usize| {
            let entry = &outline.all[i];
            Standing {
                path: entry.path.clone(),
                hangs: entry.parent.is_some(),
                stated: entry.layers.first().and_then(|l| self.stands_at(l.id)),
                made: entry.layers.last().and_then(|l| self.stands_at(l.id)),
            }
        };
        Ok((scene.clone(), hits.into_iter().map(one).collect()))
    }
    pub(crate) fn ground_objects(
        &mut self,
        stage: &Stage,
        what: &Value,
        by: &Map<String, Value>,
    ) -> Result<Vec<String>> {
        let (outline, hits) = self.opened(stage, what)?;
        let hits = outline.tops(hits);
        let all: Vec<&str> = hits.iter().map(|i| outline.all[*i].path.as_str()).collect();
        if let Some(wrong) = by.keys().find(|k| !all.contains(&k.as_str())) {
            bail!("'{wrong}' is none of the objects to set down, these are: {}", all.join(", "));
        }
        self.call(&format!("Set down {}", outline.told(&hits)));
        let mut stay = vec![];
        for i in &hits {
            let entry = &outline.all[*i];
            let name = entry.shown();
            if self.world(&outline, Some(*i)).carried {
                stay.push(format!("'{name}' hangs on a figure and stays where it is"));
                continue;
            }
            if self.full(entry).own.get("ground") == Some(&json!(true)) {
                stay.push(format!(
                    "'{name}' has ground = true and stands on the terrain already, its pos y is how far above it"
                ));
                continue;
            }
            let Some(down) = by.get(&entry.path) else {
                bail!("nobody said how many metres '{name}' goes down, add {name}=0.5");
            };
            if down.is_null() {
                stay.push(format!("there is nothing below '{name}', so it stays where it is"));
                continue;
            }
            let down = down.as_f64().filter(|d| d.is_finite());
            ensure!(down.is_some(), "{name} needs a number of metres, for example {name}=0.5");
            if let Some(down) = down.filter(|d| d.abs() > STANDS) {
                self.push(stage, &outline, entry, DVec3::new(0.0, -down, 0.0))?;
            }
        }
        Ok(stay)
    }
}
