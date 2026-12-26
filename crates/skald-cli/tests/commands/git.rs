use super::Project;
use serde_json::json;

#[test]
fn git_merges_scenes_with_the_installed_driver() {
    let p = Project::streets("git");
    assert!(p.git(&["init", "-q", "-b", "main"]).0);
    p.works("merge-file --install");
    let places = p.read(".gitattributes");
    assert!(places.contains("scenes/**/*.toml merge=skald"), "{places}");
    p.commits("start");
    assert!(p.git(&["checkout", "-qb", "side"]).0);
    p.works("object set taxi pos 9;0;-12");
    p.works("object rename patrol guard");
    p.commits("side");
    assert!(p.git(&["checkout", "-q", "main"]).0);
    p.works("object set taxi rot 45;0;0");
    p.works("object set patrol pos 0;0;7");
    p.works("object add --name bin model=bin");
    p.commits("main");
    let (good, said) = p.git(&["merge", "side", "-m", "both"]);
    assert!(good, "{said}\n{}", p.read("scenes/street.toml"));
    let value = |what: &str, key: &str| p.works(&format!("object get {what} {key}"))["objects"][0]["value"].clone();
    assert_eq!((value("taxi", "pos"), value("taxi", "rot")), (json!([9, 0, -12]), json!([45, 0, 0])));
    assert_eq!((value("guard", "pos"), value("bin", "model.name")), (json!([0, 0, 7]), json!("bin")));

    assert!(p.git(&["checkout", "-qb", "other"]).0);
    p.works("object set taxi pos 1;0;0");
    p.commits("other");
    assert!(p.git(&["checkout", "-q", "main"]).0);
    p.works("object set taxi pos 2;0;0");
    p.works("object set guard pos 0;0;8");
    p.commits("again");
    let (good, said) = p.git(&["merge", "other"]);
    assert!(!good && said.contains("both sides changed pos"), "{said}");
    let text = p.read("scenes/street.toml");
    assert_eq!([text.matches("<<<<<<<").count(), text.matches(">>>>>>>").count()], [1, 1], "{text}");
    assert!(text.contains("pos = [0, 0, 8]"), "{text}");
    let state = p.git(&["status", "--short"]).1;
    assert!(state.contains("UU scenes/street.toml"), "{state}");
}
