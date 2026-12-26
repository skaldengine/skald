use anyhow::{Context, Result};
use skald_upgrade::{FORMAT, objects};
use std::path::Path;

const OLD: [&str; 4] = ["[[entity]]", "[[light]]", "[[prefab]]", "[[vehicle]]"];
const PLACE: [&str; 5] = ["pos", "rot", "scale", "prefab", "at"];

pub fn of_objects(game: &Path) -> bool {
    let text = std::fs::read_to_string(game.join("game.toml")).unwrap_or_default();
    let format = text.parse::<toml::Table>().ok().and_then(|t| t.get("format")?.as_integer());
    format >= Some(FORMAT)
}
pub fn takes_objects(game: &Path, scene: &str) -> bool {
    let more = std::fs::read_dir(game.join("scenes").join(scene)).into_iter().flatten().flatten().map(|e| e.path());
    let mut files = more.filter(|p| p.extension().is_some_and(|e| e == "toml"));
    let old = |p: &Path| is_old(&std::fs::read_to_string(p).unwrap_or_default());
    !old(&game.join("scenes").join(format!("{scene}.toml"))) && !files.any(|p| old(&p))
}
fn is_old(text: &str) -> bool {
    text.lines().any(|l| OLD.iter().any(|o| l.trim_start().starts_with(o)))
}
pub fn scene(file: &str, text: &str) -> Result<String> {
    objects(file, text).with_context(|| format!("{file} cannot be written with objects"))
}
pub fn prefab(name: &str, text: &str) -> Result<String> {
    Ok(rooted(&scene(&format!("prefabs/{name}.toml"), text)?))
}
fn rooted(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let is = |n: usize, word: &str| lines.get(n).is_some_and(|l| l.trim_end() == word);
    let Some(at) = lines.iter().position(|l| l.starts_with('[')).filter(|at| is(*at, "[[object]]")) else {
        return text.into();
    };
    let key = |l: &&str| l.split(['=', '.']).next().unwrap_or_default().trim().to_string();
    let own = lines[at + 1..].iter().take_while(|l| !l.starts_with('['));
    if own.clone().any(|l| PLACE.contains(&key(l).as_str())) {
        return text.into();
    }
    let rest = own.filter(|l| key(l) != "name").copied().collect::<String>();
    let after = lines[at + 1..].iter().skip_while(|l| !l.starts_with('[')).copied().collect::<String>();
    format!("{}[root]\n{rest}{after}", lines[..at].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_thing_of_a_prefab_is_the_prefab_itself() {
        let old = "# box\n[[entity]]\nname = \"box\"\nmodel = \"box\"\nmass = 3\ncollider = { shape = \"box\" }\n\
                   [[entity]]\nname = \"box_solid1\"\npos = [0, 1, 0]\ncollider = { shape = \"box\" }\n";
        let new = prefab("box", old).unwrap();
        let t: toml::Table = new.parse().unwrap();
        assert!(new.starts_with("# box\n[root]\nmodel = \"box\"\n"), "{new}");
        assert_eq!(t["root"]["body"]["mass"].as_integer(), Some(3));
        assert_eq!(t["object"][0]["name"].as_str(), Some("box_solid1"));
        let away = prefab("box", &old.replace("mass = 3", "pos = [0, 1, 0]")).unwrap();
        assert!(!away.contains("[root]") && away.matches("[[object]]").count() == 2, "{away}");
    }
    #[test]
    fn a_scene_takes_objects_unless_something_in_it_is_old() {
        let game = std::env::temp_dir().join(format!("skald-form-{}", std::process::id()));
        std::fs::create_dir_all(game.join("scenes/a")).unwrap();
        let put = |file: &str, text: &str| std::fs::write(game.join(file), text).unwrap();
        assert!(takes_objects(&game, "a") && !of_objects(&game));
        put("scenes/a.toml", "[env]\nfog = 0\n[[water]]\nlevel = 1\n");
        put("scenes/a/more.toml", "[[object]]\nname = \"x\"\n");
        put("game.toml", "format = 2\n");
        assert!(takes_objects(&game, "a") && of_objects(&game));
        put("scenes/a/more.toml", "[[light]]\npos = [0, 1, 0]\n");
        assert!(!takes_objects(&game, "a") && takes_objects(&game, "b"));
        std::fs::remove_dir_all(&game).unwrap();
    }
}
