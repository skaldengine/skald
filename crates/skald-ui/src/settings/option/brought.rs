use super::{Catalog, File};
use anyhow::{Context, Result, ensure};
use skald_packages::Packages;

impl Catalog {
    pub(in crate::settings) fn add_packages(&mut self, packs: &Packages) -> Result<()> {
        for (at, text) in packs.layers("settings.toml")? {
            let by = packs.owner(&at).unwrap_or_default();
            let may = |kind: &str, name: &str| packs.may_replace(kind, name, by);
            self.add_package(&text, may).with_context(|| format!("error in {}", at.display()))?;
        }
        Ok(())
    }
    fn add_package(&mut self, text: &str, may: impl Fn(&str, &str) -> Result<()>) -> Result<()> {
        let f: File = toml::from_str(text)?;
        ensure!(f.languages.is_empty(), "a package cannot set languages, that is for game.toml. Leave it out");
        let of_engine = |key: &&String| self.get(key).is_some() && !self.brought.options.contains(key);
        let options: Vec<String> = f.option.iter().map(|o| &o.key).filter(of_engine).cloned().collect();
        let presets = f.presets.values().flat_map(|all| all.keys());
        let changed = f.defaults.keys().chain(presets).chain(&f.hide).filter(of_engine);
        options.iter().chain(changed).try_for_each(|key| may("options", key))?;
        let is_new = |name: &String| self.brought.groups.contains(name) || self.groups.iter().all(|g| g.name != *name);
        let groups: Vec<String> = f.group.iter().map(|g| &g.name).filter(|n| !is_new(n)).cloned().collect();
        groups.iter().try_for_each(|name| may("groups", name))?;
        self.brought.options.extend(options);
        self.brought.groups.extend(groups);
        self.add(text)?;
        self.brought.groups.extend(f.group.into_iter().map(|g| g.name));
        self.brought.options.extend(f.option.into_iter().map(|o| o.key));
        Ok(())
    }
}
