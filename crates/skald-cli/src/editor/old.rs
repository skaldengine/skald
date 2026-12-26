use crate::tools::upgrade::hint;
use anyhow::Result;
use skald_core::files::Workspace;
use skald_editor::{Editor, question::Question, toast::Tone};

pub(super) fn told<T>(
    root: &Workspace,
    game: &str,
    made: Result<T>,
    editor: impl FnOnce(&mut T) -> &mut Editor,
) -> Result<T> {
    let hint = hint(root, game).map(|h| sentence(&h));
    let mut made = match (made, &hint) {
        (Err(e), Some(why)) => return Err(e.context(why.clone())),
        (made, _) => made?,
    };
    let Some(text) = hint else { return Ok(made) };
    let ed = editor(&mut made);
    if ed.question.is_none() && skald_upgrade::unfinished(&root.game(game)) {
        let title = "This game is half upgraded".into();
        ed.question = Some(Question { title, text, answers: vec![("Understood", |_| {})] });
    } else {
        ed.toasts.add(Tone::Bad, text);
    }
    Ok(made)
}

fn sentence(hint: &str) -> String {
    let text = hint.trim_start_matches("Hint: ");
    let first = text.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    first + text.get(1..).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn a_half_upgraded_game_says_so_when_it_is_opened() {
        let dir = std::env::temp_dir().join(format!("skald-editor-half-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join(".upgrade")).unwrap();
        std::fs::write(dir.join("game.toml"), "title = \"T\"\nstart = \"start\"\n").unwrap();
        let (root, game) = Workspace::of(&dir, &dir);
        let open = || told(&root, &game, Ok(Editor::new(root.clone(), &game)), |ed| ed).unwrap();
        assert!(open().question.is_none());
        std::fs::write(dir.join(".upgrade/journal.json"), "{}").unwrap();
        let text = open().question.unwrap().text;
        assert!(text.contains("skald upgrade --undo"), "{text}");
        let broken: Result<Editor> = Err(anyhow!("no scene"));
        let told = format!("{:#}", told(&root, &game, broken, |ed| ed).err().unwrap());
        assert!(told.contains("skald upgrade --undo") && told.ends_with("no scene"), "{told}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
