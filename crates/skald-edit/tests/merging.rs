use skald_core::scene::object::{Components, Object, read};
use skald_edit::{Merged, merge_texts};

const CASES: &str = include_str!("../../skald-scene/tests/objects/merge.toml");

fn changed(base: &str, side: &toml::Value) -> String {
    side.as_array().unwrap().iter().fold(base.to_string(), |text, change| {
        let (from, to) = (change[0].as_str().unwrap(), change[1].as_str().unwrap());
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text.replace(from, to)
    })
}
fn without(base: &str, name: &str) -> String {
    let own = [format!("name = \"{name}\"\n"), format!("name = \"{name}/")];
    let blocks = base.split("\n\n").filter(|b| !own.iter().any(|o| b.contains(o)));
    blocks.collect::<Vec<_>>().join("\n\n")
}
fn merged(base: &str, ours: &str, theirs: &str) -> Merged {
    merge_texts("scenes/x.toml", base, ours, theirs).unwrap()
}
fn scene(text: &str) -> Vec<Object> {
    let text = |name: &str| (name == "scenes/x.toml").then(|| text.to_string());
    read(&["scenes/x.toml"], &text, &Components::engine()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn nine_cases_with_the_driver() {
    let all: toml::Table = CASES.replace("\r\n", "\n").parse().unwrap();
    let base = all["base"].as_str().unwrap();
    let has: [&[&str]; 9] = [
        &["car/flag", "van/flag"],
        &["taxi", "taxi/lamp"],
        &["taxi", "taxi/lamp"],
        &["garage/van", "garage/van/wheel"],
        &["taxi", "taxi/flag"],
        &["tree", "bench"],
        &["car/flag", "car/horn"],
        &[],
        &[],
    ];
    let cases = all["case"].as_array().unwrap();
    assert_eq!(cases.len(), has.len());
    for (case, has) in cases.iter().zip(has) {
        let name = case["name"].as_str().unwrap();
        let one = match case.get("delete") {
            Some(gone) => without(base, gone.as_str().unwrap()),
            None => changed(base, &case["one"]),
        };
        let two = changed(base, &case["two"]);
        for (ours, theirs) in [(&one, &two), (&two, &one)] {
            let m = merged(base, ours, theirs);
            assert_eq!(m.conflicts.is_empty(), !has.is_empty(), "{name}: {:?}\n{}", m.conflicts, m.text);
            assert_eq!(m.text.contains("<<<<<<<"), has.is_empty(), "{name}\n{}", m.text);
            if has.is_empty() {
                continue;
            }
            assert!(!m.text.contains("\n\n\n") && !m.text.ends_with("\n\n"), "{name}\n{}", m.text);
            assert_eq!(m.text.matches("\n\n[[object]]").count() + 1, m.text.matches("[[object]]").count(), "{name}");
            let read = scene(&m.text);
            for path in has {
                assert!(read.iter().any(|o| o.path.text() == *path), "{name}: {path}\n{}", m.text);
            }
        }
    }
}
#[test]
fn both_changes_to_one_object_are_kept() {
    let base = "[env]\nfog = 0.1\n\n# the red one\n[[object]]\nname = \"car\"\nmodel = \"car\"\npos = [1, 0, 0]\n";
    let ours = base.replace("[1, 0, 0]", "[2, 0, 0]");
    let theirs = base.replace("model = \"car\"", "model = \"van\"").replace("0.1", "0.2");
    let m = merged(base, &ours, &theirs);
    let expected = "[env]\nfog = 0.2\n\n# the red one\n[[object]]\nname = \"car\"\nmodel = \"van\"\npos = [2, 0, 0]\n";
    assert_eq!(m, Merged { text: expected.into(), conflicts: vec![] });
    let windows = |t: &str| t.replace('\n', "\r\n");
    assert_eq!(merged(&windows(base), &windows(&ours), &windows(&theirs)).text, windows(expected));
    assert_eq!(merged(base, &format!("\u{feff}{ours}"), &theirs).text, format!("\u{feff}{expected}"));
}
#[test]
fn a_conflict_shows_whole_objects() {
    let base = "[[object]]\nname = \"car\"\npos = [1, 0, 0]\n\n[[object]]\nname = \"van\"\npos = [5, 0, 0]\n";
    let m = merged(base, &base.replace("[1,", "[2,"), &base.replace("[1,", "[3,"));
    assert_eq!(m.conflicts, ["car: both sides changed pos"]);
    let expected = "<<<<<<< ours\n[[object]]\nname = \"car\"\npos = [2, 0, 0]\n=======\n[[object]]\nname = \"car\"\n\
                    pos = [3, 0, 0]\n>>>>>>> theirs\n\n[[object]]\nname = \"van\"\npos = [5, 0, 0]\n";
    assert_eq!(m.text, expected);
}
#[test]
fn what_looks_different_is_not_a_new_name() {
    let base = "[[object]]\nname = \"van\"\nmodel = \"van\"\npos = [5, 0, 0]\n";
    let ours = "[[object]]\nname = \"tree\"\nmodel = \"tree\"\npos = [9, 0, 0]\n";
    let m = merged(base, ours, &base.replace("[5,", "[6,"));
    assert_eq!(m.conflicts, ["van: deleted on one side and changed on the other"]);
    assert!(m.text.contains("name = \"tree\"\nmodel = \"tree\"\npos = [9, 0, 0]"), "{}", m.text);
}
#[test]
fn the_same_name_twice_is_a_conflict() {
    let base = "[[object]]\nname = \"car\"\nmodel = \"car\"\n";
    let with = |model: &str| format!("{base}\n[[object]]\nname = \"flag\"\nmodel = \"{model}\"\n");
    assert_eq!(merged(base, &with("red"), &with("red")).text, with("red"));
    let m = merged(base, &with("red"), &with("blue"));
    assert_eq!(m.conflicts, ["flag: both sides added it, but not the same"]);
    let renamed = base.replace("\"car\"\nm", "\"flag\"\nm");
    assert_eq!(merged(base, &renamed, &with("blue")).conflicts, ["flag: the name exists twice"]);
}
