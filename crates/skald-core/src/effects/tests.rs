use super::*;

#[test]
fn library_is_sound() {
    let l = Library::plain();
    l.check().unwrap();
    assert_eq!(l.0.len(), LIBRARY.len());
}
#[test]
fn a_surface_picks_its_variant() {
    let l = Library::plain();
    let on = |s| l.on("bullet", s);
    assert_eq!(
        [on("wood"), on("brick"), on("gravel"), on("cloth")],
        ["bullet_wood", "bullet_stone", "bullet_earth", "bullet"]
    );
    assert_eq!([l.on("tyre", "gravel"), l.on("tyre", "stone")], ["tyre_gravel", "tyre"]);
}
#[test]
fn unknown_keys_and_children_are_errors() {
    assert!(toml::from_str::<EffectDesc>("[[emitter]]\nsize = [1, 2]\nspeed = 3").is_err());
    let mut l = Library::plain();
    let d = |t: &str| toml::from_str::<EffectDesc>(t).unwrap();
    let e = l.put("x", d("[[emitter]]\nrate = 1\nchild = 'nowhere'")).unwrap_err();
    assert!(format!("{e:#}").contains("There is no effect 'nowhere'"), "{e:#}");
    assert!(l.get("x").is_err(), "a broken effect must not replace anything");
    l.put("x", d("[[emitter]]\nrate = 1\nchild = 'splash_drop'")).unwrap();
}
#[test]
fn a_volume_plays_once_or_goes_round() {
    let once = VolumeDesc { seconds: 2.0, delay: 1.0, ..Default::default() };
    assert_eq!([0.5, 1.0, 2.0, 3.5].map(|t| once.part(t)), [None, Some(0.0), Some(0.5), None]);
    let round = VolumeDesc { loops: true, ..once };
    assert_eq!([0.5, 2.0, 4.0].map(|t| round.part(t)), [None, Some(0.5), Some(0.5)]);
}
