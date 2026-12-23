//! Wohin ein neues Spiel kommt, und was jedes unabhängig von seiner Art mitbekommt.
use crate::{Kind, names::name_ok};
use anyhow::{Result, ensure};
use skald_files::{Workspace, is_game};
use std::path::{Path, PathBuf};

const GITIGNORE: &str = "# Made by Skald, can be deleted at any time\n/cache\n/dist\n";
const AGENTS: &str = include_str!("../../skald-cli/template/AGENTS.md");

pub struct NewGame {
    pub dir: PathBuf,
    name: String,
    /// Kommt in einen Arbeitsordner mit mehreren Spielen
    shared: bool,
}
impl NewGame {
    /// `at`: Ordner, in dem der Befehl steht. Das Spiel kommt direkt hinein, in einem Arbeitsordner nach `games/`.
    pub fn at(at: &Path, name: &str) -> Result<Self> {
        ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
        let shared = Workspace::above(at);
        let inside = at.ancestors().find(|d| shared.is_none() && is_game(d));
        if let Some(g) = inside {
            anyhow::bail!("{} is a game already. Go to another folder and create the new one there.", g.display());
        }
        let dir = shared.map_or(at.join(name), |d| d.join("games").join(name));
        ensure!(!dir.exists(), "{} already exists, nothing was overwritten", dir.display());
        Ok(Self { dir, name: name.into(), shared: shared.is_some() })
    }
    /// Alles anlegen. Geht etwas schief, bleibt kein halbes Spiel liegen
    pub fn create(&self, kind: &Kind) -> Result<()> {
        crate::create(&self.dir, &self.name, kind)?;
        let r = self.extras();
        if r.is_err() {
            std::fs::remove_dir_all(&self.dir).ok();
        }
        r
    }
    /// Notizen für Agenten, und was nicht in die Versionsverwaltung gehört
    fn extras(&self) -> Result<()> {
        std::fs::write(self.dir.join(".gitignore"), GITIGNORE)?;
        std::fs::write(self.dir.join("AGENTS.md"), AGENTS.replace("\r\n", "\n"))?;
        Ok(())
    }
    /// `scene`: Startszene, mit der man am besten anfängt
    pub fn next_steps(&self, scene: &str) -> String {
        let n = &self.name;
        let (go, game) =
            if self.shared { (String::new(), format!(" --game {n}")) } else { (format!("  cd {n}\n"), String::new()) };
        format!(
            "Next steps:\n{go}\
             \x20 skald{game} play     play it\n\
             \x20 skald{game} dev      open it, every saved file appears at once\n\
             \x20 skald{game} edit     open it in the editor\n\
             \x20 skald{game} check    check everything without a graphics card\n\
             \x20 skald{game} build    make a finished game of it that runs without Skald\n\
             The best places to start are scenes/{scene}.toml and scripts/{scene}.luau. \
             AGENTS.md has the most important things for a coding agent."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_files::MARK;

    #[test]
    fn a_new_game_goes_where_one_stands_or_into_the_workspace() {
        let d = std::env::temp_dir().join(format!("skald-new-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(d.join("docs")).unwrap();
        assert_eq!(NewGame::at(&d, "a").unwrap().dir, d.join("a"));
        std::fs::write(d.join(MARK), "").unwrap();
        assert_eq!(NewGame::at(&d.join("docs"), "a").unwrap().dir, d.join("games/a"));
        std::fs::remove_file(d.join(MARK)).unwrap();
        std::fs::write(d.join("game.toml"), "").unwrap();
        assert!(NewGame::at(&d.join("docs"), "a").is_err());
        assert!(NewGame::at(&d, "../a").is_err());
        std::fs::remove_dir_all(d).ok();
    }
}
