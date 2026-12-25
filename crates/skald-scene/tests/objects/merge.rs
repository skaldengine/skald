use crate::{table, text_as_scene};
use std::process::Command;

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
fn merged(nr: usize, sides: [&str; 3]) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("skald_merge_{}_{nr}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let names = ["one", "base", "two"];
    names.iter().zip(sides).for_each(|(name, text)| std::fs::write(dir.join(name), text).unwrap());
    let out = Command::new("git").args(["merge-file", "-p"]).args(names).current_dir(&dir).output().unwrap();
    std::fs::remove_dir_all(&dir).ok();
    let code = out.status.code().unwrap();
    assert!((0..128).contains(&code), "{}", String::from_utf8_lossy(&out.stderr));
    (code == 0, String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"))
}

#[test]
fn plain_git_loses_nothing_silently() {
    let all = table("merge.toml");
    let base = all["base"].as_str().unwrap();
    assert_eq!(text_as_scene(base, None).unwrap().len(), 8);
    for (nr, case) in all["case"].as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let one = match case.get("delete") {
            Some(gone) => without(base, gone.as_str().unwrap()),
            None => changed(base, &case["one"]),
        };
        let (clean, text) = merged(nr, [&one, base, &changed(base, &case["two"])]);
        assert_eq!(clean, case.get("conflict").is_none(), "{name}\n{text}");
        if !clean {
            continue;
        }
        let read = text_as_scene(&text, None);
        if let Some(says) = case.get("says") {
            let fault = read.expect_err(name);
            assert_eq!(fault.text, says.as_str().unwrap(), "{name}");
            continue;
        }
        let read = read.unwrap_or_else(|e| panic!("{name}: {e}"));
        for want in case["has"].as_array().unwrap() {
            assert!(read.iter().any(|o| o.path.text() == want.as_str().unwrap()), "{name}: {want}");
        }
    }
}
