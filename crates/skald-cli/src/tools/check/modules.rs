//! Klänge, die ein Baustein der Engine von sich aus spielt, etwa `hieb` in `skald/combat`.
use super::sounds::Sounds;
use skald_core::{assets::Assets, audio::book::Book, files, files::Workspace, script::STD};

/// Ein Hinweis je Klang, den ein eingebundener Baustein sucht und den das Spiel nicht hat
pub fn hints(a: &Assets, sounds: &Sounds) -> Vec<String> {
    let lua = files::walk(&a.game).into_iter().filter(|p| Workspace::is_source(&a.game, p));
    let own: String = lua
        .filter(|p| p.extension().is_some_and(|x| x == "luau"))
        .filter_map(|p| files::read_to_string(p).ok())
        .collect();
    let book = Book::load(a).ok();
    let known = |n: &str| book.as_ref().is_some_and(|b| b.sound.get(n).is_some());
    let std = STD;
    let used = std.iter().filter(|(m, _)| own.contains(&format!("\"{m}\"")) || own.contains(&format!("'{m}'")));
    used.flat_map(|(m, text)| played(text).into_iter().map(move |n| (m, n)))
        .filter(|(_, n)| sounds.lacks(n) && !known(n))
        .map(|(m, n)| {
            format!(
                "Hint: {m} plays the sound '{n}' where a script names no other, and there is none. \
                 Put {n}.wav into sounds/, or several versions as {n}_1.wav, {n}_2.wav"
            )
        })
        .collect()
}
/// Feste Namen in `audio:play(…)`, auch hinter `or`
fn played(text: &str) -> Vec<&str> {
    text.split("audio:play(")
        .skip(1)
        .filter_map(|s| s.split([',', ')', '\n']).next()?.split('"').nth(1))
        .filter(|n| !n.is_empty() && !n.ends_with(':'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_sounds_a_module_plays_by_itself() {
        let t = "audio:play(f.act.swing or \"hieb\", { pos = p })\naudio:play(k.name, { vol = 1, bus = \"ui\" })";
        assert_eq!(played(t), ["hieb"]);
        let combat = STD.iter().find(|m| m.0 == "skald/combat").unwrap().1;
        assert!(played(combat).contains(&"hieb"));
    }
}
