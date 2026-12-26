use super::Project;
use anyhow::{Result, bail};
use std::path::PathBuf;

const READ: [&str; 2] = ["scenes/", "scripts/"];

impl Project {
    pub fn brought(&self, file: &str) -> Option<PathBuf> {
        let new = self.files.get(file).is_some_and(|f| f.disk.is_none());
        if new || !READ.iter().any(|dir| file.starts_with(dir)) { None } else { self.packs.brings(file) }
    }
    pub(super) fn place(&self, file: &str) -> PathBuf {
        self.brought(file).unwrap_or_else(|| self.game.join(file))
    }
    pub(super) fn spare_packages(&mut self) -> Result<()> {
        let touched: Vec<String> = self.history.before.keys().filter(|f| self.brought(f).is_some()).cloned().collect();
        for file in &touched {
            let old = self.history.before.remove(file).flatten();
            if let Some((now, old)) = self.files.get_mut(file).zip(old) {
                now.blocks = old;
            }
            self.revision += 1;
        }
        let Some(file) = touched.first() else { return Ok(()) };
        let package = file.split('/').nth(1).unwrap_or_default();
        bail!(
            "{file} belongs to the package '{package}', so it can only be read here. Copy the scene, the copy belongs \
             to the game and can be changed"
        )
    }
}

#[cfg(test)]
mod tests;
