use super::*;

const GERMAN: &str = "local n = 0\nreturn function()\n    if n == 0 then language:set(\"de\") end\n    n += 1\n    \
    if n > 2 and tr(\"hello\") ~= \"Hallo\" then fail(`step {n}: {language.now} {tr(\"hello\")}`) end\n    \
    if n > 20000 then pass(language.now) end\n    return {}\nend\n";
const OTHER: &str = "local n = 0\nreturn function()\n    n += 1\n    \
    if n % 20 == 0 then settings:set(\"picture.gamma\", if n % 40 == 0 then 1.1 else 1) end\n    \
    if tr(\"hello\") ~= \"Hello\" then fail(`step {n}: {language.now} {tr(\"hello\")}`) end\n    \
    if n > 20000 then pass(language.now) end\n    return {}\nend\n";

#[test]
fn bots_side_by_side_have_a_language_each() {
    let root = Workspace::flat(std::env::temp_dir().join(format!("skald_bots_language_{}", std::process::id())));
    let german = format!("-- time: 1000\n{GERMAN}");
    let other = format!("-- time: 1000\n{OTHER}");
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\nlanguage = \"en\"\nlanguages = [\"en\", \"de\"]\n"),
        ("materials.toml", ""),
        ("scenes/s.toml", ""),
        ("scripts/s.luau", ""),
        ("texts/en.toml", "hello = \"Hello\"\n"),
        ("texts/de.toml", "hello = \"Hallo\"\n"),
        ("bots/german.luau", &german),
        ("bots/other.luau", &other),
    ];
    for (file, text) in files {
        let to = root.game("t").join(file);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    std::fs::create_dir_all(root.join("cache/cooked")).unwrap();
    std::fs::write(root.join("cache/cooked/font.json"), include_bytes!("../../../../../assets/font.json")).unwrap();
    let all = test(&root, "t", TestOpts { jobs: Some(2), ..Default::default() }, |_| ()).unwrap();
    let told: Vec<_> = all.iter().map(|r| (&r.bot[..], r.ok, r.text.lines().next().unwrap_or_default())).collect();
    assert_eq!(told, [("german", true, "de"), ("other", true, "en")]);
    std::fs::remove_dir_all(&*root).ok();
}
