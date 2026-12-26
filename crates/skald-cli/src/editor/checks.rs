use super::{hands::Hands, script::Spot};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use skald_editor::elements::{Element, Elements, difference};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(180);

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Which {
    pub element: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inside: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nth: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<[f32; 2]>,
}
impl Which {
    pub fn text(&self) -> String {
        let place = self.inside.as_ref().map(|p| format!(" inside of '{p}'")).unwrap_or_default();
        format!("{} '{}'{place}", self.kind.as_deref().unwrap_or("element"), self.element)
    }
    pub fn find(&self, all: &Elements) -> Result<Element> {
        ensure!(!self.element.is_empty(), "an element needs its name");
        let part = self.inside.as_ref().map(|p| all.part(p));
        let hits = part.as_ref().unwrap_or(all).all(&self.element, self.kind.as_deref());
        let hit = match self.nth {
            Some(n) => hits.get(n.saturating_sub(1)),
            None => hits.iter().rev().find(|e| e.visible).or(hits.last()),
        };
        hit.map(|e| (*e).clone()).with_context(|| format!("the editor shows no {}", self.text()))
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Check {
    element: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inside: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nth: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    on: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    open: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<String>,
    gone: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    file: PathBuf,
    #[serde(default)]
    inside: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields, default)]
pub struct OnDisk {
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    is: Option<PathBuf>,
    has: Vec<String>,
    lacks: Vec<String>,
    gone: bool,
}
#[derive(Serialize, Clone, Copy, Debug, Default)]
pub struct Rest {
    pub seconds: f32,
    pub scene: u32,
    pub surface: u32,
    pub wakes: u32,
}

impl dyn Hands + '_ {
    pub fn wait_for(&mut self, s: &Spot) -> Result<()> {
        let (end, patience) = (Instant::now() + PATIENCE, PATIENCE.as_secs());
        loop {
            let (there, name) = match s {
                Spot::Text(t) => (self.find_text(t).is_some(), format!("'{t}'")),
                Spot::Element(which) => (self.element(which).is_ok_and(|e| e.enabled), which.text()),
                _ => bail!("'await' needs a text or an element, a place is always there"),
            };
            if there {
                return Ok(());
            }
            ensure!(Instant::now() < end, "{name} did not appear within {patience} seconds");
            std::thread::sleep(Duration::from_millis(5));
            self.frames(1)?;
        }
    }
    pub fn check(&mut self, c: &Check) -> Result<()> {
        let (element, kind, inside) = (c.element.clone(), c.kind.clone(), c.inside.clone());
        let which = Which { element, kind, inside, nth: c.nth, by: None };
        let found = self.element(&which);
        if c.gone {
            ensure!(found.is_err(), "{} is there", which.text());
            return Ok(());
        }
        let e = found?;
        let same = |name: &str, now: Option<bool>, want: Option<bool>| -> Result<()> {
            ensure!(want.is_none() || now.unwrap_or_default() == want.unwrap(), "{} is not {name}: {e}", which.text());
            Ok(())
        };
        same("as wanted, on or off", e.on, c.on)?;
        same("as wanted, open or closed", e.open, c.open)?;
        same("as wanted, enabled or disabled", Some(e.enabled), c.enabled)?;
        for (want, now, says) in [(&c.value, &e.value, "holds"), (&c.by, &e.by, "is by"), (&c.was, &e.was, "was")] {
            let now = now.as_deref().unwrap_or_default();
            let good = want.as_ref().is_none_or(|want| want == now);
            ensure!(good, "{} {says} '{now}', expected '{}': {e}", which.text(), want.as_deref().unwrap_or_default());
        }
        Ok(())
    }
    pub fn tree(&mut self, t: &Tree) -> Result<()> {
        let mut all = self.elements();
        if let Some(p) = &t.inside {
            all = all.part(p);
            ensure!(!all.0.is_empty(), "the editor shows nothing called '{p}' that holds others");
        }
        for (from, to) in &self.hand().notes.names {
            all = all.renamed(from, to);
        }
        self.compare(&t.file, &all.to_string())
    }
    pub fn on_disk(&mut self, f: &OnDisk) -> Result<()> {
        let p = self.open()?.ed.docs.p.game().join(&f.path);
        let name = f.path.display();
        if f.gone {
            ensure!(!p.exists(), "{name} is there");
            return Ok(());
        }
        let now = std::fs::read_to_string(&p).with_context(|| format!("{name} cannot be read"))?;
        for (want, texts) in [(true, &f.has), (false, &f.lacks)] {
            if let Some(t) = texts.iter().find(|t| now.contains(t.as_str()) != want) {
                bail!("{name} {} '{t}':\n{now}", if want { "lacks" } else { "has" });
            }
        }
        f.is.as_ref().map_or(Ok(()), |want| self.compare(want, &now))
    }
    fn compare(&mut self, file: &Path, now: &str) -> Result<()> {
        let notes = &mut self.hand().notes;
        let p = notes.dir.join(file);
        if notes.accept {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            return std::fs::write(&p, now).with_context(|| format!("{} cannot be written", p.display()));
        }
        let old = std::fs::read_to_string(&p).unwrap_or_default().replace("\r\n", "\n");
        if old == now {
            return Ok(());
        }
        let what = difference(&old, now).unwrap_or_else(|| "only the ends of the lines differ\n".into());
        let all: String = now.lines().map(|l| format!("| {l}\n")).collect();
        notes.wrong.push(format!("{} is different\n{what}=== now {}\n{all}=== end", p.display(), p.display()));
        Ok(())
    }
}
