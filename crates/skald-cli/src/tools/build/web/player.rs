use super::{BTreeMap, Context, Path, PathBuf, Result, Sha256, ensure, short};
use serde::Deserialize;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const LIST: &str = "player.json";
const LICENCES: &str = "licences.txt";

#[derive(Deserialize)]
struct Listed {
    skald: String,
    files: Vec<String>,
}
pub struct Player {
    dir: PathBuf,
    files: Vec<String>,
    sum: String,
}
impl Player {
    pub fn find(home: &Path, given: Option<&Path>) -> Result<Self> {
        let made = home.join("cache/web/player");
        let own = home.join("player/web");
        let dir = match given {
            Some(p) => p.into(),
            None if !own.is_dir() && made.is_dir() => made,
            None => own,
        };
        let list = dir.join(LIST);
        let text = std::fs::read(&list).with_context(|| {
            let how = if home.join("crates").is_dir() {
                "Make it with tests/web/draw.sh and python scripts/web/player.py"
            } else {
                "Unpack Skald again"
            };
            let list = list.display();
            format!("The player for browsers is not here, {list} is missing. {how}, or name its folder with --program")
        })?;
        let Listed { skald, mut files } =
            serde_json::from_slice(&text).with_context(|| format!("{} cannot be read", list.display()))?;
        ensure!(
            skald == VERSION,
            "The player for browsers in {} belongs to Skald {skald}, and this is {VERSION}. Unpack Skald again.",
            dir.display()
        );
        files.sort();
        let mut sums = String::new();
        for f in &files {
            let plain = f.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) && !f.starts_with('.');
            ensure!(plain, "{} names a strange file: {f}", list.display());
            sums += &format!("{} {f}\n", Sha256::of_file(&dir.join(f))?);
        }
        for need in ["start.js", LICENCES] {
            ensure!(files.iter().any(|f| f == need), "{} does not name {need}. Make the player again.", list.display());
        }
        Ok(Self { dir, files, sum: short(&Sha256::of(sums.as_bytes())) })
    }
    pub fn folder(&self) -> String {
        format!("player-{}", self.sum)
    }
    pub fn files(&self) -> Result<BTreeMap<String, PathBuf>> {
        Ok(self.files.iter().map(|f| (format!("{}/{f}", self.folder()), self.dir.join(f))).collect())
    }
    pub fn size(&self) -> Result<u64> {
        let loaded = self.files.iter().filter(|f| *f != LICENCES);
        loaded.map(|f| Ok(std::fs::metadata(self.dir.join(f))?.len())).sum()
    }
}
