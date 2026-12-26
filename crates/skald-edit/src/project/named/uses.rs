use super::{super::Project, Named, script_of};
use crate::text::{Word, bot_scene, key, words};
use anyhow::{Context, Result, ensure};
use skald_core::files::{Workspace, within};
use std::{collections::BTreeMap, ops::Range, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub file: String,
    pub line: u32,
    pub text: String,
    pub sure: bool,
    at: Range<usize>,
    was: String,
    pub(in crate::project) form: Form,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::project) enum Form {
    Name,
    File,
    Script,
    Part,
    Slot,
    Component,
    OwnComponent,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses {
    pub all: Vec<Use>,
    pub unread: Vec<String>,
}
impl Uses {
    pub fn sure(&self) -> impl Iterator<Item = &Use> {
        self.all.iter().filter(|u| u.sure)
    }
}

impl Project {
    pub fn uses(&self, what: Named, name: &str) -> Uses {
        let mut out = Uses::default();
        let along = what == Named::Scene && self.brings_script(name);
        let short = part(what, name).or(component(what, name)).unwrap_or(name);
        let kinds = self.kinds();
        for file in self.every_text() {
            let Some(text) = self.now(&file).filter(|t| t.contains(short)) else { continue };
            let own = !file.starts_with("packages/");
            let mut add = |at: Range<usize>, sure: bool, form: Form| {
                out.all.push(Use { form, ..Use::at(&file, &text, at, sure && own) });
            };
            if what == Named::Scene
                && file.ends_with(".luau")
                && let Some((at, _)) = bot_scene(&text).filter(|b| b.1 == name)
            {
                add(at, true, Form::Name);
            }
            match words(&file, &text, name) {
                Ok(all) => {
                    for w in all {
                        let meant = match kinds.of(&w).filter(|_| w.text == name) {
                            Some(kind) => (kind == what.title()).then_some((true, Form::Name)),
                            None => means(what, name, along, &file, &w),
                        };
                        if let Some((sure, form)) = meant {
                            add(w.at, sure, form);
                        }
                    }
                }
                Err(_) => out.unread.push(file),
            }
        }
        out
    }
    pub fn named(&self, what: Named) -> Vec<String> {
        let mut all: Vec<String> = if what == Named::Material {
            let tables = self.material_files().into_iter().filter_map(|f| self.now(&f)?.parse::<toml::Table>().ok());
            tables.flat_map(|t| t.into_iter().map(|(name, _)| name)).collect()
        } else {
            let files = self.every_text();
            let own = files.iter().filter_map(|f| Named::of_file(f)).filter(|n| n.0 == what);
            own.map(|n| n.1.to_string()).collect()
        };
        all.sort();
        all.dedup();
        all
    }
    pub(in crate::project) fn brings_script(&self, scene: &str) -> bool {
        let own = script_of(scene);
        let main = self.now(&format!("scenes/{scene}.toml")).unwrap_or_default();
        let says = main.parse::<toml::Table>().ok().and_then(|t| Some(t.get("script")?.as_str()?.to_string()));
        self.now(&own).is_some() && says.is_none_or(|s| s == own)
    }
    pub(in crate::project) fn now(&self, file: &str) -> Option<String> {
        match self.files.get(file) {
            Some(f) => (!f.is_gone()).then(|| f.text()),
            None => {
                let path = self.brought(file).or_else(|| within(&self.game, file).ok())?;
                let text = std::fs::read_to_string(path).ok()?;
                Some(text.strip_prefix('\u{feff}').unwrap_or(&text).replace("\r\n", "\n"))
            }
        }
    }
    pub(in crate::project) fn every_text(&self) -> Vec<String> {
        let mut all: Vec<String> = self.files().filter(|f| self.brought(f).is_none()).map(String::from).collect();
        walk(&self.game, "", &mut all);
        all.sort();
        all.dedup();
        all.retain(|f| self.files.get(f).is_none_or(|f| !f.is_gone()));
        all
    }
    pub(super) fn say(&mut self, what: Named, to: &str, at: &[Use]) -> Result<()> {
        let all: Vec<_> = at.iter().map(|u| Ok((u, u.with(what, to)?))).collect::<Result<_>>()?;
        self.put_words(all)
    }
    pub(in crate::project) fn put_words(&mut self, at: Vec<(&Use, String)>) -> Result<()> {
        let mut files: BTreeMap<&str, Vec<(&Use, String)>> = BTreeMap::new();
        at.into_iter().for_each(|u| files.entry(&u.0.file).or_default().push(u));
        for (file, all) in files {
            self.open(file)?;
            let text = self.text(file).with_context(|| format!("{file} is not open"))?;
            self.set_text(file, &replaced(file, text, all)?)?;
        }
        Ok(())
    }
}
pub(in crate::project) fn replaced(file: &str, mut text: String, mut all: Vec<(&Use, String)>) -> Result<String> {
    all.sort_by_key(|u| std::cmp::Reverse(u.0.at.start));
    all.dedup_by_key(|u| u.0.at.start);
    for (u, new) in all {
        let same = text.get(u.at.clone()) == Some(u.was.as_str());
        ensure!(same, "{file}:{} was changed in the meantime, look for the uses again", u.line);
        text.replace_range(u.at.clone(), &u.quoted(&new));
    }
    Ok(text)
}
impl Use {
    pub(in crate::project) fn at(file: &str, text: &str, at: Range<usize>, sure: bool) -> Self {
        let from = text[..at.start].rfind('\n').map_or(0, |n| n + 1);
        let line = text[..at.start].matches('\n').count() as u32 + 1;
        let whole = text[from..].lines().next().unwrap_or_default().trim().to_string();
        let was = text[at.clone()].to_string();
        Self { file: file.into(), line, text: whole, sure, at, was, form: Form::Name }
    }
    pub(in crate::project) fn shaped(form: Form) -> Self {
        Self { form, ..Self::at("", "", 0..0, false) }
    }
    pub fn is_slot(&self) -> bool {
        matches!(self.form, Form::Slot | Form::Component | Form::OwnComponent)
    }
    pub(in crate::project) fn with(&self, what: Named, to: &str) -> Result<String> {
        Ok(match self.form {
            Form::Name | Form::Slot => to.to_string(),
            Form::File => what.file(to).unwrap_or_else(|| to.into()),
            Form::Script => script_of(to),
            Form::Part => part(what, to)
                .context("Building blocks have to stay in scripts/parts, only there scenes find them")?
                .to_string(),
            Form::Component => component_of(what, to)?.to_string(),
            Form::OwnComponent => format!("game:{}", component_of(what, to)?),
        })
    }
    fn quoted(&self, new: &str) -> String {
        let quote = self.was.chars().next().filter(|c| matches!(*c, '"' | '\'' | '`'));
        match quote {
            Some(q) => format!("{q}{new}{q}"),
            None if self.file.ends_with(".luau") && new.contains(['-', '/']) => format!("[\"{new}\"]"),
            None => key(new),
        }
    }
}
pub(in crate::project) fn part(what: Named, name: &str) -> Option<&str> {
    name.strip_prefix("parts/").filter(|n| what == Named::Script && !n.contains('/'))
}
pub(in crate::project) fn component(what: Named, name: &str) -> Option<&str> {
    name.strip_prefix("components/").filter(|n| what == Named::Script && !n.contains('/'))
}
fn component_of(what: Named, to: &str) -> Result<&str> {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    let name = component(what, to).filter(|n| n.chars().all(plain));
    name.context("A component stays in scripts/components, and its name has only a-z, 0-9 and _")
}
fn gives_component(file: &str, w: &Word) -> bool {
    let up = |n: usize| w.path.iter().rev().nth(n).map_or("", String::as_str);
    if file.ends_with(".luau") {
        let asks = [":get", ":add", ":drop"].iter().any(|c| up(0).ends_with(c)) && w.nth == 0;
        return if w.key { up(0).ends_with(":spawn") } else { asks && !["settings:get", "sim:get"].contains(&up(0)) };
    }
    let holds = w.path.len() == 1 || w.path.len() == 3 && w.path[1] == "set";
    w.key && holds && matches!(w.path[0].as_str(), "object" | "root")
}
fn parts_call(t: &str) -> bool {
    t.strip_prefix("parts.").is_some_and(|f| matches!(f, "of" | "add" | "remove" | "all"))
}
fn walk(dir: &Path, at: &str, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        if at.is_empty() && !Workspace::is_source(dir, &e.path()) {
            continue;
        }
        let path = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
        if e.path().is_dir() {
            walk(&e.path(), &path, out);
        } else if [".toml", ".luau", ".talk"].iter().any(|e| name.ends_with(e)) {
            out.push(path);
        }
    }
}
pub(in crate::project) fn means(what: Named, name: &str, along: bool, file: &str, w: &Word) -> Option<(bool, Form)> {
    let tail = |t: &str| t.rsplit([':', '.']).next().unwrap_or_default().to_string();
    let mut up = w.path.iter().rev();
    let (last, above) = (up.next().map_or("", String::as_str), up.next().map_or("", String::as_str));
    let (own, over) = (tail(last), tail(above));
    if !w.key && what.file(name).is_some_and(|f| f == w.text) {
        return Some((true, Form::File));
    }
    if !w.key && along && w.text == script_of(name) {
        return Some((true, Form::Script));
    }
    if part(what, name).is_some_and(|s| s == w.text) {
        let named = if w.key { own == "parts" } else { parts_call(last) };
        return named.then_some((true, Form::Part));
    }
    if let Some(own) = component(what, name) {
        let (form, said) =
            w.text.strip_prefix("game:").map_or((Form::Component, &*w.text), |t| (Form::OwnComponent, t));
        if said == own {
            let sure = gives_component(file, w);
            return (sure || !w.key && file.ends_with(".luau")).then_some((sure, form));
        }
    }
    if w.text != name {
        return None;
    }
    if w.key {
        return (what == Named::Material && own == "paint").then_some((true, Form::Slot));
    }
    let own = own.as_str();
    let sure = match what {
        Named::Scene => {
            matches!(own, "scene" | "scenes" | "change_scene")
                || last.ends_with(":load")
                || last.ends_with(":prepare")
                || file == "game.toml" && w.path.len() == 1 && own == "start"
                || file == "game.toml" && own == "leave_out"
                || along && own == "require"
        }
        Named::Script => own == "require",
        Named::Prefab => {
            matches!(own, "prefab" | "prefabs" | "preload") || over == "things" && file.starts_with("scenes/")
        }
        Named::Material => match own {
            "material" => {
                !matches!(over.as_str(), "collider" | "ragdoll" | "rope")
                    && !matches!(file, "fabrics.toml" | "breakables.toml" | "impacts.toml")
            }
            "surface" => file.starts_with("lands/"),
            "materials" | "decal" | "inside" => true,
            _ => over == "paint" || over == "materials" || last.ends_with(":shade"),
        },
    };
    Some((sure, Form::Name))
}
