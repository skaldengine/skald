//! Klänge, die ein Baustein der Engine von sich aus spielt, etwa `hieb` in `skald/combat`.
use super::sounds::Sounds;
use skald_core::{assets::Assets, audio::book::Book, files, files::Workspace, script::all_std};
use std::collections::BTreeMap;

/// Ein Hinweis je Klang, den ein eingebundener Baustein sucht und den das Spiel nicht hat
pub fn hints(a: &Assets, sounds: &Sounds) -> Vec<String> {
    let lua = files::walk(&a.game).into_iter().filter(|p| Workspace::is_source(&a.game, p));
    let own: String = lua
        .filter(|p| p.extension().is_some_and(|x| x == "luau"))
        .filter_map(|p| files::read_to_string(p).ok())
        .collect();
    let book = Book::load(a).ok();
    let known = |n: &str| book.as_ref().is_some_and(|b| b.sound.get(n).is_some());
    let used = used(&own);
    // Ohne Waffen in `weapons/` knallt nichts, auch wenn ein anderer Baustein die Schützen mitbringt
    let armed = files::walk(&a.game.join("weapons")).iter().any(|p| p.extension().is_some_and(|x| x == "toml"));
    used.iter()
        .filter(|(m, _)| armed || !m.starts_with("skald/shooter/"))
        .flat_map(|(m, text)| played(text).into_iter().map(move |n| (m, n)))
        .filter(|(_, n)| sounds.lacks(n) && !known(n))
        .map(|(m, n)| {
            format!(
                "Hint: {m} plays the sound '{n}' where a script names no other, and there is none. \
                 Put {n}.wav into sounds/, or several versions as {n}_1.wav, {n}_2.wav"
            )
        })
        .collect()
}
/// Bausteine, die in diesem Text stehen, und alle, die sie selbst einbinden
fn used(own: &str) -> BTreeMap<&'static str, &'static str> {
    // In Kommentaren steht oft, zu welchem anderen Baustein etwas passt
    let code = |t: &str| t.lines().filter_map(|l| l.split("--").next()).collect::<Vec<_>>().join("\n");
    let names = |t: &str, m: &str| ["\"", "\"@", "'", "'@"].iter().any(|q| t.contains(&format!("{q}{m}{}", &q[..1])));
    let (mut all, mut open) = (BTreeMap::new(), vec![code(own)]);
    while let Some(t) = open.pop() {
        for (m, text) in all_std().filter(|(m, _)| names(&t, m)) {
            // Das Menü bindet über das Tagebuch einer Geschichte fast alles ein, spielt davon aber nichts
            if all.insert(*m, *text).is_none() && !m.starts_with("skald/menu") {
                open.push(code(text));
            }
        }
    }
    all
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
        let combat = all_std().find(|m| m.0 == "skald/combat").unwrap().1;
        assert!(played(combat).contains(&"hieb"));
    }
    #[test]
    fn follows_what_a_module_brings_along() {
        assert!(used("local s = require(\"skald/shooter\")").contains_key("skald/shooter/impact"));
        assert!(used("local s = require('@skald/shooter')").contains_key("skald/shooter/impact"));
        assert!(used("print('nothing')").is_empty());
        assert!(!used("local m = require(\"skald/menu\")").contains_key("skald/combat"));
        assert!(used("-- goes with \"skald/shooter\"").is_empty());
    }
}
