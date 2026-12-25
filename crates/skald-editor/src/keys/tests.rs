use super::*;
use crate::action;
use Context::{Files, Global, Hierarchy, Scene, Scripts};

const UNITY: &[(Context, &str, &str)] = &[
    (Scene, "Q", "tool.hand"),
    (Scene, "W", "tool.move"),
    (Scene, "E", "tool.rotate"),
    (Scene, "R", "tool.scale"),
    (Scene, "T", "tool.rect"),
    (Scene, "Y", "tool.all"),
    (Scene, "Z", "tool.pivot"),
    (Scene, "X", "tool.space"),
    (Scene, "F", "view.focus"),
    (Scene, "Shift+F", "view.follow"),
    (Scene, "\\", "tool.snap"),
    (Scene, "Ctrl+\\", "edit.to_grid"),
    (Scene, "Ctrl+[", "tool.finer"),
    (Scene, "Ctrl+]", "tool.coarser"),
    (Hierarchy, "H", "edit.hide"),
    (Hierarchy, "L", "edit.lock"),
    (Global, "Ctrl+P", "play.start"),
    (Global, "Ctrl+Shift+P", "play.pause"),
    (Global, "Ctrl+Alt+P", "play.step"),
    (Global, "Ctrl+K", "palette"),
    (Hierarchy, "Ctrl+D", "edit.twice"),
    (Hierarchy, "Delete", "edit.delete"),
    (Hierarchy, "F2", "edit.rename"),
    (Hierarchy, "Ctrl+C", "edit.copy"),
    (Hierarchy, "Ctrl+X", "edit.cut"),
    (Hierarchy, "Ctrl+V", "edit.paste"),
    (Hierarchy, "Ctrl+Shift+V", "edit.paste_child"),
    (Global, "Ctrl+Shift+N", "make.empty"),
    (Global, "Alt+Shift+N", "make.child"),
    (Hierarchy, "Ctrl+Shift+G", "edit.group"),
    (Hierarchy, "Ctrl+G", "edit.group"),
    (Scene, "Ctrl+Alt+F", "edit.to_view"),
    (Scene, "Ctrl+Shift+F", "edit.like_view"),
    (Files, "F2", "files.rename"),
    (Files, "Delete", "files.delete"),
    (Files, "Ctrl+Shift+F", "find.text"),
    (Scripts, "Ctrl+Shift+F", "find.text"),
    (Global, "Ctrl+Shift+F", "find.text"),
    (Global, "Ctrl+1", "window.scene"),
    (Global, "Ctrl+2", "window.game"),
    (Global, "Ctrl+3", "window.inspector"),
    (Global, "Ctrl+4", "window.hierarchy"),
    (Global, "Ctrl+5", "window.files"),
    (Global, "Ctrl+6", "window.animation"),
    (Global, "Ctrl+7", "window.profiler"),
    (Global, "Ctrl+0", "window.versions"),
    (Global, "Ctrl+Shift+C", "window.console"),
    (Global, "F5", "play.start"),
    (Global, "F6", "play.pause"),
    (Global, "F7", "play.step"),
    (Global, "Shift+F5", "play.stop"),
    (Global, "F8", "play.rewind"),
    (Scene, "Ctrl+Alt+9", "view.keep9"),
    (Scene, "9", "view.go9"),
    (Scene, "B", "tool.brush"),
    (Global, "Shift+Space", "window.full"),
];

fn keys(name: &str) -> (Keys, PathBuf) {
    let dir = std::env::temp_dir().join(format!("skald_keys_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    (Keys::load(dir.join("keys.toml"), dir.join("keys")), dir)
}
fn id(keys: &mut Keys, context: Context, chord: &str) -> &'static str {
    keys.context = context;
    keys.find(&Chord::parse(chord).unwrap()).map_or("nothing", |t| t.id())
}

#[test]
fn every_action_is_known_once() {
    let mut seen = std::collections::BTreeSet::new();
    for a in action::all() {
        assert!(seen.insert(a.id), "{} exists twice", a.id);
        assert!(a.keys.is_empty() || Chord::parse(a.keys).is_some(), "{}: keys '{}'", a.id, a.keys);
    }
}
#[test]
fn no_profile_uses_a_key_twice_or_loses_one() {
    for id in ["unity", "skald"] {
        let p = profile::load(std::path::Path::new(""), id).unwrap();
        assert_eq!(faults(&p), Vec::<String>::new(), "{id}");
    }
}
#[test]
fn the_keys_of_unity_do_what_they_do_there() {
    let (mut k, _) = keys("unity");
    let wrong: Vec<String> = UNITY
        .iter()
        .map(|(w, chord, want)| (chord, *want, id(&mut k, *w, chord)))
        .filter(|(_, want, is)| want != is)
        .map(|(chord, want, is)| format!("{chord} runs {is} instead of {want}"))
        .collect();
    assert_eq!(wrong, Vec::<String>::new());
}
#[test]
fn the_keys_of_before_are_one_choice_away() {
    let (mut k, dir) = keys("skald");
    k.choose("skald");
    assert_eq!(id(&mut k, Scene, "Ctrl+P"), "palette");
    assert_eq!(id(&mut k, Scene, "Q"), "tool.select");
    assert_eq!(id(&mut k, Scene, "Ctrl+1"), "view.keep1");
    let mut again = Keys::load(dir.join("keys.toml"), dir.join("keys"));
    assert_eq!(again.profile_id(), "skald");
    assert_eq!(id(&mut again, Scene, "L"), "tool.land");
    let _ = std::fs::remove_dir_all(dir);
}
#[test]
fn a_new_key_is_taken_from_whoever_had_it() {
    let (mut k, dir) = keys("own");
    k.set("edit.ground", Chord::parse("F5"));
    assert_eq!(id(&mut k, Global, "F5"), "edit.ground");
    assert_eq!(id(&mut k, Global, "Ctrl+P"), "play.start");
    assert_eq!(id(&mut k, Global, "End"), "nothing");
    k.save_as("My keys").unwrap();
    assert_eq!((k.profile_id(), k.profile_title()), ("my_keys", "My keys"));
    assert!(!k.is_own("edit.ground"));
    assert_eq!(id(&mut k, Global, "F5"), "edit.ground");
    assert_eq!(id(&mut k, Files, "Ctrl+Shift+F"), "find.text");
    assert_eq!(id(&mut k, Scene, "Ctrl+Shift+F"), "edit.like_view");
    assert!(k.profiles().iter().any(|p| p.1 == "My keys"));
    k.choose("unity");
    k.set("edit.ground", Chord::parse("F5"));
    k.reset();
    assert_eq!(id(&mut k, Global, "F5"), "play.start");
    let _ = std::fs::remove_dir_all(dir);
}
