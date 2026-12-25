use super::{
    Entry, Outline, Stage,
    names::Move,
    outline::{is_below, join, parent},
    rename::twice,
    slot::Beside,
};
use crate::{ThingId, Value, project::Project};
use anyhow::{Context, Result, bail, ensure};

#[derive(Clone, Default, Debug)]
pub(crate) struct Aim<'a> {
    pub to: Option<&'a str>,
    pub root: bool,
    pub before: Option<&'a str>,
    pub after: Option<&'a str>,
    pub local: bool,
    pub file: Option<&'a str>,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Moved {
    pub paths: Vec<String>,
    pub references: Vec<Value>,
    pub scripts: Vec<Value>,
    pub warnings: Vec<String>,
}

pub(super) fn plain_name(name: &str) -> Result<()> {
    ensure!(!name.trim().is_empty(), "the new name is empty");
    ensure!(!name.contains('/'), "a name has no /. Another parent is given with: skald object move WHAT --to PARENT");
    Ok(())
}
impl Outline {
    pub(super) fn told(&self, hits: &[usize]) -> String {
        match hits {
            [one] => self.all[*one].shown().to_string(),
            all => format!("{} objects", all.len()),
        }
    }
    pub(super) fn tops(&self, mut hits: Vec<usize>) -> Vec<usize> {
        let all: Vec<&str> = hits.iter().map(|i| self.all[*i].path.as_str()).collect();
        hits.retain(|i| !all.iter().any(|a| is_below(&self.all[*i].path, a)));
        hits
    }
    pub(super) fn beside(&self, p: &Project, before: Option<&str>, after: Option<&str>) -> Result<Option<Beside>> {
        let one = |what: &str| {
            let i = self.one(p, what)?;
            let path = self.all[i].shown();
            let own = self.all[i].own().is_some() && path != "/";
            ensure!(own, "'{path}' comes from a prefab, the order of its parts changes only there");
            Ok(i)
        };
        Ok(match (before, after) {
            (Some(_), Some(_)) => bail!("say either before or after, not both"),
            (Some(what), _) => Some(Beside::Before(one(what)?)),
            (_, Some(what)) => Some(Beside::After(one(what)?)),
            _ => None,
        })
    }
    pub(super) fn top(&self) -> Option<usize> {
        self.at("").filter(|_| self.stage.is_prefab())
    }
    pub(super) fn path_of(&self, above: Option<usize>) -> Result<&str> {
        let Some(entry) = above.map(|i| &self.all[i]) else { return Ok("") };
        let path = entry.shown();
        ensure!(
            entry.named,
            "'{path}' has no name, so nothing can stand below it. Run: skald object rename '{path}' NAME"
        );
        Ok(&entry.path)
    }
    pub(super) fn free(&self, above: &str, word: &str, taken: &[Move]) -> String {
        let word = word.split('#').next().filter(|w| !w.is_empty()).unwrap_or("object");
        let stem = word.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
        let stem = if stem.is_empty() { word } else { stem };
        let more = (2..).map(|n| format!("{stem}_{n}"));
        let used = |name: &String| {
            let path = join(above, name);
            self.at(&path).is_some() || taken.iter().any(|m| m.to == path)
        };
        std::iter::once(word.to_string()).chain(more).find(|n| !used(n)).unwrap_or_default()
    }
}
impl Project {
    pub(super) fn own_block(&self, outline: &Outline, entry: &Entry) -> Result<ThingId> {
        let path = entry.shown();
        ensure!(!entry.path.is_empty(), "[root] is the prefab itself, only its values can change");
        entry.own().with_context(|| {
            let copy = self.holder(outline, parent(&entry.path)).map_or("/", |e| e.shown());
            format!("'{path}' comes from the prefab of '{copy}'. Change it there, or run: skald prefab unpack '{copy}'")
        })
    }
    pub(crate) fn move_objects(&mut self, stage: &Stage, what: &Value, aim: &Aim) -> Result<Moved> {
        let outline = self.outline(stage);
        let hits = outline.tops(outline.find_all(self, what)?);
        let beside = outline.beside(self, aim.before, aim.after)?;
        ensure!(aim.to.is_none() || !aim.root, "say either to or root, not both");
        let above = match (aim.to, beside) {
            (Some(to), _) => Some(Some(outline.one(self, to)?)),
            _ if aim.root => Some(outline.top()),
            (_, Some(beside)) => Some(outline.all[beside.sibling()].parent),
            _ => None,
        };
        let sibling = beside.map(|b| &outline.all[b.sibling()]);
        let fits = sibling.is_none_or(|s| Some(s.parent) == above);
        ensure!(fits, "'{}' does not stand below the new parent", sibling.map_or("", |s| s.shown()));
        ensure!(above.is_some() || aim.file.is_some(), "say where to: to, root, before, after or file");
        let mut out = Moved::default();
        let mut moves: Vec<Move> = vec![];
        let mut stands = vec![];
        for i in &hits {
            let entry = &outline.all[*i];
            let id = self.own_block(&outline, entry)?;
            let stays = above.is_none_or(|a| a == entry.parent && !entry.lost);
            let above = above.unwrap_or(entry.parent);
            let front = outline.path_of(above)?;
            let inside = front == entry.path || is_below(front, &entry.path);
            ensure!(front.is_empty() || !inside, "'{}' cannot stand below itself", entry.shown());
            ensure!(sibling.is_none_or(|s| s.path != entry.path), "'{}' cannot stand beside itself", entry.shown());
            let to = match (stays, front) {
                (true, _) => entry.path.clone(),
                (_, "") if !entry.named => entry.path.clone(),
                _ if !entry.named => join(front, &outline.free(front, entry.name(), &moves)),
                _ => join(front, entry.name()),
            };
            let taken =
                |path: &str| moves.iter().any(|m| m.to == path) || outline.at(path).is_some_and(|k| !hits.contains(&k));
            ensure!(to == entry.path || !taken(&to), "there is already an object '{to}', rename one of them first");
            if !stays && !aim.local {
                stands.push((*i, self.world(&outline, entry.parent), self.world(&outline, above)));
            }
            moves.push(Move { id: Some(id), from: entry.path.clone(), to, alone: twice(&outline, &entry.path) });
        }
        self.call(&match &moves[..] {
            [one] => format!("Move {}", one.from.rsplit('/').next().unwrap_or_default()),
            all => format!("Move {} objects", all.len()),
        });
        for (i, from, to) in &stands {
            let warning = self.stay(&outline.all[*i], from, to)?;
            out.warnings.extend(warning);
        }
        self.relocate(&outline, &moves, &mut out)?;
        if beside.is_some() || aim.file.is_some() {
            let sibling = beside.and_then(|b| outline.all[b.sibling()].own());
            self.put_beside(stage, &moves, beside.zip(sibling), aim.file)?;
        }
        let after = self.outline(stage);
        let named = moves.iter().filter_map(|m| after.of(m.id?)).map(|e| e.path.clone());
        out.paths = named.collect();
        Ok(out)
    }
    fn put_beside(
        &mut self,
        stage: &Stage,
        moves: &[Move],
        beside: Option<(Beside, ThingId)>,
        file: Option<&str>,
    ) -> Result<()> {
        let mut heads: Vec<ThingId> = moves.iter().filter_map(|m| m.id).collect();
        if matches!(beside, Some((Beside::After(_), _))) {
            heads.reverse();
        }
        for id in heads {
            let outline = self.outline(stage);
            let at = |id: ThingId| outline.all.iter().position(|e| e.own() == Some(id));
            let entry = outline.of(id).context("the object does not exist any more")?;
            let (own, _) = self.need(id)?;
            let below = if entry.named { self.subtree(&outline, &entry.path) } else { vec![] };
            let (file, place, ids) = if let Some((side, sibling)) = beside {
                let i = at(sibling).context("the sibling does not exist any more")?;
                let side = if matches!(side, Beside::Before(_)) { Beside::Before(i) } else { Beside::After(i) };
                let (to, place) = self.slot(&outline, None, Some(side))?;
                ensure!(file.is_none_or(|f| to.ends_with(f)), "the sibling stands in {to}");
                let ids = below.into_iter().filter(|b| *b != id && self.at(*b).is_some_and(|(f, _)| f == own));
                (to, place, std::iter::once(id).chain(ids).collect::<Vec<_>>())
            } else {
                let to = self.part_file(stage, file.unwrap_or_default())?;
                let blocks = &self.files[&to].blocks;
                let last = blocks.iter().rposition(|b| b.is_object());
                let place = last.map_or(blocks.len(), |i| i + 1);
                let ids = std::iter::once(id).chain(below.into_iter().filter(|b| *b != id));
                let ids = ids.filter(|b| self.at(*b).is_some_and(|(f, _)| f != to)).collect();
                (to, place, ids)
            };
            if ids.is_empty() {
                continue;
            }
            let spots: Vec<Option<usize>> = ids.iter().map(|b| self.files[&file].position(*b)).collect();
            let first = spots.first().copied().flatten();
            let there = first.is_some_and(|first| {
                let whole = spots.iter().enumerate().all(|(i, s)| *s == Some(first + i));
                whole && (first == place || first + ids.len() == place)
            });
            if !there {
                self.place_blocks(&ids, &file, place)?;
            }
        }
        Ok(())
    }
    fn part_file(&mut self, stage: &Stage, word: &str) -> Result<String> {
        let main = stage.main();
        let end = if word.ends_with(".toml") { word.to_string() } else { format!("{word}.toml") };
        let folder = main.trim_end_matches(".toml");
        let file = match end.strip_prefix("scenes/") {
            Some(_) => end,
            None if main.ends_with(&format!("/{end}")) => main.clone(),
            None => format!("{folder}/{end}"),
        };
        ensure!(Stage::of(&file).as_ref() == Some(stage), "{file} is not a file of {stage}");
        ensure!(!stage.is_prefab() || file == main, "a prefab has only one file");
        self.open_or_create(&file)?;
        Ok(file)
    }
}
