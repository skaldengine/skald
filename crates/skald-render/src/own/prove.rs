use super::{EFFECT, OwnShader, Shade, ShaderFile, Shelf, given::laid, is_effect};
use anyhow::{Context, Result, anyhow, ensure};
use skald_gpu::{OWN, ShaderPaths};
use std::sync::Arc;

pub(super) const CHECK: &str = "own_check.slang";

impl Shelf {
    pub fn prove(&self, paths: &ShaderPaths) -> Result<()> {
        self.sound()?;
        self.compile(paths)
    }
    pub fn examined(files: &[ShaderFile], paths: &ShaderPaths) -> Self {
        let mut s = Self::load(files);
        s.sift(paths);
        s
    }
    pub fn faults(&self) -> impl Iterator<Item = (&str, &str)> {
        self.faults.iter().map(|(n, why)| (n.as_str(), why.as_str()))
    }
    pub fn sound(&self) -> Result<()> {
        self.report(|_| true)
    }
    pub fn newly(&self, old: &Self) -> Result<()> {
        self.report(|n| !old.is_broken(n))
    }
    fn report(&self, counts: impl Fn(&str) -> bool) -> Result<()> {
        let mut all: Vec<&str> = vec![];
        for (_, why) in self.faults.iter().filter(|f| counts(f.0)) {
            if !all.contains(&why.as_str()) {
                all.push(why);
            }
        }
        ensure!(all.is_empty(), "{}", all.join("\n"));
        Ok(())
    }
    pub fn is_broken(&self, name: &str) -> bool {
        let whole = || name.split_once(':').is_some_and(|n| self.faults.contains_key(n.0) && self.find(name).is_none());
        self.faults.contains_key(name) || whole()
    }
    pub fn sets<'a>(&'a self, name: &str, s: &'a Shade) -> Vec<&'a String> {
        self.laid(name, s).into_iter().map(|l| l.0).collect()
    }
    pub(crate) fn laid<'a>(&'a self, name: &str, s: &'a Shade) -> Vec<(&'a String, Option<f32>)> {
        if self.is_broken(name) {
            return laid(s).collect();
        }
        self.find(name).map_or(vec![], |f| f.1.laid(s).collect())
    }
    pub(super) fn set_aside(&mut self, name: &str, why: String) {
        self.shaders.retain(|s| s.name != name);
        let file = format!("{name}.slang");
        if self.sources.get(&file).is_some_and(|s| is_effect(&s.0)) {
            self.files.remove(&file);
        }
        self.faults.insert(name.into(), why);
    }
    pub(crate) fn sift(&mut self, paths: &ShaderPaths) {
        if self.compile(paths).is_ok() {
            return;
        }
        let alone = |all: &Self, shaders: Vec<OwnShader>| Self { shaders, ..all.clone() };
        for name in self.flat() {
            let one = alone(self, vec![]);
            if let Err(e) = one.with(paths).and_then(|p| one.compile_flat(&name, &p)) {
                self.set_aside(&name, format!("{e:#}"));
            }
        }
        for s in self.shaders.clone() {
            let name = s.name.clone();
            let part = s.parts().1.map_or_else(String::new, |v| format!("\n(in the variant '{v}')"));
            if let Err(e) = alone(self, vec![s]).compile_solid(paths) {
                self.set_aside(&name, format!("{e:#}{part}"));
            }
        }
        if let Err(e) = self.compile_solid(paths) {
            for s in self.shaders.clone() {
                self.set_aside(&s.name, format!("{e:#}"));
            }
        }
    }
    fn compile(&self, paths: &ShaderPaths) -> Result<()> {
        let flat = self.flat();
        if !flat.is_empty() {
            let paths = self.with(paths)?;
            flat.iter().try_for_each(|n| self.compile_flat(n, &paths))?;
        }
        self.compile_solid(paths)
    }
    fn flat(&self) -> Vec<String> {
        let all = self.sources.iter().filter(|(f, s)| is_effect(&s.0) && self.files.contains_key(*f));
        all.filter_map(|(f, _)| Some(f.strip_suffix(".slang")?.to_string())).collect()
    }
    fn with(&self, paths: &ShaderPaths) -> Result<ShaderPaths> {
        Ok(ShaderPaths { own: Arc::new(self.own()?), ..paths.clone() })
    }
    fn compile_flat(&self, name: &str, paths: &ShaderPaths) -> Result<()> {
        let file = format!("{name}.slang");
        let label = self.sources.get(&file).map_or(&file, |s| &s.1);
        paths.prove_as(&format!("{OWN}{file}"), &EFFECT).with_context(|| label.clone())
    }
    fn compile_solid(&self, paths: &ShaderPaths) -> Result<()> {
        if !self.is_solid() {
            return Ok(());
        }
        self.with(paths)?.prove(CHECK).map_err(|e| {
            let text = format!("{e:#}");
            let bare = text.strip_prefix(CHECK).and_then(|t| t.split_once("]\n")).map_or(&*text, |t| t.1);
            anyhow!("{}", bare.trim())
        })
    }
}
