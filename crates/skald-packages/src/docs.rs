use super::{Packages, files};
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub from: Option<String>,
    pub name: String,
    pub text: String,
}
impl Page {
    pub fn address(&self) -> String {
        self.from.as_ref().map_or_else(|| self.name.clone(), |p| format!("{p}/{}", self.name))
    }
    pub fn title(&self) -> &str {
        let first = self.text.lines().find(|l| l.starts_with('#')).unwrap_or(&self.name);
        first.trim_start_matches(['#', ' '])
    }
}
impl Packages {
    pub fn pages(&self) -> Vec<Page> {
        let mut all = below(&self.game, None);
        for p in self.list.iter() {
            let name = &p.info.name;
            let own = below(&p.dir, Some(name));
            if !own.iter().any(|page| page.name == *name)
                && let Some(text) = text(&p.dir, "README.md")
            {
                all.push(Page { from: Some(name.clone()), name: name.clone(), text });
            }
            all.extend(own);
        }
        all
    }
}
fn below(dir: &Path, from: Option<&String>) -> Vec<Page> {
    let pages = files::list(dir.join("docs")).into_iter().filter(|f| f.extension().is_some_and(|x| x == "md"));
    let page = |f: std::path::PathBuf| {
        let name = f.file_stem()?.to_str()?.to_string();
        let text = text(dir, &format!("docs/{name}.md"))?;
        Some(Page { from: from.cloned(), name, text })
    };
    pages.filter_map(page).collect()
}
fn text(dir: &Path, name: &str) -> Option<String> {
    files::within(dir, name).and_then(files::read_to_string).ok()
}
