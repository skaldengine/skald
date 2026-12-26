use super::{
    super::{Named, Project},
    SHELVES, Shelf, below, last,
};
use anyhow::{Result, anyhow, bail, ensure};
use skald_core::scene::object::closest;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum What {
    File(String),
    Material(String),
}

impl What {
    pub fn is_material(kind: &str) -> bool {
        kind == Named::Material.title()
    }
}
impl Shelf {
    fn of_kind(kind: &str) -> Result<&'static Self> {
        let titles = || SHELVES.iter().map(|s| s.title).chain([Named::Material.title()]);
        SHELVES
            .iter()
            .find(|s| s.title == kind || s.dir == kind)
            .ok_or_else(|| anyhow!("'{kind}' is no kind of file{}", near(kind, titles())))
    }
    fn holds(&self, p: &Project, name: &str) -> Option<String> {
        let all = self.ends.iter().map(|end| format!("{}/{name}{end}", self.dir));
        all.into_iter().find(|f| p.is_there(f) && !p.is_folder(f))
    }
    fn names(&self, p: &Project) -> Vec<String> {
        let files = p.every_file(self.dir);
        let files = files.iter().filter(|f| Self::of(f).is_some());
        let mut all: Vec<String> =
            files.filter_map(|f| self.split(f, |f| p.is_there(f))).map(|s| s.0.to_string()).collect();
        all.dedup();
        all
    }
}

impl Project {
    pub fn what(&self, text: &str) -> Result<What> {
        let text = text.trim();
        let Some((kind, name)) = text.split_once(':') else {
            let path = text.replace('\\', "/").trim_matches('/').to_string();
            ensure!(!path.is_empty() && self.is_there(&path), "There is no '{path}' in this game{}", self.hint(&path));
            return Ok(What::File(path));
        };
        if What::is_material(kind) {
            let all = self.named(Named::Material);
            ensure!(
                all.iter().any(|m| m == name),
                "There is no material called {name}{}",
                near(name, all.iter().map(String::as_str))
            );
            return Ok(What::Material(name.into()));
        }
        let shelf = Shelf::of_kind(kind)?;
        match shelf.holds(self, name) {
            Some(file) => Ok(What::File(file)),
            None => {
                let all = shelf.names(self);
                bail!("There is no {} called {name}{}", shelf.title, near(name, all.iter().map(String::as_str)))
            }
        }
    }
    pub fn goal(&self, from: &str, to: &str, by_name: bool) -> Result<String> {
        let own = Shelf::of(from).and_then(|s| Some((s, s.split(from, |f| self.is_there(f))?.1)));
        if let Some((kind, name)) = to.split_once(':') {
            let shelf = Shelf::of_kind(kind)?;
            let Some((_, end)) = own.filter(|o| std::ptr::eq(o.0, shelf)) else {
                bail!("{from} is no {}, so it cannot be called {to}", shelf.title)
            };
            return Ok(format!("{}/{name}{end}", shelf.dir));
        }
        let to = to.replace('\\', "/");
        if to.ends_with('/') {
            return Ok(format!("{to}{}", last(from)));
        }
        match own.filter(|o| by_name && below(&to, o.0.dir).is_none()) {
            Some((shelf, end)) => Ok(format!("{}/{}{end}", shelf.dir, to.strip_suffix(end).unwrap_or(&to))),
            None => Ok(to),
        }
    }
    pub fn stand_in(&self, of: &str, name: &str) -> Result<String> {
        let own = Shelf::of(of);
        let (kind, name) = name.split_once(':').unwrap_or((own.map_or("", |s| s.title), name));
        let Some(own) = own else { return Ok(name.into()) };
        ensure!(std::ptr::eq(own, Shelf::of_kind(kind)?), "A {} cannot stand in for a {}", kind, own.title);
        let gone = own.split(of, |f| self.is_there(f)).map(|(name, end)| own.word(name, end));
        ensure!(gone.as_deref() != Some(name), "{name} is what is deleted, choose another {}", own.title);
        if own.with_end {
            ensure!(self.is_there(&format!("{}/{name}", own.dir)), "There is no {} called {name}", own.title);
            return Ok(name.into());
        }
        self.what(&format!("{}:{name}", own.title)).map(|_| name.into())
    }
    fn hint(&self, path: &str) -> String {
        let files = SHELVES.iter().filter(|s| s.holds(self, path).is_some()).map(|s| s.title);
        let paint = self.named(Named::Material).iter().any(|m| m == path).then_some(Named::Material.title());
        let all: Vec<String> = files.chain(paint).map(|kind| format!("{kind}:{path}")).collect();
        if all.is_empty() {
            let files = self.every_file("");
            let same = files.iter().find(|f| last(f) == last(path));
            return same.map_or_else(|| near(path, files.iter().map(String::as_str)), |f| near(f, [f.as_str()]));
        }
        format!(", did you mean {}?", all.join(" or "))
    }
}
fn near<'a>(name: &str, among: impl IntoIterator<Item = &'a str>) -> String {
    closest(name, among).map(|n| format!(", did you mean {n}?")).unwrap_or_default()
}
