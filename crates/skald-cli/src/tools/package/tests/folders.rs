use super::*;
use std::fs;

#[test]
fn a_folder_of_the_workspace_counts_before_the_list() {
    let b = racing("workspace");
    b.folder("work/packages/racing", "racing 3.0.0", &[]);
    let v = b.there_and_back("package.add", json!({"what": "racing"}));
    assert_eq!(v["changed"][0]["new"], json!("3.0"));
    assert!(v["read"].as_str().unwrap().ends_with("work/packages/racing/README.md"), "{v}");
    assert_eq!((b.lock(), b.loads.borrow().len()), (vec!["racing 3.0.0 folder".to_string()], 0));
    let list = b.run("package.list", json!({}));
    assert_eq!((&list["packages"][0]["from"], &list["folders"][0]["used_by"]), (&json!("folder"), &json!(["g"])));
}
#[test]
fn a_folder_somewhere_else_is_named_with_its_way() {
    let b = racing("elsewhere");
    b.folder("work/shared/tools", "tools 0.1.0 cars@1", &[]);
    let v = b.there_and_back("package.add", json!({"what": "../../shared/tools"}));
    assert_eq!(v["changed"][0]["new"], json!({"path": "../../shared/tools"}));
    assert_eq!(b.lock(), ["cars 1.2.3 skald", "tools 0.1.0 folder"]);
    assert!(b.says("package.add", json!({"what": "../nothing"})).contains("a package has a package.toml"));
}
#[test]
fn a_package_from_git_keeps_its_commit() {
    let b = Bench::new("git");
    b.folder("shelf/git/fog", "fog 0.4.0", &[]);
    let args = json!({"what": GIT, "tag": "v0.4.0"});
    let v = b.run("package.add", args.clone());
    assert_eq!(v["ask"][0]["from"], json!(format!("git {GIT} v0.4.0")));
    let mut args = args;
    args["yes"] = json!(true);
    b.there_and_back("package.add", args);
    assert_eq!(b.lock(), [format!("fog 0.4.0 git {GIT}")]);
    let lock = b.both().1.unwrap();
    assert!(lock.contains("tag = \"v0.4.0\"") && lock.contains("commit = \"4be1c07f"), "{lock}");
    fs::remove_dir_all(b.dir.join("store")).unwrap();
    assert_eq!(b.run("package.fetch", json!({}))["loaded"], json!(["fog 0.4.0"]));
}
#[test]
fn a_package_of_ones_own_can_go_back() {
    let b = racing("own");
    b.run("package.add", json!({"what": "racing"}));
    let before = b.both();
    let v = b.there_and_back("package.own", json!({"name": "cars"}));
    assert_eq!(v["back"], json!("skald package own cars --back"));
    let part = "work/games/g/packages/cars/parts/cars_part.luau";
    assert_eq!((b.read(part).as_deref(), &b.lock()[0][..]), (Some("return {}"), "cars 1.2.3 folder"));
    assert!(b.says("package.own", json!({"name": "cars"})).contains("folder of yours already"));
    b.put(part, "return 1");
    assert!(b.says("package.own", json!({"name": "cars", "back": true})).contains("would lose your changes"));
    b.put(part, "return {}");
    b.put("work/games/g/packages/cars/.notes", "mine");
    assert!(b.says("package.own", json!({"name": "cars", "back": true})).contains(".notes was not published"));
    fs::remove_file(b.dir.join("work/games/g/packages/cars/.notes")).unwrap();
    b.run("package.own", json!({"name": "cars", "back": true, "dry": true}));
    assert!(b.read(part).is_some());
    b.run("package.own", json!({"name": "cars", "back": true}));
    assert_eq!((b.both(), b.dir.join("work/games/g/packages/cars").exists()), (before, false));
}
#[test]
fn only_what_no_known_game_uses_is_deleted() {
    let mut b = racing("clean");
    b.run("package.add", json!({"what": "racing"}));
    b.publish("skald", "cars 1.3.0", &[]);
    b.run("package.update", json!({}));
    b.put("store/something/a.txt", "not ours");
    let v = b.run("package.clean", json!({}));
    assert!(v["unused"][0]["folder"].as_str().unwrap().starts_with("cars-1.2.3-"), "{v}");
    assert_eq!((v["unused"].as_array().unwrap().len(), &v["kept"]), (1, &json!(2)));
    let count = || fs::read_dir(b.dir.join("store")).unwrap().flatten().filter(|e| e.file_name() != ".work").count();
    assert_eq!(count(), 4);
    b.put("work/games/other/game.toml", "");
    b.put("work/games/other/packages.lock", "<<<<<<< ours");
    assert!(b.says("package.clean", json!({"apply": true})).contains("Nothing was deleted"));
    b.put("work/games/other/packages.lock", "format = 1\n");
    assert_eq!(b.run("package.clean", json!({"apply": true}))["deleted"].as_array().unwrap().len(), 1);
    assert_eq!(count(), 3);
    assert_eq!(b.run("package.clean", json!({}))["unused"], json!([]));
}
#[test]
fn a_new_package_is_there_and_can_be_added() {
    let b = Bench::new("new");
    let v = b.run("package.new", json!({"name": "posts"}));
    assert!(v["created"].as_str().unwrap().ends_with("work/packages/posts"), "{v}");
    assert_eq!(b.run("package.add", json!({"what": "posts"}))["changed"][0]["new"], json!("1.0"));
    assert!(b.says("package.new", json!({"name": "posts"})).contains("already exists"));
    for name in ["con", "skald", "engine", "game"] {
        for command in ["package.new", "package.check"] {
            assert!(b.says(command, json!({ "name": name })).contains("cannot be a package"), "{command} {name}");
        }
    }
}
#[test]
fn a_check_notices_what_was_changed_in_the_shared_folder() {
    let b = racing("spoiled-check");
    b.folder("work/packages/house", "house 1.0.0 cars@1", &[("scenes/house.toml", "")]);
    b.run("package.add", json!({"what": "cars"}));
    let mut all = fs::read_dir(b.dir.join("store")).unwrap().flatten().map(|e| e.path());
    let cars = all.find(|p| p.join("parts/cars_part.luau").exists()).unwrap();
    fs::write(cars.join("parts/cars_part.luau"), "return 1").unwrap();
    let said = b.says("package.check", json!({"name": "house"}));
    assert!(said.contains("is not as it was loaded. Delete this folder"), "{said}");
}
