use super::stays;
use crate::{
    assets::Assets,
    scene::{ColliderDesc, EntityDesc, SceneDesc},
    world::World,
};
use glam::Vec3;

#[test]
fn the_far_view_shows_what_lies_in_a_folder_and_not_what_is_carried() {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    w.models.insert("house".into(), Default::default());
    let block = || Some(ColliderDesc { shape: "box".into(), size: vec![0.5; 3], ..Default::default() });
    let mut spawn = |x: f32, mass: f32, far: f32| {
        let d =
            EntityDesc { model: "house".into(), pos: Vec3::X * x, mass, far, collider: block(), ..Default::default() };
        w.spawn(&d).unwrap()
    };
    let [folder, cart, house, hut] =
        [spawn(0.0, 0.0, 0.0), spawn(3.0, 5.0, 0.0), spawn(6.0, 0.0, 0.0), spawn(9.0, 0.0, 50.0)];
    let seen = |w: &World, id: u32| stays(w, w.get(id).unwrap(), 100.0);
    assert!(seen(&w, house) && !seen(&w, hut));
    w.hang_in_place(house, Some(folder)).unwrap();
    assert!(seen(&w, house));
    w.hang_in_place(folder, Some(cart)).unwrap();
    assert!(!seen(&w, house) && !seen(&w, folder));
    w.hang_in_place(folder, None).unwrap();
    assert!(seen(&w, house));
    w.hang_on(house, folder, None, Vec3::Y, Vec3::ZERO).unwrap();
    assert!(!seen(&w, house) && seen(&w, folder));
}
