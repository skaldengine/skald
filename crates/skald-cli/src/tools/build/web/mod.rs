mod archive;
mod page;
mod player;
mod serve;
#[cfg(test)]
mod tests;

pub use serve::play;

use super::{clear, file_name, fill, folder, items::Items, leave_out, report, split};
use crate::tools::check;
use anyhow::{Context, Result, ensure};
use player::Player;
use serde_json::json;
use skald_core::{
    assets::{Assets, Split},
    files::{self, Manifest, Workspace, Writer},
    scene::SceneDesc,
};
use skald_packages::sum::Sha256;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Instant,
};

const PART: u64 = 20_000_000;
const LARGE: u64 = 200_000_000;
const MOST: u64 = 1_000_000_000;
const FILES: usize = 1000;
const PAGE: &str = "index.html";

pub struct Site {
    title: String,
    game: String,
    files: BTreeMap<String, PathBuf>,
    engine: u64,
    first: u64,
    packs: u64,
}

pub fn build(root: &Workspace, game: &str, out: Option<PathBuf>, program: Option<&Path>) -> Result<()> {
    let t = Instant::now();
    let player = Player::find(&root.home, program)?;
    let err = check(root, game, true)?;
    ensure!(err.is_empty(), "Fix these errors first:\n{}", err.join("\n"));
    println!("Checked ({:.0} s).", t.elapsed().as_secs_f32());
    let site = Site::make(root, game, &player)?;
    let title = file_name(&site.title).unwrap_or(game.into()) + " web";
    let dist = out.unwrap_or_else(|| root.join("dist").join(title));
    site.write(&dist)?;
    let zip = beside(&dist)?;
    archive::write(&zip, &site.files)?;
    report(&dist, t);
    println!("{}", site.sizes());
    if site.packs > LARGE {
        println!("That is much for a page. Pages such as itch.io often allow less. See: skald docs browser");
    }
    println!("To upload it in one piece: {}\nTo try it here: skald play --web", zip.display());
    Ok(())
}
fn mega(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}
fn beside(dist: &Path) -> Result<PathBuf> {
    let mut name = dist.file_name().context("The folder of --out needs a name")?.to_os_string();
    name.push(".zip");
    Ok(dist.with_file_name(name))
}
fn fits(a: &Assets) -> Result<()> {
    let scenes = a.list("scenes", "toml");
    let deep: Vec<_> = scenes.into_iter().filter(|s| !SceneDesc::head(a, s).is_ok_and(|d| d.is_flat())).collect();
    ensure!(
        deep.is_empty(),
        "Only 2D games run in a browser so far, and these scenes are 3D: {}. A scene is 2D when it has a [canvas]. \
         See: skald docs browser",
        deep.join(", ")
    );
    let own: Vec<_> = a.shaders().into_iter().map(|s| s.label).collect();
    if !own.is_empty() {
        println!("In a browser these shaders do nothing yet, what wears them is a plain picture: {}", own.join(", "));
    }
    Ok(())
}
impl Site {
    fn make(root: &Workspace, game: &str, player: &Player) -> Result<Self> {
        let mut a = Assets::open(root, game)?;
        let changes = a.packs.changes();
        ensure!(changes.is_empty(), "{}", changes.join("\n"));
        leave_out(&mut a)?;
        fits(&a)?;
        let items = Items::for_web(game, &mut a)?;
        let own = root.join("cache/build_web").join(game.trim_start_matches("../"));
        let inside = own.join("packs");
        if inside.exists() {
            std::fs::remove_dir_all(&inside).with_context(|| format!("could not empty {}", inside.display()))?;
        }
        folder(&inside)?;
        let mut site = Self {
            title: a.info.title.clone(),
            game: game.into(),
            files: player.files()?,
            engine: player.size()?,
            first: player.size()?,
            packs: 0,
        };
        let mut packs = vec![];
        for (name, items) in split::split(&a, Split::Scenes, items)? {
            let mut w = Writer::new(&inside, &name, Some(PART));
            fill(&mut w, &items)?;
            for id in w.finish()? {
                let (from, sum, size) = site.add(&inside.join(&id.file), "packs/", &id.file)?;
                site.packs += size;
                site.first += if name == split::BASE { size } else { 0 };
                packs.push(json!({"file": id.file, "id": id.id, "from": from, "size": size, "sum": sum.to_string()}));
            }
        }
        ensure!(
            site.packs <= MOST,
            "The game has {:.0} MB. A page can have {:.0} MB at most, because a browser keeps all of it in memory. \
             Leave scenes out with leave_out in [build] of game.toml.",
            mega(site.packs),
            mega(MOST)
        );
        let info = json!({
            "game": game,
            "title": site.title,
            "start": a.info.start,
            "saves": a.info.clone().own(a.name()),
            "packs": packs,
        });
        let list = own.join("game.json");
        std::fs::write(&list, serde_json::to_vec(&info)?).with_context(|| cannot(&list))?;
        let list = site.add(&list, "", "game.json")?.0;
        let picture = page::picture(&a)?;
        let picture = picture.map(|p| site.add(&p, "", &format!("cover.{}", page::ending(&p)))).transpose()?;
        site.first += picture.as_ref().map_or(0, |p| p.2);
        let text = page::text(&a.info, &player.folder(), &list, picture.as_ref().map(|p| &*p.0))?;
        let to = own.join(PAGE);
        std::fs::write(&to, text).with_context(|| cannot(&to))?;
        site.files.insert(PAGE.into(), to);
        ensure!(
            site.files.len() <= FILES,
            "The page would have {} files, and itch.io takes {FILES}. Put small scenes together, or leave some out \
             with leave_out in [build] of game.toml.",
            site.files.len()
        );
        Ok(site)
    }
    fn add(&mut self, from: &Path, dir: &str, name: &str) -> Result<(String, Sha256, u64)> {
        let sum = Sha256::of_file(from)?;
        let (stem, end) = name.rsplit_once('.').context("a file without an ending")?;
        let to = format!("{dir}{stem}-{}.{end}", short(&sum));
        self.files.insert(to.clone(), from.into());
        Ok((to, sum, files::size(from)?))
    }
    fn sizes(&self) -> String {
        let [first, engine, packs] = [self.first, self.engine, self.packs].map(mega);
        format!(
            "Up to the first picture a browser loads {first:.1} MB. {engine:.1} MB of it are the engine, the same for \
             every game. All packs of this game together have {packs:.1} MB."
        )
    }
    fn write(&self, dist: &Path) -> Result<()> {
        clear(dist, PAGE)?;
        folder(dist)?;
        let m = Manifest { game: self.game.clone(), files: self.files.keys().cloned().collect(), ..Default::default() };
        Manifest { building: true, ..m.clone() }.write(dist)?;
        self.files.iter().try_for_each(|(to, from)| super::copy(from, &dist.join(to)))?;
        m.write(dist)
    }
}
fn cannot(p: &Path) -> String {
    format!("could not write {}", p.display())
}
fn short(sum: &Sha256) -> String {
    sum.to_string()[..12].into()
}
