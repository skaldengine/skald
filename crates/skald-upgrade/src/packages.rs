use crate::{Files, Look};
use std::collections::BTreeMap;

const TABLES: [&str; 3] = ["[[entity]]", "[[prefab]]", "[[light]]"];

pub fn packages(files: &Files) -> Vec<Look> {
    let mut old: BTreeMap<&str, Look> = BTreeMap::new();
    for (file, bytes) in files {
        let Some((name, inside)) = file.strip_prefix("packages/").and_then(|f| f.split_once('/')) else {
            continue;
        };
        let text = String::from_utf8_lossy(bytes);
        let line = if file.ends_with(".toml") {
            line(&text, &TABLES)
        } else if !file.ends_with(".luau") {
            None
        } else if inside.starts_with("scripts/parts/") {
            Some(1)
        } else {
            line(&text, &["skald/parts"])
        };
        let Some(line) = line else { continue };
        old.entry(name).or_insert_with(|| {
            let why = format!(
                "the package {name} still has the old form and is left as it is. It keeps working, \
                 a newer version may have the new form: skald package update {name}"
            );
            Look { file: file.clone(), line, why }
        });
    }
    old.into_values().collect()
}
fn line(text: &str, signs: &[&str]) -> Option<u32> {
    let old = |l: &str| !l.starts_with(['#', '-']) && signs.iter().any(|s| l.contains(s));
    text.lines().position(|l| old(l.trim_start())).map(|nr| nr as u32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_in_the_old_form_is_named_once() {
        let all = [
            ("packages/cars/prefabs/car.toml", "# A car\n[[entity]]\n"),
            ("packages/cars/prefabs/van.toml", "[[entity]]\n"),
            ("packages/doors/scripts/doors.luau", "local M = {}\nlocal parts = require(\"skald/parts\")\n"),
            ("packages/drums/scripts/parts/drum.luau", "return {}\n"),
            ("packages/trees/README.md", "[[entity]]\n"),
            ("packages/trees/prefabs/fir.toml", "# once [[entity]]\n[root]\n"),
            ("scenes/start.toml", "[[entity]]\n"),
        ];
        let files: Files = all.iter().map(|(f, text)| (f.to_string(), text.as_bytes().to_vec())).collect();
        let found = packages(&files);
        let at: Vec<_> = found.iter().map(|l| (l.file.as_str(), l.line)).collect();
        assert_eq!(
            at,
            [
                ("packages/cars/prefabs/car.toml", 2),
                ("packages/doors/scripts/doors.luau", 2),
                ("packages/drums/scripts/parts/drum.luau", 1),
            ]
        );
        assert!(found[0].why.contains("skald package update cars"), "{}", found[0].why);
    }
}
