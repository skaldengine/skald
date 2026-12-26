use anyhow::{Context, Result, ensure};
use skald_core::files::Workspace;
use skald_fetch::{
    Net, Progress, Stage,
    free::{Asset, Catalog, Haven, Offer, Scratch, home},
};
use std::{
    env,
    ops::ControlFlow,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

pub trait Source {
    fn all(&self) -> Result<Catalog>;
    fn files(&self, asset: &Asset, size: &str) -> Result<Offer>;
    fn load(&self, asset: &Asset, offer: &Offer) -> Result<Scratch>;
    fn pictures(&self, assets: &[&Asset]) -> Vec<PathBuf>;
}
pub type Bring = Box<dyn Fn(&Path, &str, bool) -> Result<()>>;

pub struct Desk {
    pub game: PathBuf,
    pub sheet: PathBuf,
    pub source: Box<dyn Source>,
    pub bring: Bring,
}
impl Desk {
    pub fn open(root: &Workspace, game: &str) -> Result<Self> {
        let at =
            home().context("there is no place for what is loaded: this computer does not say where your files are")?;
        let (dir, name) = (root.dir.clone(), game.to_string());
        Ok(Self {
            game: root.game(game),
            sheet: root.join("cache/assets.png"),
            source: Box::new(Online { net: Net::new(), at }),
            bring: Box::new(move |file, own, replace| import(&dir, &name, file, own, replace)),
        })
    }
}

fn import(dir: &Path, game: &str, file: &Path, name: &str, replace: bool) -> Result<()> {
    let mut run = Command::new(env::current_exe()?);
    run.current_dir(dir).args(["--game", game, "import"]).arg(file).args(["--name", name]);
    run.args(replace.then_some("--replace")).stdin(Stdio::null());
    let out = run.output().context("the import cannot be started")?;
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
    let why = Some(said(&out.stderr)).filter(|t| !t.is_empty()).unwrap_or_else(|| said(&out.stdout));
    ensure!(out.status.success(), "it was loaded, but the import failed: {why}");
    Ok(())
}

struct Online {
    net: Net,
    at: PathBuf,
}
impl Online {
    fn haven<'a>(&'a self, watch: &'a dyn Fn(Progress) -> ControlFlow<()>) -> Haven<'a> {
        Haven::new(Some(&self.net), self.at.clone(), watch)
    }
}
impl Source for Online {
    fn all(&self) -> Result<Catalog> {
        Ok(self.haven(&go_on).all()?)
    }
    fn files(&self, asset: &Asset, size: &str) -> Result<Offer> {
        Ok(self.haven(&go_on).files(asset, size)?)
    }
    fn load(&self, asset: &Asset, offer: &Offer) -> Result<Scratch> {
        let said = AtomicU64::new(0);
        let tell = |p: Progress| {
            let far = if p.stage == Stage::Loading { p.done / (p.total / 10).max(1 << 20) } else { 0 };
            if said.fetch_max(far, Relaxed) < far {
                eprintln!("{} of {} MB", p.done >> 20, p.total.div_ceil(1 << 20));
            }
            ControlFlow::Continue(())
        };
        Ok(self.haven(&tell).load(asset, offer)?)
    }
    fn pictures(&self, assets: &[&Asset]) -> Vec<PathBuf> {
        let haven = self.haven(&go_on);
        haven.pictures(assets);
        assets.iter().map(|a| haven.picture(a)).collect()
    }
}
fn go_on(_: Progress) -> ControlFlow<()> {
    ControlFlow::Continue(())
}
