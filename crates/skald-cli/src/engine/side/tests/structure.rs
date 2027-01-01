use super::{
    beside::{alone, begun_on},
    *,
};
use skald_start::figure;

fn dwelling(name: &str) -> Place {
    let p = Place::new(name);
    let game = p.0.join("games/t");
    std::fs::create_dir_all(game.join("models")).unwrap();
    figure::mesh().unwrap().save(&game.join("models/hero.skraw")).unwrap();
    let plain: String = figure::SURFACES.iter().map(|(n, _)| format!("[{n}]\na = {{ set = \"\" }}\n")).collect();
    std::fs::write(game.join("materials.toml"), plain).unwrap();
    let title = "title = \"t\"\nstart = \"menu\"\nheight = \"none\"\npreload = [\"hero\"]\n";
    std::fs::write(game.join("game.toml"), title).unwrap();
    p
}
fn held() -> Arc<Gpu> {
    let gpu = skald_render::paper(false).unwrap();
    gpu.hold_rays(true);
    gpu
}
fn has_hero(e: &Engine) -> bool {
    e.r.res.mesh_ids.contains_key("hero")
}

#[test]
fn a_flat_menu_does_not_wait_for_the_first_structure() {
    let _one = alone();
    let p = dwelling("structure");
    let mut e = begun_on(&p, held());
    (0..3).for_each(|_| frame(&mut e));
    assert!(e.gpu.is_warming() && !e.is_waiting() && !has_hero(&e));
    until(&mut e, "the programs wait for the structure", |e| e.r.has_programs(), frame);
    assert!(e.r.is_coming() && !e.r.is_3d());
    leave(&mut e, "page");
    arrive(&mut e, frame);
    assert!(e.gpu.is_warming() && !has_hero(&e), "a second page does not wait either");
    leave(&mut e, "ring");
    (0..5).for_each(|_| frame(&mut e));
    assert!(e.is_waiting() && e.prepares() && !e.r.is_3d(), "a scene in 3D waits for it");
    e.gpu.hold_rays(false);
    arrive(&mut e, frame);
    assert!(has_hero(&e) && e.r.is_3d() && !e.gpu.is_warming());
    frame(&mut e);
    assert!(e.flat.is_none());
}
#[test]
fn the_models_come_behind_the_menu_once_the_structure_is_there() {
    let _one = alone();
    let p = dwelling("behind-it");
    let mut e = begun_on(&p, held());
    frame(&mut e);
    e.gpu.hold_rays(false);
    until(&mut e, "the model never came", has_hero, frame);
    assert!(e.game.world.borrow().is_flat());
}
#[test]
fn a_game_that_ends_does_not_wait_for_the_first_structure() {
    let _one = alone();
    let p = dwelling("ends-early");
    let mut e = begun_on(&p, held());
    frame(&mut e);
    assert!(skald_gpu::is_making(), "the program ends without asking the driver");
    let gpu = e.gpu.clone();
    drop(e);
    assert!(gpu.is_warming());
    gpu.hold_rays(false);
}
#[test]
fn a_start_that_knows_the_structure_has_its_models_before_the_menu() {
    let _one = alone();
    let p = dwelling("second-start");
    let e = begun_on(&p, skald_render::paper(false).unwrap());
    assert!(has_hero(&e));
}
#[test]
fn a_game_that_begins_in_3d_waits_for_the_first_structure() {
    let p = dwelling("at-once-3d");
    let (root, gpu) = (p.root(), held());
    let ahead = Ahead::new(&root, "t", Some("room"), None).unwrap();
    let job = {
        let gpu = gpu.clone();
        std::thread::spawn(move || Engine::load(&gpu, &root, ahead, SIZE, Duration::MAX).map(|l| l.r.is_3d()))
    };
    let begin = Instant::now();
    while !gpu.is_warming() {
        assert!(begin.elapsed() < PATIENCE && !job.is_finished());
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(200));
    assert!(!job.is_finished() && !gpu.warmed(Duration::ZERO));
    gpu.hold_rays(false);
    assert!(job.join().unwrap().unwrap() && gpu.warmed(Duration::ZERO));
}
