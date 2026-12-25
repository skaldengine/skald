use super::Errors;
use skald_core::assets::Assets;
use skald_screen::{Use, What, read};
use std::collections::BTreeSet;

pub fn files(a: &Assets) -> BTreeSet<String> {
    let all = a.list("screens", "toml").into_iter().map(|n| format!("screens/{n}.toml"));
    all.chain(a.below("screens", "toml")).collect()
}
pub fn screens(a: &Assets, err: &mut Errors) {
    for file in files(a) {
        let text = match a.text(&file) {
            Ok(t) => t,
            Err(e) => {
                err.insert(format!("{file}: {e:#}"));
                continue;
            }
        };
        match read(&file, &text) {
            Ok(s) => {
                err.extend(s.uses().iter().filter_map(|u| Some(format!("{file}, line {}: {}", u.line, missing(a, u)?))))
            }
            Err(e) => err.extend(e.0.iter().map(ToString::to_string)),
        }
    }
}
fn missing(a: &Assets, u: &Use) -> Option<String> {
    fn names<'a, T>(all: &'a std::collections::BTreeMap<String, T>, more: &[&'a str]) -> Vec<&'a str> {
        all.keys().map(String::as_str).chain(more.iter().copied()).collect()
    }
    let d = &a.kit.desc;
    let (text, have) = match u.what {
        What::Value | What::Function => return None,
        What::Style => ("ui.toml has no style", names(&d.style, &["body"])),
        What::Font => ("ui.toml has no font", names(&d.font, &["text"])),
        What::Icon => ("ui.toml has no icon", names(&d.icon, &[])),
        What::Color => ("ui.toml has no color", names(&d.color, &[])),
        What::Box => ("ui.toml has no box", names(&d.boxes, &["button"])),
        What::Picture => ("ui/ has no picture", names(&a.kit.pictures, &[])),
        What::Action => ("there is no action", a.desk.settings.actions.names()),
    };
    if u.name.is_empty() || have.contains(&u.name.as_str()) {
        return None;
    }
    let all = BTreeSet::from_iter(have).into_iter().collect::<Vec<_>>().join(", ");
    let all = if all.is_empty() { all } else { format!(". Available: {all}") };
    Some(format!("{text} '{}'{all}", u.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::text::sources;
    use skald_core::files::Workspace;

    const GOOD: &str = "[[block]]\nname = \"box\"\nkind = \"panel\"\n\n[[block]]\nname = \"box/title\"\nkind = \"text\"\n\
                        text = \"The stall\"\nstyle = \"heading\"\ncolor = \"accent 0.5\"\n\n[[block]]\n\
                        name = \"box/go\"\nkind = \"button\"\ntext = \"Go\"\nkey = \"menu.go\"\non = \"close\"\n";
    const NAMES: &str = "[[block]]\nname = \"box\"\nkind = \"panel\"\nback = \"wood\"\n\n[[block]]\n\
                         name = \"box/a\"\nkind = \"text\"\ntext = \"A\"\nstyle = \"headline\"\ncolor = \"pink\"\n\n\
                         [[block]]\nname = \"box/b\"\nkind = \"hint\"\naction = \"fly_away\"\ntext = \"Fly\"\n";

    #[test]
    fn screens_are_checked_and_their_texts_exported() {
        let root = Workspace::flat(std::env::temp_dir().join(format!("skald_check_screens_{}", std::process::id())));
        let game = root.game("t");
        let font = root.join("cache/cooked");
        std::fs::create_dir_all(&font).unwrap();
        std::fs::write(font.join("font.json"), include_bytes!("../../../../../assets/font.json")).unwrap();
        std::fs::create_dir_all(game.join("screens/town")).unwrap();
        std::fs::create_dir_all(game.join("scenes")).unwrap();
        let write = |f: &str, t: &str| std::fs::write(game.join(f), t).unwrap();
        write("game.toml", "title = \"t\"\nstart = \"s\"\nlanguages = [\"en\", \"de\"]\n");
        write("materials.toml", "");
        write("scenes/s.toml", "");
        write("screens/town/stall.toml", GOOD);
        let checked = || {
            let mut err = Errors::new();
            screens(&Assets::open(&root, "t").unwrap(), &mut err);
            err.into_iter().collect::<Vec<_>>()
        };
        assert_eq!(checked(), [""; 0]);
        let all = sources(&Assets::open(&root, "t").unwrap()).unwrap();
        let text = |k: &str| all.iter().find(|s| s.key == k).map(|s| (&s.note[..], &s.text[..]));
        assert_eq!(text("screen.town.stall.box.title"), Some(("screens/town/stall.toml", "The stall")));
        assert_eq!(text("menu.go"), Some(("screens/town/stall.toml", "Go")));

        write("screens/broken.toml", &GOOD.replace("\"button\"", "\"buton\""));
        write("screens/names.toml", NAMES);
        let bad = checked();
        let parts = [
            "screens/broken.toml, line 14: ",
            "screens/names.toml, line 10: ui.toml has no style 'headline'. Available: b, body, ",
            "screens/names.toml, line 11: ui.toml has no color 'pink'",
            "screens/names.toml, line 16: there is no action 'fly_away'",
            "screens/names.toml, line 4: ui/ has no picture 'wood'",
        ];
        assert_eq!(bad.len(), parts.len(), "{bad:#?}");
        bad.iter().zip(parts).for_each(|(b, p)| assert!(b.starts_with(p), "{b}"));
        std::fs::remove_dir_all(&*root).ok();
    }
}
