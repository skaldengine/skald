use crate::{Does, Pass};
use anyhow::{Context, Result, ensure};

impl Pass {
    pub fn agrees_with(&self, text: impl Fn(&str) -> Result<String>) -> Result<()> {
        for s in &self.steps {
            let Does::Compute { file, entry, group, .. } = &s.does else { continue };
            let real = group_in(&text(file)?, entry)
                .with_context(|| format!("{file} has no compute step '{entry}' with three numbers in [numthreads]."))?;
            ensure!(
                real == *group,
                "The step '{entry}' of the pass '{}' says {group:?} points per group, {file} says {real:?}.",
                self.name
            );
        }
        Ok(())
    }
}

fn group_in(text: &str, entry: &str) -> Option<[u32; 3]> {
    const HEAD: &str = "[numthreads(";
    let before = &text[..text.find(&format!("void {entry}("))?];
    let (inside, after) = before[before.rfind(HEAD)? + HEAD.len()..].split_once(')')?;
    if after.trim() != "]" {
        return None;
    }
    let numbers: Vec<u32> = inside.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    numbers.try_into().ok()
}
