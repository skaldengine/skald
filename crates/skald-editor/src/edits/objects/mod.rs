mod clip;
mod commands;
mod known;
mod library;
mod map;
mod place;
mod things;

pub use clip::{copy, is_objects, paste, paste_below};
pub use commands::{
    MAKE, add_free, delete, group, is_copy, named, others, own_name, prefab, rename, select_all, twice, unpack,
};
pub use library::{from_asset, into_prefab};
pub use place::{apply as apply_place, can as can_place, get as get_place, seat, settle};
pub use things::{SEEN, component, has, is_empty, seen_and_lit, shows, wheels_below};

use crate::{editor::Editor, toast::Tone};
use anyhow::{Context, Result, ensure};
use skald_edit::{
    Item, Objects, Project, Value,
    actions::{Answer, Args},
};

pub fn is_object(p: &Project, item: Item) -> bool {
    p.object_at(item).is_some()
}
pub fn title(all: &Objects, i: usize) -> String {
    if all.is_root(i) {
        return all.file().trim_start_matches("prefabs/").trim_end_matches(".toml").into();
    }
    all.name(i).into()
}
pub fn addressed(p: &Project, items: &[Item]) -> Result<(String, Vec<String>)> {
    let mut file: Option<String> = None;
    let mut words = vec![];
    for item in items {
        let (all, i) = p.object_at(*item).context("the object does not exist any more")?;
        let own = all.file();
        ensure!(file.as_ref().is_none_or(|f| *f == own), "these objects do not stand in the same scene");
        file = Some(own);
        words.push(p.object_address(&all, i));
    }
    Ok((file.context("select an object first")?, words))
}
pub fn run(p: &mut Project, name: &str, items: &[Item], more: Value) -> Result<Answer> {
    let (file, words) = addressed(p, items)?;
    let mut args = Args::from(more);
    args.0.insert("scene".into(), file.into());
    let one = ["prefab.", "object.rename"].iter().any(|n| name.starts_with(n));
    ensure!(!one || words.len() == 1, "select one object for this");
    args.0.insert("what".into(), words.join(",").into());
    p.act(name, &args)
}
pub fn found(p: &Project, file: &str, answer: &Answer) -> Vec<Item> {
    let Some(all) = p.objects(file) else { return vec![] };
    let many = answer.more.get("paths").and_then(Value::as_array);
    let one = answer.more.get("path").filter(|_| many.is_none());
    let words = many.into_iter().flatten().chain(one).filter_map(Value::as_str);
    words.filter_map(|w| p.object_item(&all, all.at(w)?)).collect()
}
pub fn tops(p: &Project, items: &[Item]) -> Vec<Item> {
    let Some((all, _)) = items.first().and_then(|i| p.object_at(*i)) else { return vec![] };
    let at: Vec<(Item, usize)> = items.iter().filter_map(|i| Some((*i, p.object_at(*i)?.1))).collect();
    let is_top = |i: usize| !at.iter().any(|(_, above)| all.is_below(i, *above));
    let mut kept: Vec<(Item, usize)> = at.iter().copied().filter(|(_, i)| is_top(*i)).collect();
    kept.sort_by_key(|k| k.1);
    kept.into_iter().map(|k| k.0).collect()
}

impl Editor {
    pub fn act_on(&mut self, name: &str, items: &[Item], more: Value) -> Option<Answer> {
        let done = run(&mut self.docs.p, name, items, more);
        self.told(done)
    }
    pub fn act_select(&mut self, name: &str, items: &[Item], more: Value) -> bool {
        let file = items.first().and_then(|i| self.docs.p.object_at(*i)).map(|(all, _)| all.file());
        let Some(answer) = self.act_on(name, items, more) else { return false };
        let new = found(&self.docs.p, &file.unwrap_or_default(), &answer);
        if !new.is_empty() {
            self.select.set(new);
        }
        true
    }
    pub fn told(&mut self, done: Result<Answer>) -> Option<Answer> {
        match done {
            Ok(answer) => {
                answer.warnings.iter().for_each(|w| self.toasts.add(Tone::Info, w.as_str()));
                Some(answer)
            }
            Err(e) => {
                self.toasts.add(Tone::Bad, format!("{e:#}"));
                None
            }
        }
    }
    pub fn stage_file(&self) -> String {
        self.docs.inside.as_ref().map_or_else(|| self.docs.main(), |i| i.file.clone())
    }
    pub fn has_objects(&self) -> bool {
        self.docs.p.objects(&self.stage_file()).is_some_and(|all| !all.is_old() && !all.is_empty())
    }
}
