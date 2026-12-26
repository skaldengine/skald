use super::{add::told, shop::Shop};
use anyhow::{Result, ensure};
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{NAMES, manifest::skald, valid_name};
use std::fs;

macro_rules! first {
    ($($to:literal = $f:literal),+ $(,)?) => { [$(($to, include_str!(concat!("first/", $f)))),+] };
}
const FILES: [(&str, &str); 8] = first![
    "package.toml" = "package.toml",
    "README.md" = "README.md",
    "materials.toml" = "materials.toml",
    "components/NAME_glow.luau" = "glow.luau",
    "prefabs/post.toml" = "post.toml",
    "scenes/demo.toml" = "demo.toml",
    "scripts/demo.luau" = "demo.luau",
    "bots/demo.luau" = "bot.luau",
];

pub fn new(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let name = args.text("name").unwrap_or_default();
    ensure!(valid_name(name), "'{name}' cannot be a package. {NAMES}");
    let dir = shop.root.join("packages").join(name);
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten", dir.display());
    (shop.say)(&format!("Creating {} …", dir.display()));
    for (to, text) in FILES {
        let file = dir.join(to.replace("NAME", name));
        fs::create_dir_all(file.parent().unwrap_or(&dir))?;
        fs::write(file, filled(text, name))?;
    }
    skald_start::models::write(&dir.join("models"), &["lantern", "plain"])?;
    for m in ["lantern", "plain"] {
        fs::rename(dir.join(format!("models/{m}.skraw")), dir.join(format!("models/{name}_{m}.skraw")))?;
    }
    skald_start::textures::write(&dir.join("textures"), &["cobble", "steel", "stone", "paint"])?;
    let mut answer = Answer::with("created", json!(told(&dir)));
    answer.more.insert("read".into(), json!(told(&dir.join("README.md"))));
    let next = [format!("skald package check {name}"), format!("skald package add {name}")];
    answer.more.insert("next".into(), json!(next));
    Ok(answer)
}
fn filled(text: &str, name: &str) -> String {
    let [a, b, _] = skald().0;
    text.replace("\r\n", "\n").replace("NAME", name).replace("VERSION", &format!("{a}.{b}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_packages::Manifest;

    #[test]
    fn the_first_package_suits_this_skald() {
        let info = Manifest::parse(&filled(FILES[0].1, "lamps")).unwrap();
        assert_eq!((info.name.as_str(), info.format), ("lamps", 2));
        assert!(info.needs["skald"].takes(skald()), "{}", info.needs["skald"]);
    }
}
