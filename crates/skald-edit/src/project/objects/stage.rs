use crate::{
    project::Project,
    text::{Block, pieces},
};
use anyhow::{Result, bail, ensure};
use skald_core::scene::object::{Fault, closest, read};
use std::{fmt, sync::Arc};

pub(super) const OLD: [&str; 4] = ["entity", "prefab", "light", "vehicle"];

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Stage {
    Scene(String),
    Prefab(String),
}
impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Scene(name) => write!(f, "the scene '{name}'"),
            Self::Prefab(name) => write!(f, "the prefab '{name}'"),
        }
    }
}
impl Stage {
    pub fn main(&self) -> String {
        match self {
            Self::Scene(name) => format!("scenes/{name}.toml"),
            Self::Prefab(name) => format!("prefabs/{name}.toml"),
        }
    }
    pub fn of(file: &str) -> Option<Self> {
        if let Some(name) = file.strip_prefix("prefabs/") {
            return Some(Self::Prefab(name.strip_suffix(".toml")?.into()));
        }
        let name = file.strip_prefix("scenes/")?.strip_suffix(".toml")?;
        Some(Self::Scene(name.split('/').next()?.into()))
    }
    fn said(word: &str) -> Self {
        let file = if word.ends_with(".toml") { word.to_string() } else { format!("{word}.toml") };
        Self::of(&file).unwrap_or_else(|| Self::Scene(word.trim_end_matches(".toml").into()))
    }
    pub fn is_prefab(&self) -> bool {
        matches!(self, Self::Prefab(_))
    }
}
pub(super) fn file_line(what: &str) -> Option<(&str, u32)> {
    let (file, line) = what.rsplit_once(':')?;
    Some((file, line.parse().ok()?)).filter(|_| file.ends_with(".toml"))
}

impl Project {
    pub(crate) fn stage(&mut self, said: Option<&str>, what: &str) -> Result<Stage> {
        let place = || file_line(what).and_then(|(file, _)| Stage::of(file));
        let stage = match said.map(Stage::said).or_else(place) {
            Some(stage) => stage,
            None => self.usual_stage()?,
        };
        let main = stage.main();
        if !self.has(&main) {
            let folder = if stage.is_prefab() { "prefabs" } else { "scenes" };
            let all: Vec<String> = self.below(folder).iter().filter_map(|f| Stage::of(f)).map(|s| s.main()).collect();
            let near = closest(&main, all.iter().map(String::as_str)).map(|n| format!(", did you mean {n}?"));
            bail!("there is no file {main}{}", near.unwrap_or_default());
        }
        match &stage {
            Stage::Scene(name) if self.scenes.contains(name) && self.files.contains_key(&main) => {}
            Stage::Scene(name) => self.open_scene(name)?,
            Stage::Prefab(_) => {
                self.open(&main)?;
                self.open_prefabs()?;
            }
        }
        Ok(stage)
    }
    fn usual_stage(&self) -> Result<Stage> {
        match &self.scenes[..] {
            [one] => return Ok(Stage::Scene(one.clone())),
            [] => {}
            all => bail!("several scenes are open, say which one you mean with scene: {}", all.join(", ")),
        }
        let start = self.now("game.toml").and_then(|t| t.parse::<toml::Table>().ok());
        let start = start.and_then(|t| Some(t.get("start")?.as_str()?.to_string()));
        ensure!(start.is_some(), "say which scene you mean with scene, game.toml names no start");
        Ok(Stage::Scene(start.unwrap_or_default()))
    }
    pub(super) fn stage_files(&self, stage: &Stage) -> Vec<String> {
        match stage {
            Stage::Scene(name) if self.scenes.contains(name) => self.scene_files(name),
            Stage::Scene(name) => {
                let main = Some(stage.main()).filter(|f| self.has(f));
                main.into_iter().chain(self.below(&format!("scenes/{name}"))).collect()
            }
            Stage::Prefab(_) => vec![stage.main()],
        }
    }
    pub(super) fn needs_upgrade(&self, stage: &Stage) -> Option<String> {
        let old = |file: &String| {
            let mut blocks = self.files.get(file).into_iter().flat_map(|f| &f.blocks);
            blocks.any(|b| b.list && OLD.contains(&b.key.as_str()))
        };
        let file = self.stage_files(stage).into_iter().find(old)?;
        Some(format!(
            "{file} is still written in the old form, turn it into objects first. Run: skald upgrade --objects"
        ))
    }
    pub(in crate::project) fn read_stage(&self, stage: &Stage) -> Result<(), Fault> {
        const COPY: &str = "a copy of the prefab";
        let text = |file: &str| match stage {
            Stage::Prefab(name) if file == COPY => Some(format!(
                "[[object]]\nname = \"copy\"\nprefab = {}\n",
                crate::text::write_value(&name.as_str().into())
            )),
            _ => self.only_objects(file),
        };
        let files = if stage.is_prefab() { vec![COPY.into()] } else { self.stage_files(stage) };
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        read(&files, &text, &self.components).map(drop)
    }
    fn only_objects(&self, file: &str) -> Option<String> {
        let apart: Vec<Arc<Block>>;
        let blocks = match self.files.get(file) {
            Some(f) if f.is_gone() => return None,
            Some(f) => &f.blocks,
            None => {
                let text = self.now(file)?;
                match pieces(&text, || crate::ThingId(1)) {
                    Ok(all) => apart = all.into_iter().map(Arc::new).collect(),
                    Err(_) => return Some(text),
                }
                &apart
            }
        };
        let mut out = String::new();
        for block in blocks {
            if block.is_object() {
                block.push_text(&mut out);
            } else {
                (0..block.lines()).for_each(|_| out.push('\n'));
            }
        }
        Some(out)
    }
}
