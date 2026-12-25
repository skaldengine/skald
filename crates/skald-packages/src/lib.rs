//! Pakete: Ordner mit Bauteilen, Skripten, Modellen und Szenen, die mehrere Spiele benutzen. `game.toml` nennt sie
//! unter `[packages]`. Hier steht, welche es sind und in welchem Ordner eine Datei wirklich liegt.
mod clash;
mod version;

pub use version::{Version, Wish};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_files as files;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Fassung der Schnittstelle, gegen die `needs.skald` geprüft wird
pub const ENGINE: Version = Version([0, 1, 0]);
/// In diesen Ordnern steht der Name des Pakets vor dem der Datei: `prefab = "lanterns/post"`
const NAMED: [&str; 3] = ["scripts", "prefabs", "scenes"];

/// `package.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    pub version: Version,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub authors: Vec<String>,
    /// Andere Pakete, und `skald` selbst
    #[serde(default)]
    pub needs: BTreeMap<String, Wish>,
}
#[derive(Clone, Debug)]
pub struct Package {
    pub info: Manifest,
    pub dir: PathBuf,
}
/// Ein Spiel mit seinen Paketen, in der Reihenfolge, in der gesucht wird
#[derive(Clone, Debug, Default)]
pub struct Packages {
    pub game: PathBuf,
    pub list: Arc<Vec<Package>>,
}

/// Ordner, in denen ein Paket liegen kann: beim Spiel, dann im Projekt
pub fn homes(root: &Path, game: &Path) -> [PathBuf; 2] {
    [game.join("packages"), root.join("packages")]
}
pub fn valid_name(n: &str) -> bool {
    !n.is_empty() && n != "skald" && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
impl Package {
    pub fn read(dir: &Path) -> Result<Self> {
        let f = dir.join("package.toml");
        let info: Manifest =
            toml::from_str(&files::read_to_string(&f)?).with_context(|| format!("error in {}", f.display()))?;
        let folder = dir.file_name().unwrap_or_default().to_string_lossy();
        ensure!(valid_name(&info.name), "{}: a package name has only a-z, 0-9 and _, and is not 'skald'", f.display());
        ensure!(info.name == folder, "{}: the name is '{}', but the folder is '{folder}'", f.display(), info.name);
        Ok(Self { info, dir: dir.into() })
    }
    fn find(homes: &[PathBuf], name: &str) -> Result<Self> {
        ensure!(valid_name(name), "'{name}' cannot be a package, a name has only a-z, 0-9 and _, and is not 'skald'");
        for h in homes {
            let d = h.join(name);
            if files::exists(d.join("package.toml")) {
                return Self::read(&d);
            }
        }
        let places = homes.iter().map(|h| h.join(name).display().to_string()).collect::<Vec<_>>().join(" or ");
        bail!("the package '{name}' is missing. Put it into {places}")
    }
}
/// Alle Pakete eines Ordners
pub fn all_in(home: &Path) -> Vec<Result<Package>> {
    let Ok(dirs) = std::fs::read_dir(home) else { return vec![] };
    let mut dirs: Vec<PathBuf> = dirs.flatten().map(|d| d.path()).collect();
    dirs.sort();
    dirs.iter().filter(|d| d.join("package.toml").exists()).map(|d| Package::read(d)).collect()
}

impl Packages {
    /// Alle verlangten Pakete und was sie selbst brauchen. Wer etwas braucht, steht vor dem, was er braucht
    pub fn load(root: &Path, game: &Path, wanted: &BTreeMap<String, Wish>) -> Result<Self> {
        let homes = homes(root, game);
        let mut list: Vec<Package> = vec![];
        let mut open: Vec<(String, Wish, String)> =
            wanted.iter().map(|(n, w)| (n.clone(), w.clone(), "game.toml".into())).collect();
        let mut k = 0;
        while k < open.len() {
            let (name, wish, by) = open[k].clone();
            k += 1;
            let known = list.iter().position(|p| p.info.name == name);
            let i = match known {
                Some(i) => i,
                None => {
                    let p = Package::find(&homes, &name).with_context(|| format!("{by} needs '{name}'"))?;
                    for (n, w) in &p.info.needs {
                        if n == "skald" {
                            ensure!(w.takes(ENGINE), "the package '{name}' needs skald {w}, this is {ENGINE}");
                        } else {
                            open.push((n.clone(), w.clone(), format!("the package '{name}'")));
                        }
                    }
                    list.push(p);
                    list.len() - 1
                }
            };
            let have = list[i].info.version;
            ensure!(wish.takes(have), "{by} needs '{name}' {wish}, but {} is {have}", list[i].dir.display());
        }
        Ok(Self { game: game.into(), list: Arc::new(list) })
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn dirs(&self) -> impl Iterator<Item = &Path> {
        self.list.iter().map(|p| p.dir.as_path())
    }
    /// Wo eine Datei liegt: im Spiel, sonst im ersten Paket, das sie hat. Gibt es sie nirgends, der Ort im Spiel
    pub fn path(&self, rel: &str) -> std::io::Result<PathBuf> {
        let own = files::within(&self.game, rel)?;
        if self.is_empty() || files::exists(&own) {
            return Ok(own);
        }
        Ok(self.packed(rel)?.unwrap_or(own))
    }
    fn packed(&self, rel: &str) -> std::io::Result<Option<PathBuf>> {
        let Some((top, rest)) = rel.split_once('/') else { return Ok(None) };
        if NAMED.contains(&top) {
            let Some((name, rest)) = rest.split_once('/') else { return Ok(None) };
            let Some(p) = self.list.iter().find(|p| p.info.name == name) else { return Ok(None) };
            // Auch der Ordner mit den Teilen einer Szene
            let p = files::within(&p.dir, &format!("{top}/{rest}"))?;
            return Ok((files::exists(&p) || p.is_dir()).then_some(p));
        }
        let found = self.dirs().find(|d| files::exists(d.join(rel)));
        found.map(|d| files::within(d, rel)).transpose()
    }
    pub fn raw(&self, rel: &str) -> Option<PathBuf> {
        files::check_name(rel).ok()?;
        let mut all = self.places().map(|d| (d, d.join(rel)));
        all.find(|(d, p)| files::exists(p) && files::stays(d, p)).map(|f| f.1)
    }
    pub fn allows(&self, rel: &str) -> std::io::Result<()> {
        self.places().try_for_each(|d| files::within(d, rel).map(drop))
    }
    pub fn places(&self) -> impl Iterator<Item = &Path> {
        std::iter::once(self.game.as_path()).chain(self.dirs())
    }
    /// Namen der Dateien mit dieser Endung direkt in `dir`, so wie man sie anspricht. Sortiert, jeder einmal.
    /// Szenen und Testspieler eines Pakets sind Beispiele: Man lädt sie mit ihrem Namen, das Spiel zählt sie nicht
    /// zu seinen
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let names = |d: &Path| {
            let all = files::list(d.join(dir)).into_iter().filter(|p| p.extension().is_some_and(|x| x == ext));
            all.filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).collect::<Vec<_>>()
        };
        let mut v = names(&self.game);
        if self.is_empty() || ["scenes", "bots"].contains(&dir) {
            return v;
        }
        let named = NAMED.contains(&dir);
        for p in self.list.iter() {
            let full = |n: String| if named { format!("{}/{n}", p.info.name) } else { n };
            v.extend(names(&p.dir).into_iter().map(full));
        }
        v.sort();
        v.dedup();
        v
    }
}

#[cfg(test)]
mod tests;
