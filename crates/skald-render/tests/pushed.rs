use std::{collections::BTreeSet, path::Path};

fn pushed(text: &str) -> Vec<&str> {
    let after = |part: &'static str| text.split(part).skip(1).filter_map(|t| t.split(';').next());
    let names = after("push_constant]]").filter_map(|t| t.split_whitespace().last());
    names.filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_')).collect()
}
fn questions<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let asks = |l: &str| {
        l.match_indices(&format!("{name}.")).any(|(at, start)| {
            let (before, rest) = (&l[..at], &l[at + start.len()..]);
            let after = rest.trim_start_matches(|c| word(c) || c == '.').trim_start();
            let compared = ["== nullptr", "!= nullptr"].iter().any(|q| after.starts_with(q));
            !before.ends_with(|c| word(c) || c == '.') && (compared || before.ends_with("given("))
        })
    };
    text.lines().filter(|l| asks(l)).map(str::trim).collect()
}

#[test]
fn no_shader_asks_whether_a_pushed_address_is_empty() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders");
    let files = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path());
    let files = files.filter(|f| f.extension().is_some_and(|e| e == "slang"));
    let all: Vec<_> = files.map(|f| (f.clone(), std::fs::read_to_string(f).unwrap())).collect();
    let names: BTreeSet<_> = all.iter().flat_map(|(_, text)| pushed(text)).collect();
    assert!(["pc", "sk"].iter().all(|n| names.contains(n)), "the names of the push constants are not found: {names:?}");
    let mut wrong = vec![];
    for (file, text) in &all {
        let file = file.file_name().unwrap().to_string_lossy();
        let found = names.iter().flat_map(|n| questions(text, n));
        wrong.extend(found.map(|l| format!("{file}: {l}")));
    }
    assert!(wrong.is_empty(), "a pushed address is never 0, ask for something in it:\n{}", wrong.join("\n"));
}
#[test]
fn the_wrong_question_is_found_and_the_right_one_is_not() {
    let text = "[[vk::push_constant]] SkinPush sk;\nif (sk.face != nullptr) a();\nif (sk.face->slot != nullptr) b();\n\
                if (task.face == nullptr) c();\nif (given(sk.fur)) d();\nx = sk.a.b == nullptr ? 1 : 2;";
    assert_eq!(pushed(text), ["sk"]);
    let found = questions(text, "sk");
    assert_eq!(found, ["if (sk.face != nullptr) a();", "if (given(sk.fur)) d();", "x = sk.a.b == nullptr ? 1 : 2;"]);
}
#[test]
fn the_width_of_an_edge_comes_from_the_size_of_a_pixel() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders");
    let text = |n: &str| std::fs::read_to_string(folder.join(n)).unwrap();
    for name in ["ui.slang", "ui_shapes.slang"] {
        let wrong = text(name).contains("fwidth(d");
        assert!(
            !wrong,
            "{name}: fwidth of a distance is 0 on both sides of a thin stroke, and it vanishes: use pixel()"
        );
    }
    assert_eq!([text("ui.slang"), text("ui_shapes.slang")].map(|t| t.matches("letter_edge(i,").count()), [1, 1]);
}
