mod before;
mod beside;
mod first;
mod measured;
mod programs;
mod quality;
mod saved;
mod structure;
mod worn;

use super::super::{Ahead, Engine, Eye, ahead::wanted, idle};
use skald_core::{assets::Assets, files::Workspace};
use skald_gpu::Gpu;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

const SIZE: [u32; 2] = [320, 180];
const PATIENCE: Duration = Duration::from_secs(300);
const SNOW: [&str; 2] = ["snow_fresh", "snow_packed"];
const FILES: [(&str, &str); 12] = [
    ("games/t/game.toml", "title = \"t\"\nstart = \"menu\"\nheight = \"none\"\nload = \"scene\"\n"),
    ("games/t/materials.toml", ""),
    ("games/t/lands/hill.toml", "size = 64\nbase = 2\n[[ground]]\nname = \"meadow\"\nmaterial = { set = \"\" }\n"),
    ("games/t/scenes/menu.toml", "[canvas]\nheight = 10\n"),
    ("games/t/scenes/page.toml", "[canvas]\nheight = 10\n"),
    ("games/t/scenes/room.toml", ""),
    ("games/t/scenes/ring.toml", "land = \"hill\"\n[camera]\npos = [0, 9, 9]\ntarget = [0, 2, 0]\n"),
    ("games/t/scripts/menu.luau", ""),
    ("games/t/scripts/page.luau", ""),
    ("games/t/scripts/room.luau", ""),
    ("games/t/scripts/ring.luau", ""),
    ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
];

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-side-{name}-{}", std::process::id()));
        for (f, t) in FILES {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), t).unwrap();
        }
        let textures = dir.join("games/t/textures");
        std::fs::create_dir_all(&textures).unwrap();
        for (set, part) in SNOW.iter().flat_map(|s| ["base", "norm", "orm", "height"].map(|p| (s, p))) {
            image::RgbImage::from_pixel(4, 4, image::Rgb([128, 128, 255]))
                .save(textures.join(format!("{set}_{part}.png")))
                .unwrap();
        }
        Self(dir)
    }
    fn root(&self) -> Workspace {
        Workspace::shared(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), &self.0)
    }
    fn engine(&self, scene: Option<&str>) -> Engine {
        self.begun(scene, None)
    }
    fn begun(&self, scene: Option<&str>, opened: Option<Assets>) -> Engine {
        self.with(Ahead::new(&self.root(), "t", scene, opened).unwrap())
    }
    fn with(&self, ahead: Ahead) -> Engine {
        self.on(skald_render::paper(false).unwrap(), ahead)
    }
    fn on(&self, gpu: Arc<Gpu>, ahead: Ahead) -> Engine {
        let root = self.root();
        let l = Engine::load(&gpu, &root, ahead, SIZE, Duration::MAX).unwrap();
        Engine::new(gpu, l, SIZE, Default::default()).unwrap()
    }
    fn window(&self) -> Engine {
        let mut e = self.engine(None);
        e.gently();
        e.play_for_someone();
        e
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn frame(e: &mut Engine) {
    e.tick(idle()).unwrap();
    e.draw(None, &Eye::default()).unwrap();
}
fn leave(e: &mut Engine, scene: &str) {
    e.game.eval(&format!("world:load('{scene}')")).unwrap();
    e.tick(idle()).unwrap();
    assert_eq!(e.game.world.borrow().scene_name, scene);
}
fn until(e: &mut Engine, what: &str, done: impl Fn(&Engine) -> bool, mut each: impl FnMut(&mut Engine)) {
    let begin = Instant::now();
    while !done(e) {
        let state = (e.r.is_coming(), e.stock.share(&e.r), e.stock.arriving());
        assert!(begin.elapsed() < PATIENCE, "{what} after {PATIENCE:?}: 3D side, share, still loading {state:?}");
        each(e);
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn arrive(e: &mut Engine, each: impl FnMut(&mut Engine)) {
    until(e, "the scene has not arrived", |e| !e.is_waiting(), each);
}

#[test]
fn a_film_goes_from_a_flat_menu_into_a_landscape_and_back() {
    let p = Place::new("film");
    let mut e = p.engine(None);
    frame(&mut e);
    assert!(!e.r.is_3d());
    for scene in ["ring", "page", "room", "menu", "ring"] {
        leave(&mut e, scene);
        frame(&mut e);
        frame(&mut e);
        assert_eq!(e.flat.is_some(), ["page", "menu"].contains(&scene), "{scene}");
    }
    assert!(e.r.is_3d());
}
#[test]
fn a_scene_named_at_the_start_brings_its_own_side() {
    let p = Place::new("named");
    let mut e = p.engine(Some("ring"));
    assert!(e.r.is_3d());
    frame(&mut e);
    leave(&mut e, "menu");
    frame(&mut e);
    assert!(e.flat.is_some());
}
#[test]
fn a_window_reaches_a_landscape_whether_it_is_seen_or_not() {
    let p = Place::new("window");
    let mut seen = p.window();
    frame(&mut seen);
    leave(&mut seen, "ring");
    seen.draw(None, &Eye::default()).unwrap();
    assert!(seen.is_waiting() && seen.r.is_3d(), "the 3D side starts behind the black picture");
    arrive(&mut seen, frame);
    frame(&mut seen);
    assert!(seen.flat.is_none());

    let mut hidden = p.window();
    frame(&mut hidden);
    leave(&mut hidden, "ring");
    arrive(&mut hidden, |e| e.tick(idle()).unwrap());
    assert!(!hidden.r.is_3d(), "nothing was drawn yet");
    frame(&mut hidden);
    assert!(hidden.r.is_3d());
}
#[test]
fn a_window_prepares_every_scene_in_3d_behind_the_page_before_a_flat_menu() {
    let p = Place::new("page");
    let materials = "[pane]\na = { set = \"\" }\nglass = {}\n";
    std::fs::write(p.0.join("games/t/materials.toml"), materials).unwrap();
    let a = Assets::open(&p.root(), "t").unwrap();
    let of = |scene, page| {
        let s = wanted(&a, scene, page).unwrap();
        [s.flat, s.both, s.land, s.rare.clear]
    };
    assert_eq!(of("menu", true), [true; 4]);
    assert_eq!(of("menu", false), [true, false, false, false], "a picture or a film only takes what it needs");
    assert_eq!(of("room", true), [false, false, false, true], "a start in 3D takes no longer than before");

    let p = Place::new("behind");
    let mut e = p.begun(None, Some(Assets::open(&p.root(), "t").unwrap()));
    assert!(e.r.is_3d() && e.game.world.borrow().is_flat());
    frame(&mut e);
    for f in ["scenes/ring.toml", "scenes/room.toml", "scripts/ring.luau", "scripts/room.luau"] {
        std::fs::remove_file(p.0.join("games/t").join(f)).unwrap();
    }
    let mut e = p.begun(None, Some(Assets::open(&p.root(), "t").unwrap()));
    frame(&mut e);
    assert!(!e.r.is_3d(), "a game that only has 2D");
}
#[test]
fn a_window_that_only_shows_2d_never_starts_the_3d_side() {
    let p = Place::new("flat");
    let mut e = p.window();
    frame(&mut e);
    for scene in ["page", "menu"] {
        leave(&mut e, scene);
        e.draw(None, &Eye::default()).unwrap();
        arrive(&mut e, frame);
        frame(&mut e);
        assert!(!e.r.is_3d(), "{scene}");
    }
}
#[test]
fn a_game_that_is_put_in_place_brings_its_side() {
    let p = Place::new("replaced");
    let mut e = p.window();
    frame(&mut e);
    let g = e.game.again(&e.a, "ring", Default::default()).unwrap();
    e.replace(g).unwrap();
    arrive(&mut e, |e| e.tick(idle()).unwrap());
    e.draw(None, &Eye::default()).unwrap();
    assert!(e.r.is_3d());
}
#[test]
fn a_scene_prepared_in_the_menu_is_drawn_at_once() {
    let p = Place::new("prepared");
    let mut e = p.window();
    e.game.eval("world:prepare('ring')").unwrap();
    until(&mut e, "the scene is not prepared", |e| e.game.upcoming().is_some(), frame);
    assert!(!e.r.is_3d());
    leave(&mut e, "ring");
    e.draw(None, &Eye::default()).unwrap();
    arrive(&mut e, frame);
    frame(&mut e);
    assert!(e.r.is_3d());
}
#[test]
fn the_size_of_the_chosen_upscaler_counts_after_a_flat_start() {
    let p = Place::new("size");
    let mut e = p.window();
    e.choose(&["graphics.upscale_mode=performance".into()]).unwrap();
    frame(&mut e);
    leave(&mut e, "room");
    arrive(&mut e, frame);
    frame(&mut e);
    let mut there = p.engine(Some("room"));
    there.play_for_someone();
    there.choose(&["graphics.upscale_mode=performance".into()]).unwrap();
    assert!(!e.applied.auto && e.r.quality.scale < 0.9, "{}", e.r.quality.scale);
    assert_eq!(e.r.quality.scale, there.r.quality.scale);
}
