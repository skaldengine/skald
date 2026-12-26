use super::{Actions, File, LookChange};
use anyhow::Result;
use skald_packages::Packages;

impl Actions {
    pub(crate) fn with_example(&self, text: &str, packs: &Packages) -> Result<Self> {
        let (mut all, under) = (self.clone(), Self::under(packs)?);
        for a in all.list.iter_mut().filter(|a| a.off) {
            under.get(&a.name).into_iter().for_each(|b| *a = b.clone());
        }
        let mut f: File = toml::from_str(text)?;
        (f.only, f.look) = (None, LookChange::default());
        f.group.retain(|g| !self.groups.iter().any(|o| o.name == g.name));
        f.action.retain(|c| self.get(&c.name).is_none_or(|a| a.off));
        all.take(f)?;
        Ok(all)
    }
}
