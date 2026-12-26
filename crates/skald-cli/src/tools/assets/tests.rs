use super::{
    book::Book,
    on,
    source::{Desk, Source},
};
use crate::{import::came_from, mcp};
use anyhow::{Result, bail};
use image::{Rgb, RgbImage};
use skald_edit::{Value, actions::Args, json};
use skald_fetch::free::{Asset, Catalog, Kind, Offer, Piece, Scratch};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    process,
    rc::Rc,
};

struct Fake {
    dir: PathBuf,
    loads: Rc<Cell<u32>>,
    mark: Rc<Cell<&'static str>>,
}
impl Fake {
    fn asset(&self, id: &str, title: &str, kind: Kind, metres: &[f32]) -> Asset {
        Asset {
            id: id.into(),
            title: title.into(),
            kind,
            about: String::new(),
            by: vec!["Mira".into()],
            tags: vec!["yard".into()],
            loads: 1,
            triangles: 0,
            metres: metres.into(),
            mark: self.mark.get().into(),
            picture: String::new(),
        }
    }
    fn names(kind: Kind) -> &'static [&'static str] {
        match kind {
            Kind::Model => &["Old_Chair.gltf"],
            Kind::Surface => &["base.png", "norm_gl.png", "orm.png"],
            Kind::Sky => &["sky.hdr"],
        }
    }
}
impl Source for Fake {
    fn all(&self) -> Result<Catalog> {
        let assets = vec![
            self.asset("Old_Chair", "Old Chair", Kind::Model, &[]),
            self.asset("bark", "Bark", Kind::Surface, &[1.0, 2.0]),
            self.asset("quarry", "Quarry", Kind::Sky, &[]),
        ];
        Ok(Catalog { assets, old: None })
    }
    fn files(&self, asset: &Asset, size: &str) -> Result<Offer> {
        let piece = |name: &&str| Piece { name: name.to_string(), url: String::new(), size: 10, md5: String::new() };
        Ok(Offer { size: size.into(), pieces: Self::names(asset.kind).iter().map(piece).collect() })
    }
    fn load(&self, asset: &Asset, offer: &Offer) -> Result<Scratch> {
        self.loads.set(self.loads.get() + 1);
        let dir = self.dir.join("work");
        fs::create_dir_all(&dir)?;
        for piece in &offer.pieces {
            match asset.kind {
                Kind::Surface => RgbImage::from_pixel(16, 32, Rgb([10, 20, 30])).save(dir.join(&piece.name))?,
                Kind::Sky => fs::write(dir.join(&piece.name), "#?RADIANCE")?,
                Kind::Model => fs::write(dir.join(&piece.name), "{}")?,
            }
        }
        Ok(Scratch::new(dir))
    }
    fn pictures(&self, assets: &[&Asset]) -> Vec<PathBuf> {
        assets.iter().map(|a| self.dir.join(&a.id)).collect()
    }
}

struct Bench {
    dir: PathBuf,
    desk: Desk,
    loads: Rc<Cell<u32>>,
    mark: Rc<Cell<&'static str>>,
}
impl Bench {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-assets-{name}-{}", process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(dir.join("game")).unwrap();
        fs::write(dir.join("game/game.toml"), "title = \"Yard\"\n").unwrap();
        let (loads, mark, game) = (Rc::default(), Rc::new(Cell::new("one")), dir.join("game"));
        let source = Fake { dir: dir.clone(), loads: Rc::clone(&loads), mark: Rc::clone(&mark) };
        let bring = move |file: &Path, name: &str, replace: bool| {
            let to = game.join("models").join(format!("{name}.skraw"));
            if to.exists() && !replace {
                bail!("{name} is there");
            }
            fs::create_dir_all(game.join("models"))?;
            fs::copy(file, to)?;
            let record = format!("[{name}]\nfile = \"C:/Users/mira/chair.gltf\"\nmodels = [\"{name}\"]\n");
            Ok(fs::write(game.join("imports.toml"), record)?)
        };
        let (game, sheet) = (dir.join("game"), dir.join("sheet.png"));
        Self { desk: Desk { game, sheet, source: Box::new(source), bring: Box::new(bring) }, dir, loads, mark }
    }
    fn on(&mut self, name: &str, args: Value) -> Result<Value> {
        on(&mut self.desk, name, &Args::from(args))
    }
    fn good(&mut self, name: &str, args: Value) -> Value {
        self.on(name, args).unwrap()
    }
    fn bad(&mut self, args: Value) -> String {
        format!("{:#}", self.on("assets.add", args).unwrap_err())
    }
    fn text(&self, file: &str) -> String {
        fs::read_to_string(self.dir.join("game").join(file)).unwrap()
    }
}
impl Drop for Bench {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

#[test]
fn a_search_says_what_there_is_and_shows_it() {
    let mut b = Bench::new("search");
    let all = b.good("assets.search", json!({"text": "yard", "limit": 2}));
    assert_eq!((all["found"].as_array().unwrap().len(), &all["more"]), (2, &json!(1)));
    let one = b.good("assets.search", json!({"text": ["old", "chair"], "kind": "model", "picture": true}));
    let chair = json!({"name": "Old_Chair", "title": "Old Chair", "kind": "model", "by": ["Mira"]});
    assert_eq!((&one["found"], &one["rows"]), (&json!([chair]), &json!([["Old_Chair"]])));
    assert!(Path::new(one["images"][0].as_str().unwrap()).exists());
    fs::write(b.dir.join("bark"), "small").unwrap();
    let small = b.good("assets.search", json!({"text": "yard", "small": true}));
    assert_eq!((small["found"][1]["picture"].is_string(), small["found"][0]["picture"].is_null()), (true, true));
    let none = b.good("assets.search", json!({"text": "zebra"}));
    assert!(none["warnings"][0].as_str().unwrap().contains("fewer"), "{none}");
    assert_eq!(b.loads.get(), 0);
}
#[test]
fn a_model_comes_through_the_import_and_its_origin_stays() {
    let mut b = Bench::new("model");
    let dry = b.good("assets.add", json!({"name": "old_chair", "dry": true}));
    assert_eq!((dry["from"]["by"][0].as_str(), b.loads.get()), (Some("Mira"), 0));
    assert!(!b.dir.join("game/assets.toml").exists());
    let done = b.good("assets.add", json!({"name": "old_chair"}));
    assert_eq!((&done["files"], &done["changed"][0]["new"]), (&json!(["models/old_chair.skraw"]), &json!("2k")));
    let book = Book::read(&b.dir.join("game")).unwrap();
    let entry = &book.model["old_chair"];
    assert_eq!((entry.id.as_str(), entry.licence.as_str(), entry.bytes), ("Old_Chair", "CC0 1.0", 10));
    assert_eq!(entry.page, "https://polyhaven.com/a/Old_Chair");
    let record = b.text("imports.toml");
    assert!(record.contains("Old_Chair.gltf") && record.contains("polyhaven") && !record.contains("mira"), "{record}");
    assert_eq!(b.good("assets.search", json!({"text": "chair"}))["found"][0]["in_game"], "old_chair");
    assert_eq!(b.good("assets.add", json!({"name": "Old_Chair"}))["there"], true);
    assert_eq!(b.loads.get(), 1);
    b.mark.set("two");
    b.good("assets.add", json!({"name": "Old_Chair", "size": "4k"}));
    assert_eq!((b.loads.get(), b.good("assets.list", json!({}))["assets"][0]["size"].clone()), (2, json!("4k")));
    assert!(!b.dir.join("work").exists());
}
#[test]
fn a_surface_becomes_a_material_that_can_be_changed() {
    let mut b = Bench::new("surface");
    b.good("assets.add", json!({"name": "bark", "as": "trunk"}));
    let game = b.dir.join("game");
    let at = |end: &str| image::open(game.join(format!("textures/trunk_{end}.png"))).unwrap().to_rgb8();
    assert_eq!((at("base").dimensions(), at("height").dimensions()), ((32, 32), (32, 32)));
    assert_eq!([at("norm").get_pixel(0, 0).0, at("orm").get_pixel(0, 0).0], [[10, 235, 30], [10, 20, 30]]);
    let table: toml::Table = b.text("materials/trunk.toml").parse().unwrap();
    let look: skald_render::MaterialDesc = table["trunk"].clone().try_into().unwrap();
    assert_eq!((look.a.set.as_str(), look.a.size), ("trunk", 2.0));
    fs::write(game.join("materials/trunk.toml"), "[trunk]\na = { set = \"trunk\", size = 5.0 }\n").unwrap();
    b.good("assets.add", json!({"name": "bark", "as": "trunk", "size": "1k"}));
    assert!(b.text("materials/trunk.toml").contains("5.0"));
}
#[test]
fn nothing_of_somebody_else_is_written_over() {
    let mut b = Bench::new("foreign");
    let game = b.dir.join("game");
    for (file, text) in [("skies/quarry.hdr", "mine"), ("materials/wood.toml", "[bark]\na = { set = \"rock\" }\n")] {
        fs::create_dir_all(game.join(file).parent().unwrap()).unwrap();
        fs::write(game.join(file), text).unwrap();
    }
    assert!(b.bad(json!({"name": "quarry"})).ends_with("skald assets add quarry --as quarry_2"));
    assert!(b.bad(json!({"name": "bark"})).contains("a material 'bark' is already there"));
    assert!(b.bad(json!({"name": "bark", "as": "../up"})).contains("cannot be used as a name"));
    assert!(b.bad(json!({"name": "old_chiar"})).contains("did you mean 'Old_Chair'?"));
    assert_eq!((b.loads.get(), b.text("skies/quarry.hdr")), (0, "mine".into()));
    b.good("assets.add", json!({"name": "quarry", "as": "quarry_2"}));
    assert_eq!(b.text("skies/quarry_2.hdr"), "#?RADIANCE");
}
#[test]
fn agents_find_the_same_commands() {
    let all = mcp::list();
    let tool = all.iter().find(|t| t["name"] == "assets").unwrap();
    assert_eq!(tool["inputSchema"]["properties"]["do"]["enum"], json!(["search", "add", "list"]));
    assert_eq!(tool["annotations"]["openWorldHint"], true);
    assert!(tool["inputSchema"]["properties"]["over"].is_null());
}
#[test]
fn an_import_without_a_record_is_no_mistake() {
    let b = Bench::new("record");
    came_from(&b.dir.join("game"), "chair", "a.gltf", "polyhaven").unwrap();
    assert!(!b.dir.join("game/imports.toml").exists());
}
