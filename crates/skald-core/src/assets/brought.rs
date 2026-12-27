use super::Assets;
use crate::files::{self, Workspace};
use anyhow::Result;
use serde_json::{Map, Value};
use skald_scene::cars::Make;
use std::{collections::BTreeSet, path::Path};

const KEY: &str = "_preload";

pub(crate) fn brought_in(store: &Map<String, Value>) -> Vec<String> {
    let all = store.get(KEY).and_then(Value::as_array);
    all.into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect()
}
pub(crate) fn bring(store: &mut Map<String, Value>, more: &[String]) {
    if more.is_empty() {
        store.remove(KEY);
    } else {
        store.insert(KEY.into(), more.into());
    }
}
fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.lines().flat_map(|l| ['"', '\''].into_iter().flat_map(move |q| l.split(q).skip(1).step_by(2)))
}

impl Assets {
    pub(crate) async fn knowing(&self, scene: &str, more: &[String]) -> Result<Option<Self>> {
        if more.is_empty() || crate::FLAT {
            return Ok(None);
        }
        let need = self.find_needs(Some(scene), more).await?;
        if need.models.iter().all(|m| self.models.contains_key(m)) {
            return Ok(None);
        }
        self.ready_unseen(&need.models)?;
        let mut a = self.clone();
        a.load_infos(&need.models)?;
        Ok(Some(a))
    }
    pub fn told_models(&self) -> Result<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        let dirs = std::iter::once(self.game.as_path()).chain(self.packs.dirs());
        let is_script = |d: &Path, p: &Path| Workspace::is_source(d, p) && p.extension().is_some_and(|x| x == "luau");
        let scripts = dirs.flat_map(|d| files::walk(d).into_iter().filter(move |p| is_script(d, p)));
        let texts: Vec<String> = scripts.filter_map(|p| files::read_to_string(p).ok()).collect();
        let asks = |t: &String| ["preload =", "preload="].iter().any(|k| t.contains(k));
        if crate::FLAT || !texts.iter().any(asks) {
            return Ok(out);
        }
        let words: BTreeSet<&str> = texts.iter().flat_map(|t| quoted(t)).collect();
        let chars = self.characters()?;
        for w in words {
            if chars.iter().any(|c| c == w) {
                out.extend(self.models_of(w)?);
            } else if !w.is_empty() && self.cook.has_mesh(w) {
                out.insert(w.into());
            }
        }
        for c in self.list("cars", "toml") {
            out.extend(Make::read(self, &c)?.models().cloned());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_comes_back_out_of_the_store() {
        let mut store = Map::new();
        bring(&mut store, &["a".into(), "b".into()]);
        assert_eq!(brought_in(&store), ["a", "b"]);
        bring(&mut store, &[]);
        assert!(store.is_empty() && brought_in(&store).is_empty());
    }
    #[test]
    fn every_quoted_word_of_a_script_is_found() {
        let all: Vec<&str> = quoted("local a = { \"x\", 'y' }\nf(\"z\")").collect();
        assert_eq!(all, ["x", "y", "z"]);
    }
}
