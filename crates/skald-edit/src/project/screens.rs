use super::Project;
use anyhow::{Result, anyhow, bail};
use skald_core::scene::object::closest;
use skald_screen::{Change, Screen, change, read};

impl Project {
    pub fn screens(&self) -> Vec<String> {
        let open = self.files.iter().filter(|(_, f)| !f.is_gone()).map(|(name, _)| name.clone());
        let mut all: Vec<String> = self.below("screens").into_iter().chain(open).collect();
        all.retain(|f| f.starts_with("screens/") && f.ends_with(".toml"));
        all.sort();
        all.dedup();
        all
    }
    pub fn open_screen(&mut self, name: &str) -> Result<String> {
        let short = name.strip_prefix("screens/").unwrap_or(name);
        let short = short.strip_suffix(".toml").unwrap_or(short);
        let file = format!("screens/{short}.toml");
        let all = self.screens();
        if !all.contains(&file) {
            let names: Vec<&str> = all.iter().map(|f| &f["screens/".len()..f.len() - ".toml".len()]).collect();
            if names.is_empty() {
                bail!("there is no screen '{short}', the folder screens/ is empty");
            }
            let near = closest(short, names.iter().copied());
            let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
            bail!("there is no screen '{short}'{near}. Here are: {}", names.join(", "));
        }
        self.open(&file)?;
        Ok(file)
    }
    pub fn screen(&self, file: &str) -> Result<Screen> {
        let text = self.text(file).ok_or_else(|| anyhow!("{file} is not open"))?;
        read(file, &text).map_err(|faults| anyhow!("{faults}"))
    }
    pub fn change_screen(&mut self, file: &str, label: &str, all: &[Change]) -> Result<()> {
        let text = self.text(file).ok_or_else(|| anyhow!("{file} is not open"))?;
        let new = change(file, &text, all).map_err(|faults| anyhow!("{faults}"))?;
        self.edit(label, |p| p.set_text(file, &new))
    }
}
