use super::super::{of, title};
use super::*;

const FORM: &str = r#"
[brought_lamps]
title = "Lamps"
page = "lamps"
[brought_lamps.keys]
power = { default = 40, help = "Watts", range = [0, 100] }
mood = { default = "warm", choice = ["warm", "cold"] }
model = { type = "text", need = true }
[brought_lamps.named.part]
on = { default = true }
"#;

#[test]
fn a_folder_of_a_package_gets_its_own_form() {
    let game = std::env::temp_dir().join(format!("skald-editor-folders-{}", std::process::id()));
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("folders.toml"), FORM).unwrap();
    let packs = Packages { game: game.clone(), ..Default::default() };
    learn(&packs);
    let kind = of("brought_lamps/hall.toml");
    assert_eq!((title("brought_lamps/hall.toml").as_str(), kind.page), ("Lamps", "lamps"));
    let table = |key: &str| crate::data::words::table(kind.part(key).unwrap().at);
    let top = table("");
    let word = |key: &str| top.iter().find(|w| w.key == key).unwrap();
    assert_eq!((word("power").default.clone(), word("power").help), (Value::from(40), "Watts (0 to 100)"));
    assert_eq!(word("mood").choice, ["warm", "cold"]);
    assert!(word("model").need && word("model").default.is_null());
    assert_eq!(table("part.left")[0].key, "on");

    learn(&packs);
    assert!(std::ptr::eq(kind, of("brought_lamps/hall.toml")));
    std::fs::write(game.join("folders.toml"), "").unwrap();
    learn(&packs);
    assert_eq!(title("brought_lamps/hall.toml"), "Brought lamps");
    std::fs::remove_dir_all(&game).ok();
}
