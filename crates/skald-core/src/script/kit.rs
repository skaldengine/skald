//! Bausteine für alle Arten von Spielen: Bauteile an Dingen, Steuerungen, Ansichten, Phasen, Punkte.
//! Beschrieben in docs/en/building-blocks.md.
macro_rules! kit {
    ($($name:literal)*) => { &[$((concat!("skald/", $name), include_str!(concat!("../../lua/", $name, ".luau")))),*] };
}
#[rustfmt::skip]
pub(super) const KIT: &[(&str, &str)] = kit![
    "carry" "sheet" "ui/gauge" "ui/spoken" "bag/pieces"
    "who" "parts" "parts/door" "parts/switch" "parts/use" "parts/trigger" "parts/pickup" "parts/health" "parts/hurt"
    "parts/checkpoint" "parts/spawn" "parts/mover" "parts/spin" "parts/bounce" "parts/clip" "parts/offer"
    "parts/mind" "ai/acts" "ai/report" "ai/tactics" "ai/team" "ai/keep" "ai/frame" "ai/ranged" "ai/wild" "ai/trade"
    "ai/looks" "ai/blocks" "ai/minds" "ai/boss" "ai/boss/check" "ai/boss/tell" "ai/boss/react"
    "ai/companion" "ai/companion/arms" "ai/companion/orders" "ai/companion/down" "ai/village" "ai/law"
    "ai/law/report" "ai/spots/clock" "ai/spots/plan" "ai/spots/body" "ai/spots/doors" "ai/memory" "ai/memory/deeds"
    "ai/memory/talk" "ai/memory/watch" "ai/memory/words" "ai/remote"
    "health" "spawn" "move" "move/feel" "view" "view/base" "view/first" "view/third" "view/top" "view/side"
    "view/over" "view/orbit" "player" "players" "panes" "phase" "score" "pointer" "grid" "deck" "hand" "beat" "board"
    "board/keys" "whose" "act" "goods" "ui/pieces" "ui/screen" "bag/page" "bag/chest" "craft" "craft/page" "shop"
    "shop/page" "skills/page" "level" "status" "map" "map/mini" "map/page" "hints" "feats" "feats/page" "save/page"
    "quick" "words/ai" "words/rpg" "words/story" "words/weapons"
];
