use super::{
    super::{OwnShader, Shelf},
    LAND, Own, Part, asks_road, game,
};
use anyhow::Result;

const PAINTS: &str = "OWN_PAINTS";
pub(crate) const STEPS: [&str; 3] = ["resolve_own", "resolve_own_large", "resolve_own_bare"];
pub(crate) const LAND_STEPS: [&str; 4] =
    ["resolve_land_own", "resolve_land_own_stuck", "resolve_land_own_snow", "resolve_land_own_snow_stuck"];

pub(crate) fn blows(own: &Own, file: &str) -> bool {
    own.made.get(file).is_some_and(|t| t.contains(&format!("#define {PAINTS}\n")))
}
pub(super) fn head(shelf: &Shelf, part: Part, road: bool) -> String {
    let stick = shelf.shaders.iter().any(|s| s.does.decal);
    let any = |f: fn(&OwnShader) -> bool| shelf.of(part).any(|(_, s)| s.is_worn() && f(s) && part.pierces(s));
    let (moves, paints) = (any(|s| s.does.moves), any(|s| s.on.paints));
    let road = road && part == Part::Things;
    let words = [(stick, "OWN_DECALS"), (moves, "OWN_MOVES"), (road, "OWN_ROAD"), (paints, PAINTS)];
    words.into_iter().filter(|w| w.0).map(|w| format!("#define {}\n", w.1)).collect()
}
pub(super) fn resolve() -> String {
    let one = |(name, (on, bare))| {
        format!(
            "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid {name}(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {{\n    \
             RICH = {on};\n    STUCK = {on};\n    BARE = {bare};\n    own_pixel(g, t);\n}}\n"
        )
    };
    STEPS.into_iter().zip([(false, false), (true, false), (false, true)]).map(one).collect()
}
pub(super) fn land() -> String {
    let one = |(name, (stuck, snowy))| {
        format!(
            "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid {name}(uint3 id: SV_DispatchThreadID) {{\n    STUCK = \
             {stuck};\n    SNOWY = {snowy};\n    land_pixel(id);\n}}\n"
        )
    };
    LAND_STEPS.into_iter().zip([(false, false), (true, false), (false, true), (true, true)]).map(one).collect()
}
pub(in super::super) fn few_grounds(shelf: &Shelf, file: &str, own: &mut Own) -> Result<()> {
    let (text, name) = (game(shelf, Part::Land)?, file.replace("own_land", "own_game_land"));
    let head = head(shelf, Part::Land, false);
    let step = format!("{head}#define OWN\n#include \"{LAND}\"\n#include \"{name}\"\n{}", land());
    own.made.extend([(name, text), (file.into(), step)]);
    Ok(())
}
pub(in super::super) fn few(shelf: &Shelf, file: &str, own: &mut Own) -> Result<()> {
    let (text, name) = (game(shelf, Part::Things)?, file.replace("own_resolve", "own_game_things"));
    let head = head(shelf, Part::Things, asks_road(&text));
    let step = format!("{head}#define OWN\n#include \"geometry.slang\"\n#include \"{name}\"\n{}", resolve());
    own.made.extend([(name, text), (file.into(), step)]);
    Ok(())
}
