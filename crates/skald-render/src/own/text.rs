mod check;
mod game;

use super::{
    Does, OwnShader, Shelf,
    parse::asks_road,
    part::{GLASS, PANES, Part, RAYS, VEILS},
    prove::CHECK,
};
use anyhow::Result;
use check::check;
use game::game;
use skald_gpu::Own;

const GAME: &str = Part::All.file();
const LAND: &str = "land.slang";
const CULL: [&str; 9] = [
    "cull_things",
    "cull_nodes",
    "cull_late",
    "cull_clusters",
    "cull_again",
    "cull_blocks",
    "cull_seeds",
    "cull_seeds_late",
    "cull_seeds_again",
];
const DRAW: [&str; 3] = ["ms", "ms_cut", "fs_cut"];

pub(super) fn make(shelf: &Shelf, own: &mut Own) -> Result<()> {
    for part in Part::EVERY {
        own.made.insert(part.file().into(), game(shelf, part)?);
    }
    let any = |f: fn(Does) -> bool| shelf.shaders.iter().any(|s| f(s.does));
    let worn = |f: fn(&OwnShader) -> bool| shelf.shaders.iter().any(|s| s.is_worn() && f(s));
    let stick = any(|d| d.decal);
    let road = asks_road(&own.made[Part::Things.file()]);
    let head = |part: Part| {
        let moves = shelf.of(part).any(|(_, s)| s.is_worn() && s.does.moves && part.pierces(s));
        let words = [(stick, "OWN_DECALS"), (moves, "OWN_MOVES"), (road && part == Part::Things, "OWN_ROAD")];
        words.into_iter().filter(|w| w.0).map(|w| format!("#define {}\n", w.1)).collect::<String>()
    };
    let twin =
        |part: Part, of: &str| format!("{}#define OWN\n#include \"{of}\"\n#include \"{}\"\n", head(part), part.file());
    let (looks, rayed) = (Part::Looks.file(), Part::Rays.file());
    if stick {
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid resolve_stuck(uint3 id: SV_DispatchThreadID) \
                    {\n    RICH = true;\n    pixel(id);\n}\n";
        let (head, file) = (head(Part::Things), Part::Things.file());
        let text = format!("{head}#include \"geometry.slang\"\n#include \"{file}\"\n{step}");
        own.made.insert("own_stuck.slang".into(), text);
    }
    let (solid, wet) = (stick || worn(OwnShader::is_solid), any(|d| d.water));
    let rays = stick || worn(OwnShader::is_seen);
    if solid {
        let of = |f: &str| twin(if f == LAND { Part::Land } else { Part::Things }, f);
        things(own, of, worn(|s| s.does.moves), worn(|s| s.does.moves || s.does.holes));
        if rays {
            for f in RAYS {
                own.made.insert(format!("own_{f}"), twin(Part::Rays, f));
                own.twins.insert(f.into(), format!("own_{f}"));
            }
        }
    }
    if rays || worn(OwnShader::is_veil) {
        own.made.insert(format!("own_{GLASS}"), twin(Part::Glass, GLASS));
        let all = if rays { vec![GLASS.into()] } else { VEILS.map(|e| format!("{GLASS}:{e}")).to_vec() };
        own.twins.extend(all.into_iter().map(|f| (f, format!("own_{GLASS}"))));
        for f in PANES {
            own.made.insert(format!("own_{f}"), twin(Part::Glass, f));
            own.twins.insert(f.into(), format!("own_{f}"));
        }
    }
    if rays || wet {
        let of = if rays {
            twin(Part::Rays, "water.slang")
        } else {
            format!("#include \"water.slang\"\n#include \"{rayed}\"\n")
        };
        own.made.insert("own_water.slang".into(), format!("{}{of}", if wet { "#define OWN_WATER\n" } else { "" }));
        own.twins.insert("water.slang:shade_water".into(), "own_water.slang".into());
    }
    for (on, file, of, entries) in [
        (any(|d| d.particle), "own_effects.slang", "effects.slang", ["fx_vs", "fx_fs"]),
        (any(|d| d.ribbon), "own_particles.slang", "particles.slang", ["ribbons_vs", "ribbons_fs"]),
        (any(|d| d.ui), "own_ui_step.slang", "ui.slang", ["vs", "fs"]),
    ] {
        if on {
            own.made.insert(file.into(), twin(Part::Looks, of));
            for e in entries {
                own.twins.insert(format!("{of}:{e}"), file.into());
            }
        }
    }
    if any(|d| d.cell) {
        let step = "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid own_cells(uint3 id: SV_DispatchThreadID) { \
                    cell_step(id.x); }\n";
        own.made.insert("own_cells.slang".into(), twin(Part::Looks, "own_cells_step.slang") + step);
    }
    if any(|d| d.speck) {
        let look = if any(|d| d.particle) { "#define OWN_SPECK_LOOK\n" } else { "" };
        let draw = "[shader(\"vertex\")]\nShown speck_vs(uint n: SV_VertexID) { return speck_corner(n); }\n\
                    [shader(\"fragment\")]\nOver speck_fs(Shown v) { return speck_pixel(v); }\n";
        own.made
            .insert("own_specks.slang".into(), format!("{look}{}{draw}", twin(Part::Looks, "own_specks_step.slang")));
    }
    if any(|d| d.screen || d.draw) {
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid own_screens(uint3 id: SV_DispatchThreadID) { \
                    screen_step(id.xy); }\n";
        own.made.insert("own_screens.slang".into(), twin(Part::Looks, "own_screen_step.slang") + step);
    }
    if any(|d| d.light) {
        let of = "#define OWN_LIGHT\n#include \"composite.slang\"\n";
        own.made.insert("own_composite.slang".into(), format!("{of}#include \"{looks}\"\n"));
    }
    own.made.insert(CHECK.into(), check(any));
    Ok(())
}
fn things(own: &mut Own, twin: impl Fn(&str) -> String, moves: bool, cut: bool) {
    let resolve = [("resolve_own", false), ("resolve_own_large", true)].map(|(name, on)| {
        format!(
            "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid {name}(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {{\n    \
             RICH = {on};\n    STUCK = {on};\n    own_pixel(g, t);\n}}\n"
        )
    });
    own.made.insert("own_resolve.slang".into(), twin("geometry.slang") + &resolve.concat());
    let land = [("resolve_land_own", false), ("resolve_land_own_stuck", true)].map(|(name, on)| {
        format!(
            "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid {name}(uint3 id: SV_DispatchThreadID) {{\n    STUCK = \
             {on};\n    land_pixel(id);\n}}\n"
        )
    });
    own.made.insert("own_land.slang".into(), twin(LAND) + &land.concat());
    if cut {
        own.made.insert("own_draw.slang".into(), twin("geometry.slang"));
        for e in DRAW {
            own.twins.insert(format!("geometry.slang:{e}"), "own_draw.slang".into());
        }
    }
    if moves {
        for e in CULL {
            own.twins.insert(format!("geometry.slang:{e}"), "own_cull.slang".into());
        }
        let bend = "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid own_bend(uint3 g: SV_GroupID, uint t: \
                    SV_GroupIndex) { bend(g, t); }\n";
        own.made.insert("own_bent.slang".into(), twin("own_bend.slang") + bend);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::ShaderFile, *};
    fn own(all: [&str; 2]) -> Own {
        let file = |(text, name): (&str, &str)| {
            let label = format!("shaders/{name}.slang");
            (ShaderFile { name: name.into(), path: name.into(), label, text: None, on: crate::On::ANY }, text.into())
        };
        Shelf::read(all.into_iter().zip(["moss", "rust"]).map(file).collect()).own().unwrap()
    }
    #[test]
    fn rays_stay_free_of_shaders_that_keep_out_of_them() {
        const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}";
        const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
        let (all, one) = (own([PLAIN; 2]), own([PLAIN, SEEN]));
        for f in RAYS {
            assert!(!all.twins.contains_key(f) && one.twins.contains_key(f), "{f}");
        }
        assert!(!all.twins.contains_key("water.slang:shade_water"));
        assert!(all.made.values().any(|t| t.contains("resolve_own_large")));
        let (game, rays) = (&one.made[GAME], &one.made[Part::Rays.file()]);
        assert!(game.contains("bool own_plain(uint nr) {\n    return nr > 1;\n}"));
        assert!(game.contains("s_moss::surface") && !rays.contains("s_moss") && rays.contains("s_rust::surface"));
        assert!(!game.contains("#pragma rays"));
    }
    fn worn(all: &[(&str, &str, crate::On)]) -> Own {
        let file = |(name, text, on): &(&str, &str, crate::On)| {
            let (name, label) = (name.to_string(), format!("shaders/{name}.slang"));
            (ShaderFile { path: name.clone().into(), name, label, text: None, on: *on }, text.to_string())
        };
        Shelf::read(all.iter().map(file).collect()).own().unwrap()
    }
    fn changed(a: &Own, b: &Own) -> Vec<String> {
        let all = Part::EVERY.map(|p| p.file().to_string()).into_iter().chain(b.made.keys().cloned());
        let all: std::collections::BTreeSet<_> = all.filter(|f| a.made.get(f) != b.made.get(f)).collect();
        all.into_iter().collect()
    }
    #[test]
    fn a_change_reaches_only_the_programs_that_know_the_shader() {
        const NONE: crate::On = crate::On::NONE;
        const SOIL: crate::On = crate::On { terrain: true, ..NONE };
        const THING: crate::On = crate::On { things: true, ..NONE };
        const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
        const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}";
        const RED: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color.r = 1; }";
        const PART: &str = "float4 particle(Particle p, Values v) { return p.color; }";
        let base = [("rust", SEEN, THING), ("ember", PART, NONE)];
        let with = |more: (&'static str, &'static str, crate::On)| worn(&[&base[..], &[more]].concat());
        let before = worn(&base);
        assert_eq!(changed(&before, &with(("asphalt", PLAIN, NONE))), ["own_game.slang"], "nobody wears it yet");
        assert_eq!(changed(&before, &with(("asphalt", SEEN, NONE))), ["own_game.slang"]);
        let road = with(("asphalt", PLAIN, SOIL));
        let game = |part: Part| part.file().to_string();
        assert_eq!(changed(&road, &with(("asphalt", RED, SOIL))), [game(Part::All), game(Part::Things)]);
        assert_eq!(changed(&road, &with(("asphalt", PLAIN, THING))), [game(Part::All), game(Part::Things)]);
        let seen = with(("asphalt", SEEN, SOIL));
        assert_eq!(changed(&seen, &with(("asphalt", SEEN, THING))), [game(Part::All), game(Part::Things)]);
        assert!(changed(&road, &seen).contains(&game(Part::Rays)));
    }
    #[test]
    fn numbers_with_gaps_are_asked_one_after_the_other() {
        let on = |terrain| crate::On { terrain, things: true, ..crate::On::NONE };
        const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
        let own = worn(&[("a", SEEN, on(true)), ("b", SEEN, on(false)), ("c", SEEN, on(true))]);
        let game = &own.made[GAME];
        let of = |name: &str| game.split(&format!("void own_{name}_of(")).nth(1).unwrap().split("\n}").next().unwrap();
        assert!(of("thing").contains("switch") && of("surface").contains("case 3:"));
        assert!(!of("ground").contains("switch") && of("ground").contains("if (nr == 3) own::s_c::surface"));
    }
    #[test]
    fn only_a_shader_that_asks_for_marks_reads_them() {
        const PLAIN: &str = "void surface(inout Surface s, Point p, Values v) { s.rough = 1; } // p.rubber";
        const ROAD: &str = "void surface(inout Surface s, Point p, Values v) { s.color *= 1 - p.rubber; }";
        let reads = |all| own(all).made["own_resolve.slang"].contains("#define OWN_ROAD");
        assert!(!reads([PLAIN; 2]) && reads([PLAIN, ROAD]));
        assert!(!own([PLAIN, ROAD]).made["own_rt.slang"].contains("OWN_ROAD"), "rays know neither marks nor dry line");
        let on = |things| crate::On { things, ..crate::On::NONE };
        let of = |things| worn(&[("rust", PLAIN, on(true)), ("asphalt", ROAD, on(things))]);
        assert_eq!(changed(&worn(&[("rust", PLAIN, on(true))]), &of(false)), [GAME], "nobody wears it yet");
        assert!(changed(&of(false), &of(true)).contains(&"own_resolve.slang".to_string()));
    }
    #[test]
    fn the_step_of_a_land_knows_only_what_its_grounds_wear() {
        let on = |land, terrain, things| crate::On { land, terrain, things, veils: false };
        let all = [
            ("wall", on(false, false, true)),
            ("meadow", on(true, false, false)),
            ("gravel", on(true, false, true)),
            ("sand", on(false, true, false)),
            ("moss", on(true, true, true)),
        ];
        let file = |(name, on): (&str, crate::On)| {
            let text = "void surface(inout Surface s, Point p, Values v) {}";
            let f = ShaderFile { name: name.into(), path: name.into(), label: name.into(), text: None, on };
            (f, text.into())
        };
        let own = Shelf::read(all.into_iter().map(file).collect()).own().unwrap();
        let game = &own.made[GAME];
        let known = |of: &str| -> Vec<&str> {
            let text = game.split(&format!("void own_{of}_of(")).nth(1).unwrap().split("\n}").next().unwrap();
            let names = text.split("own::s_").skip(1).step_by(2);
            names.map(|t| t.split("::").next().unwrap()).collect()
        };
        assert_eq!(known("surface"), ["gravel", "meadow", "moss", "sand", "wall"]);
        assert_eq!(known("land"), ["gravel", "meadow", "moss"]);
        assert_eq!(known("ground"), ["moss", "sand"]);
        assert_eq!(known("thing"), ["gravel", "moss", "wall"]);
        assert!(own.made["own_land.slang"].contains("resolve_land_own_stuck"));
    }
    #[test]
    fn one_more_number_on_a_thing_leaves_the_step_of_a_land_alone() {
        const MEADOW: &str = "struct Values { float3 tint = float3(1); float wet; }\n\
                              void surface(inout Surface s, Point p, Values v) { s.color = v.tint * v.wet; }";
        let on = |land| crate::On { land, things: !land, ..crate::On::NONE };
        let lamp = |head: &str, n: usize| -> String {
            let all: String = (0..n).map(|k| format!("    float n{k} = {k};\n")).collect();
            format!(
                "{head}struct Values {{\n{all}}}\nvoid surface(inout Surface s, Point p, Values v) {{ s.glow = v.n{}; \
                 }}\nfloat3 move(Point p, Values v) {{ return v.n0; }}\n",
                n - 1
            )
        };
        for head in ["", "#pragma rays plain\n"] {
            let with = |n: usize| worn(&[("meadow", MEADOW, on(true)), ("lamp", lamp(head, n).as_str(), on(false))]);
            let before = with(12);
            for n in [13, 16, 17] {
                let now = with(n);
                let changed = changed(&before, &now);
                assert!(changed.contains(&Part::Things.file().into()), "{n}: {changed:?}");
                assert!(changed.iter().all(|f| !f.contains("land")), "{n}: {changed:?}");
                let rows = |space: &str| {
                    let text = now.made[GAME].split(&format!("namespace {space} ")).nth(1).unwrap();
                    text.split("} }\n").next().unwrap().matches("r = f->own[at + ").count()
                };
                assert_eq!((rows("s_lamp"), rows("s_meadow")), (n, 2), "one row for each value");
            }
            let land = &before.made[Part::Land.file()];
            assert!(land.contains("s_meadow::surface") && !land.contains("s_lamp"));
            assert!(before.made["own_land.slang"].contains(Part::Land.file()));
            assert!(!before.made["own_land.slang"].contains("OWN_MOVES"));
        }
    }
    #[test]
    fn a_piece_of_the_interface_has_a_step_of_its_own() {
        const SEAL: &str = "float4 ui(Ui u, Values v) { return u.color; }\nfloat4 ui(int a);\n";
        let o = own([SEAL, "float half(float a) { return a / 2; }"]);
        assert_eq!(o.twins.keys().collect::<Vec<_>>(), ["ui.slang:fs", "ui.slang:vs"]);
        assert!(o.made["own_game.slang"].contains("case 1: return own::s_moss::ui"));
        assert!(o.made["own_check.slang"].contains("own_shown"));
    }
}
