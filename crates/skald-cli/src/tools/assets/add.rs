use super::{
    book::{Book, Entry, FILE},
    find::warned,
    source::Desk,
    surface,
};
use crate::{
    import::came_from,
    names::{name_ok, slug},
    tools::material::known,
};
use anyhow::{Context, Result, bail, ensure};
use skald_core::scene::object::closest;
use skald_edit::{
    actions::{Answer, Args, Change},
    json,
};
use skald_fetch::free::{Asset, Catalog, Kind, Offer, Scratch};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};

const PLACE: &str = "polyhaven";
const PICTURES: [&str; 4] = ["base", "norm", "orm", "height"];

fn chosen<'a>(catalog: &'a Catalog, id: &str) -> Result<&'a Asset> {
    catalog.find(id).with_context(|| {
        let all: Vec<String> = catalog.assets.iter().map(|a| a.id.to_lowercase()).collect();
        let near = closest(&id.to_lowercase(), all.iter().map(String::as_str)).and_then(|n| catalog.find(n));
        let near = near.or_else(|| catalog.search(id, None).first().copied());
        let near = near.map_or(".".into(), |a| format!(", did you mean '{}'?", a.id));
        format!("there is no '{id}'{near} Names are shown by: skald assets search {id}")
    })
}
fn files(kind: Kind, name: &str) -> Vec<String> {
    match kind {
        Kind::Model => vec![format!("models/{name}.skraw")],
        Kind::Surface => PICTURES.iter().map(|end| format!("textures/{name}_{end}.png")).collect(),
        Kind::Sky => vec![format!("skies/{name}.hdr")],
    }
}
fn next(kind: Kind, name: &str) -> String {
    match kind {
        Kind::Model => format!("model = \"{name}\" at an object shows it, it was measured in metres"),
        Kind::Surface => format!("paint = {{ old = \"{name}\" }} at an object puts it on a model"),
        Kind::Sky => format!("sky_image = \"{name}\" in [env] of a scene hangs it up"),
    }
}

pub fn add(desk: &mut Desk, args: &Args) -> Result<Answer> {
    let id = args.text("id").unwrap_or_default();
    ensure!(desk.game.join("game.toml").exists(), "there is no game in {}", desk.game.display());
    let catalog = desk.source.all()?;
    let asset = chosen(&catalog, id)?;
    let name = args.text("name").map_or_else(|| slug(&asset.id), String::from);
    ensure!(name_ok(&name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    let size = args.text("size").unwrap_or("2k");
    let book = Book::read(&desk.game)?;
    let old = book.of(asset.kind).get(&name).filter(|e| e.id == asset.id);
    let files = files(asset.kind, &name);
    let there = files.iter().filter(|f| desk.game.join(f).exists()).count();
    if old.is_none() {
        is_free(desk, asset, &name, &files)?;
    }
    let mut answer = Answer { warnings: warned(&catalog), ..Answer::default() };
    let mut tell = |key: &str, value| drop(answer.more.insert(key.into(), value));
    tell("name", json!(name));
    tell("kind", json!(asset.kind));
    tell("files", json!(files));
    tell("next", json!(next(asset.kind, &name)));
    if old.is_some_and(|e| e.size == size && e.checksum == asset.mark) && there == files.len() {
        tell("there", json!(true));
        return Ok(answer);
    }
    let offer = desk.source.files(asset, size)?;
    let entry = Entry::new(asset, &offer);
    tell("from", json!(entry));
    if args.yes("dry") {
        return Ok(answer);
    }
    let scratch = desk.source.load(asset, &offer)?;
    bring(desk, asset, &name, &offer, &scratch, old.is_some())?;
    let mut book = Book::read(&desk.game)?;
    book.note(asset.kind, &name, entry);
    book.write(&desk.game)?;
    let key = format!("{}.{name}", asset.kind.word());
    let old = old.map_or(json!(null), |e| json!(e.size));
    answer.changed = vec![Change { file: FILE.into(), key, old, new: json!(offer.size), ..Change::default() }];
    Ok(answer)
}
fn is_free(desk: &Desk, asset: &Asset, name: &str, files: &[String]) -> Result<()> {
    let taken = files.iter().find(|f| desk.game.join(f).exists()).cloned();
    let taken = match taken {
        None if asset.kind == Kind::Surface => known(&desk.game, name)?.map(|_| format!("a material '{name}'")),
        taken => taken,
    };
    if let Some(taken) = taken {
        bail!(
            "{taken} is already there and is something else. Take another name: skald assets add {} --name {name}_2",
            asset.id
        );
    }
    Ok(())
}
fn bring(desk: &Desk, asset: &Asset, name: &str, offer: &Offer, scratch: &Scratch, again: bool) -> Result<()> {
    let from = scratch.path();
    match asset.kind {
        Kind::Model => {
            let file = format!("{}.gltf", asset.id);
            (desk.bring)(&from.join(&file), name, again)?;
            came_from(&desk.game, name, &file, PLACE)
        }
        Kind::Surface => {
            surface::make(&desk.game, name, asset, offer, from)?;
            if known(&desk.game, name)?.is_none() { surface::table(&desk.game, name, asset) } else { Ok(()) }
        }
        Kind::Sky => sky(&from.join("sky.hdr"), &desk.game.join("skies").join(format!("{name}.hdr"))),
    }
}
fn sky(from: &Path, to: &Path) -> Result<()> {
    let mut head = [0; 2];
    File::open(from)?.read_exact(&mut head)?;
    ensure!(&head == b"#?", "what was loaded is not a picture of a sky");
    let part = to.with_extension("part");
    fs::create_dir_all(to.parent().unwrap_or(to))?;
    fs::copy(from, &part).with_context(|| format!("could not write {}", part.display()))?;
    fs::rename(&part, to).with_context(|| format!("could not write {}", to.display()))
}
