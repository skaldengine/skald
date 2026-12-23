//! Material und Zeiten, bedient wie von Hand.
use super::Hand;
use skald_editor::{
    egui::PointerButton,
    profile::Frame,
    skald_edit::{ThingKind, Value, json},
};

#[test]
fn a_material_gets_layers_and_conditions() {
    let mut h = Hand::new();
    h.shell.ed.open_material("stone");
    h.frames(6);
    h.picture("material");
    let p = &mut h.shell.ed.docs.p;
    let id = p.table("materials.toml", "stone").unwrap();
    let before = p.text("materials.toml").unwrap();
    let n = p.steps().1;
    p.insert_table(id, "layers", 0, json!({ "a": { "set": "moss" } })).unwrap();
    p.insert_table(id, "layers", 1, json!({ "a": { "set": "earth" }, "where": [{ "by": "slope" }] })).unwrap();
    p.insert_item(id, "layers.0.where", 0, json!({ "by": "ground", "from": 1, "to": 0 })).unwrap();
    p.set(id, "layers.1.where.0.from", json!(0.3)).unwrap();
    p.move_item(id, "layers", 1, 0).unwrap();
    let l = p.get(id, "layers").unwrap();
    assert_eq!((&l[0]["a"]["set"], &l[0]["where"][0]["from"]), (&json!("earth"), &json!(0.3)));
    assert_eq!((&l[1]["a"]["set"], &l[1]["where"][0]["by"]), (&json!("moss"), &json!("ground")));
    assert!(p.text("materials.toml").unwrap().contains("[[stone.layers]]"));
    p.unset(id, "layers.0").unwrap();
    assert_eq!(p.get(id, "layers").unwrap()[0]["a"]["set"], json!("moss"));
    h.frames(4);
    h.picture("material_lagen");
    while h.shell.ed.docs.p.steps().1 > n {
        h.shell.ed.docs.p.undo();
    }
    assert_eq!(h.shell.ed.docs.p.text("materials.toml").unwrap(), before);
}
#[test]
fn a_new_material_opens_at_once() {
    let mut h = Hand::new();
    h.shell.ed.run("material.new");
    h.frames(4);
    h.write("Old Copper");
    h.key("Enter");
    h.frames(4);
    assert_eq!(h.shell.ed.material.name, "old_copper");
    assert!(h.shell.ed.docs.p.table("materials.toml", "old_copper").is_some());
}
#[test]
fn an_effect_is_made_and_one_of_the_engine_taken_over() {
    let mut h = Hand::new();
    h.shell.ed.run("effect.new");
    h.frames(4);
    h.write("Old Smoke");
    h.key("Enter");
    h.frames(6);
    assert_eq!(h.shell.ed.effects.name, "old_smoke");
    let list = h.shell.ed.docs.p.list("effects/old_smoke.toml");
    assert!(list.iter().any(|i| i.key == "emitter" && i.name == "smoke"));
    assert!(h.shell.ed.effects.held() && h.sees("Kind of particle"));
    h.picture("effekt");
    h.shell.ed.open_effect("torch");
    h.frames(6);
    assert!(!h.shell.ed.effects.held() && h.sees("embers"));
    h.click("Change it for this game");
    h.frames(4);
    assert!(h.shell.ed.effects.held());
    assert_eq!(h.shell.ed.docs.p.list("effects/torch.toml").iter().filter(|i| i.key == "emitter").count(), 2);
}
#[test]
fn a_prefab_is_opened_where_it_stands() {
    let mut h = Hand::new();
    let one = h.named("pedestal").unwrap();
    let at = h.shell.ed.docs.p.get(one, "pos");
    let place = |v: &Option<Value>| -> Vec<f64> {
        v.as_ref().unwrap().as_array().unwrap().iter().filter_map(Value::as_f64).collect()
    };
    let new = h.shell.ed.docs.p.make_prefab(&[one.thing], "stand", None).unwrap();
    h.shell.ed.select.only(new);
    h.shell.ed.run("prefab.open");
    h.frames(4);
    assert_eq!(h.shell.ed.docs.way_in(), [new]);
    // Der Baum zeigt nur seine Dinge, Neues kommt in seine Datei
    let part = h.named("pedestal").unwrap();
    assert_eq!(h.shell.ed.docs.list().len(), 1);
    assert_eq!(h.shell.ed.docs.target(None).0, "prefabs/stand.toml");
    h.shell.ed.select.only(part);
    h.shell.ed.run("edit.copy");
    h.frames(2);
    h.picture("prefab_offen");
    // Einmal hebt Escape die Auswahl auf, das zweite Mal führt es hinaus
    h.key("Escape");
    h.key("Escape");
    assert!(h.shell.ed.docs.way_in().is_empty() && h.shell.ed.select.primary() == Some(new.into()));
    // Eingefügt steht die Kopie in der Szene dort, wo das Teil im Prefab stand
    h.shell.ed.run("edit.paste");
    h.frames(2);
    let copy = h.shell.ed.select.primary().unwrap();
    let p = &h.shell.ed.docs.p;
    assert_eq!(p.info(copy.thing).unwrap().file, p.info(new).unwrap().file);
    assert_eq!(place(&p.get(copy, "pos")), place(&at));
}
#[test]
fn the_profiler_shows_the_slow_frame() {
    let mut h = Hand::new();
    h.shell.ed.show.push("profile".into());
    h.frames(4);
    assert!(h.shell.ed.profile.wants());
    for i in 0..300 {
        let slow = i == 200;
        let part = |name: &str, depth: u8, ms: f32| skald_editor::profile::Part { name: name.into(), depth, ms };
        let cpu =
            vec![part("game", 0, 6.0), part("physics", 1, 2.0), part("scripts", 1, if slow { 30.0 } else { 1.0 })];
        let gpu = vec![part("shadows", 0, 3.0), part("light", 0, 5.0)];
        let ms = if slow { 41.0 } else { 14.0 };
        h.shell.ed.profile.push(Frame { ms, cpu, gpu, gpu_ms: 8.0, ..Default::default() });
    }
    h.frames(4);
    h.picture("zeiten");
    assert!(h.sees("scripts") && h.sees("shadows"));
    let at = h.at("scripts");
    h.click_at(at, PointerButton::Primary);
    h.picture("zeiten_gewaehlt");
}
#[test]
fn a_pose_moves_in_time_and_a_new_one_changes_nothing() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_clips("anims/ki_wache.toml"));
    assert!(!h.shell.ed.open_clips("moves/ki_wache.toml"));
    h.frames(6);
    h.picture("animation");
    let name = h.shell.ed.clips.name.clone();
    assert!(!name.is_empty(), "the first clip is open");
    h.shell.ed.run("clips.new");
    h.frames(3);
    h.write("Wave twice");
    h.key("Enter");
    h.frames(4);
    assert_eq!(h.shell.ed.clips.name, "wave_twice");
    let id = h.shell.ed.docs.p.table("anims/ki_wache.toml", "wave_twice").unwrap();
    h.shell.ed.docs.p.set(id, "key.1.hand_r", json!([0.3, 0.2, 0])).unwrap();
    h.frames(3);
    // Ein Doppelklick in die Zeile der Haltungen setzt eine dazwischen
    let at = h.at("Poses");
    let at = skald_editor::egui::pos2(at.x + 200.0, at.y);
    h.double(at);
    h.frames(4);
    h.picture("animation_haltung");
    let k = h.shell.ed.docs.p.get(id, "key").unwrap();
    assert_eq!(k.as_array().unwrap().len(), 3, "{k}");
    let (t, x) = (k[1]["t"].as_f64().unwrap(), k[1]["hand_r"][0].as_f64().unwrap());
    assert!(t > 0.0 && t < 0.6 && x > 0.25 && x < 0.31, "{k}");
}
#[test]
fn states_of_a_movement_are_boxes() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_moves("moves/animation_held.toml"));
    h.frames(6);
    h.picture("bewegung");
    assert!(h.sees("free") && h.sees("idle"));
}
#[test]
fn an_action_gets_a_key_by_pressing_it() {
    let mut h = Hand::new();
    h.shell.ed.run("player.action");
    h.frames(3);
    h.write("Open glider");
    h.key("Enter");
    // Die Liste rollt bis zur neuen Zeile
    h.frames(60);
    h.picture("tasten");
    assert!(h.sees("Open glider"), "it is in the list");
    // Das erste Plus in der Zeile der Handlung: eine Taste der Tastatur
    let row = h.shell.find_texts("Open glider").into_iter().find(|r| r.left() < 800.0).unwrap().center().y;
    let plus = h.shell.find_texts(skald_editor::theme::icons::PLUS);
    let plus = plus.into_iter().filter(|r| (r.center().y - row).abs() < 6.0);
    let plus = plus.min_by(|a, b| a.left().total_cmp(&b.left())).unwrap().center();
    h.click_at(plus, PointerButton::Primary);
    h.picture("taste_gesucht");
    assert!(h.sees("Press a key"));
    // F6 hielte sonst das Spiel an, hier wird es die Taste der Handlung
    h.key("F6");
    let text = h.shell.ed.docs.p.text("input.toml").unwrap();
    assert!(text.contains("keys = [\"F6\"]"), "{text}");
    assert!(h.shell.ed.player.listen.is_none());
    h.shell.ed.run("player.option");
    h.frames(3);
    // `game.` steht schon da
    h.write("difficulty");
    h.key("Enter");
    h.frames(6);
    h.picture("optionen");
    let text = h.shell.ed.docs.p.text("settings.toml").unwrap();
    assert!(text.contains("key = \"game.difficulty\"") && text.contains("[[group]]"), "{text}");
}
#[test]
fn the_tests_of_the_game_are_listed() {
    let mut h = Hand::new();
    h.shell.ed.show.push("bots".into());
    h.frames(4);
    h.picture("tests");
    assert!(h.sees("Files and scenes") && h.shell.ed.bots.now.is_none());
}
#[test]
fn a_channel_of_the_mixer_is_written_and_read_by_the_engine() {
    let mut h = Hand::new();
    h.shell.ed.run("sound.bus");
    h.frames(3);
    h.write("swords");
    h.key("Enter");
    h.frames(6);
    h.picture("mischpult");
    assert!(h.sees("swords") && h.sees("master"));
    let p = &mut h.shell.ed.docs.p;
    let id = p.table("sound.toml", "bus").unwrap();
    p.set(id, "swords.eq", json!([{ "kind": "highpass", "hz": 90 }])).unwrap();
    h.frames(4);
    h.picture("mischpult_filter");
    assert!(h.sees("-4.0"), "the volume of music from sound/klang.toml");
    let a = skald_core::assets::Assets::open(&h.shell.ed.root, "labor").unwrap();
    h.shell.ed.docs.p.publish(&a);
    let b = skald_core::audio::book::Book::load(&a).unwrap();
    let k = b.desk.bus("swords").unwrap();
    assert_eq!((b.desk.buses[k].eq.len(), &b.desk.buses[b.desk.buses[k].parent].name[..]), (1, "effects"));
    assert!(b.desk.buses[b.desk.bus("music").unwrap()].gain < 0.7);
}
#[test]
fn a_scene_gets_a_source_of_sound() {
    let mut h = Hand::new();
    h.shell.ed.sound.tab = skald_editor::sound::Tab::Scene;
    h.shell.ed.show.push("sound".into());
    h.frames(6);
    let p = &mut h.shell.ed.docs.p;
    let id = p.add_table("scenes/editor.toml", "sound", false, json!({ "space": true })).unwrap();
    p.insert_table(id, "emitter", 0, json!({ "sound": "synth:brook", "pos": [1, 0, 2] })).unwrap();
    let t = p.text("scenes/editor.toml").unwrap();
    assert!(t.contains("[[sound.emitter]]"), "{t}");
    h.shell.ed.sound.at = Some(("emitter", 0));
    h.frames(4);
    h.picture("klang_szene");
    assert!(h.sees("synth:brook"));
}
#[test]
fn a_part_of_a_prefab_changes_in_one_copy_only() {
    let mut h = Hand::new();
    let file = "prefabs/editor_test_group.toml";
    let made = h.shell.ed.edit("Build", |p| {
        p.create(file)?;
        let lamp = json!({ "name": "lamp", "model": "pedestal", "light": { "power": 3 } });
        p.add(file, ThingKind::Entity, lamp, None)?;
        let scene = "scenes/editor.toml";
        let two = |x: f32| json!({ "prefab": "editor_test_group", "pos": [x, 0, 0] });
        Ok([p.add(scene, ThingKind::Prefab, two(0.0), None)?, p.add(scene, ThingKind::Prefab, two(3.0), None)?])
    });
    let [a, b] = made.unwrap();
    h.shell.ed.select.only(b);
    h.frames(4);
    h.picture("prefab");
    h.click("lamp");
    h.frames(4);
    h.picture("prefab_teil");
    assert!(h.sees("Only this copy") && h.sees("All 2 copies"));
    let p = &mut h.shell.ed.docs.p;
    let lamp = p.parts(b)[0];
    let path = p.part_path(&[lamp], "light.power").unwrap();
    p.set(b, &path, json!(9)).unwrap();
    assert_eq!((p.get(lamp, "light.power"), p.get(a, "set")), (Some(json!(3)), None));
    h.frames(3);
    // Zurück zum Ganzen: Die Liste sagt, was hier anders ist
    h.click("editor_test_group");
    h.frames(3);
    h.shell.ed.parts.open(b, vec![]);
    h.frames(3);
    assert!(h.sees("changed here"));
}
#[test]
fn only_fields_that_fit_the_shape_are_shown() {
    let mut h = Hand::new();
    h.click("warm_left");
    assert!(h.sees("Range") && !h.sees("Cone") && !h.sees("Shines to both sides"));
    let i = h.named("warm_left").unwrap();
    h.shell.ed.docs.p.set(i, "kind", json!("spot")).unwrap();
    h.frames(4);
    h.picture("lampe_kegel");
    assert!(h.sees("Cone") && h.sees("Points along") && !h.sees("Shines to both sides"));
}
