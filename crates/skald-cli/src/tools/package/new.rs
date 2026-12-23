//! `skald package new`: ein kleines Paket, das schon etwas tut. Lampen, die angehen, wenn jemand kommt.
use anyhow::{Result, ensure};
use skald_core::files::Workspace;
use skald_packages::valid_name;

macro_rules! first {
    ($($to:literal = $f:literal),+ $(,)?) => { [$(($to, include_str!(concat!("first/", $f)))),+] };
}
/// `NAME` steht in den Texten für den Namen des Pakets, auch im Namen der Datei
const FILES: [(&str, &str); 8] = first![
    "package.toml" = "package.toml",
    "README.md" = "README.md",
    "materials.toml" = "materials.toml",
    "parts/NAME_glow.luau" = "glow.luau",
    "prefabs/post.toml" = "post.toml",
    "scenes/demo.toml" = "demo.toml",
    "scripts/demo.luau" = "demo.luau",
    "bots/demo.luau" = "bot.luau",
];

pub fn create(root: &Workspace, name: &str) -> Result<()> {
    ensure!(valid_name(name), "'{name}' cannot be the name of a package. Allowed: a-z, digits and _, but not 'skald'");
    let dir = root.join("packages").join(name);
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten", dir.display());
    println!("Creating {} …", dir.display());
    for (to, text) in FILES {
        let p = dir.join(to.replace("NAME", name));
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, text.replace("\r\n", "\n").replace("NAME", name))?;
    }
    skald_start::models::write(&dir.join("models"), &["lantern", "plain"])?;
    // Eigene Namen, damit sich zwei Pakete nicht in die Quere kommen
    for m in ["lantern", "plain"] {
        std::fs::rename(dir.join(format!("models/{m}.skraw")), dir.join(format!("models/{name}_{m}.skraw")))?;
    }
    skald_start::textures::write(&dir.join("textures"), &["cobble", "steel", "stone", "paint"])?;
    let game = if root.is_single() { "" } else { " --game mygame" };
    println!(
        "Done.\n\
         Next steps:\n\
         \x20 skald package check {name}               check it and let its bot play\n\
         \x20 skald{game} package add {name}   use it in a game\n\
         \x20 packages/{name}/README.md tells the games what is in it"
    );
    Ok(())
}
