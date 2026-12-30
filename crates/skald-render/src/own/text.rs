mod check;
mod game;

use super::{Does, Shelf, parse::asks_road, prove::CHECK};
use anyhow::Result;
use check::check;
use game::game;
use skald_gpu::Own;

const GAME: &str = "own_game.slang";
const RAYS: [&str; 10] = [
    "cache_update.slang",
    "glass.slang",
    "rt.slang",
    "rt_clear.slang",
    "rt_many.slang",
    "rt_many_clear.slang",
    "rt_rays.slang",
    "rt_sparse.slang",
    "rt_sparse_clear.slang",
    "volume_update.slang",
];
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
    own.made.insert(GAME.into(), game(shelf)?);
    let any = |f: fn(Does) -> bool| shelf.shaders.iter().any(|s| f(s.does));
    let stick = any(|d| d.decal);
    let road = shelf.sources.values().any(|(t, _)| asks_road(t));
    let mut head = String::new();
    for (on, word) in [(stick, "OWN_DECALS"), (any(|d| d.moves), "OWN_MOVES"), (road, "OWN_ROAD")] {
        if on {
            head += &format!("#define {word}\n");
        }
    }
    let twin = |of: &str| format!("{head}#define OWN\n#include \"{of}\"\n#include \"{GAME}\"\n");
    if stick {
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid resolve_stuck(uint3 id: SV_DispatchThreadID) \
                    {\n    RICH = true;\n    pixel(id);\n}\n";
        let text = format!("{head}#include \"geometry.slang\"\n#include \"{GAME}\"\n{step}");
        own.made.insert("own_stuck.slang".into(), text);
    }
    let (solid, wet) = (stick || any(|d| d.things()), any(|d| d.water));
    let rays = stick || any(|d| d.things() && !d.plain);
    if solid {
        things(own, twin, any(|d| d.moves), any(|d| d.moves || d.holes));
        if rays {
            for f in RAYS {
                own.made.insert(format!("own_{f}"), twin(f));
                own.twins.insert(f.into(), format!("own_{f}"));
            }
        }
    }
    if rays || wet {
        let of = if rays { twin("water.slang") } else { format!("#include \"water.slang\"\n#include \"{GAME}\"\n") };
        own.made.insert("own_water.slang".into(), format!("{}{of}", if wet { "#define OWN_WATER\n" } else { "" }));
        own.twins.insert("water.slang:shade_water".into(), "own_water.slang".into());
    }
    for (on, file, of, entries) in [
        (any(|d| d.particle), "own_effects.slang", "effects.slang", ["fx_vs", "fx_fs"]),
        (any(|d| d.ribbon), "own_particles.slang", "particles.slang", ["ribbons_vs", "ribbons_fs"]),
        (any(|d| d.ui), "own_ui_step.slang", "ui.slang", ["vs", "fs"]),
    ] {
        if on {
            own.made.insert(file.into(), twin(of));
            for e in entries {
                own.twins.insert(format!("{of}:{e}"), file.into());
            }
        }
    }
    if any(|d| d.cell) {
        let step = "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid own_cells(uint3 id: SV_DispatchThreadID) { \
                    cell_step(id.x); }\n";
        own.made.insert("own_cells.slang".into(), twin("own_cells_step.slang") + step);
    }
    if any(|d| d.speck) {
        let look = if any(|d| d.particle) { "#define OWN_SPECK_LOOK\n" } else { "" };
        let draw = "[shader(\"vertex\")]\nShown speck_vs(uint n: SV_VertexID) { return speck_corner(n); }\n\
                    [shader(\"fragment\")]\nOver speck_fs(Shown v) { return speck_pixel(v); }\n";
        own.made.insert("own_specks.slang".into(), format!("{look}{}{draw}", twin("own_specks_step.slang")));
    }
    if any(|d| d.screen || d.draw) {
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid own_screens(uint3 id: SV_DispatchThreadID) { \
                    screen_step(id.xy); }\n";
        own.made.insert("own_screens.slang".into(), twin("own_screen_step.slang") + step);
    }
    if any(|d| d.light) {
        let of = "#define OWN_LIGHT\n#include \"composite.slang\"\n";
        own.made.insert("own_composite.slang".into(), format!("{of}#include \"{GAME}\"\n"));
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
    own.made.insert("own_land.slang".into(), twin("land.slang") + &land.concat());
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
        let game = &one.made[GAME];
        let at = game.find("bool own_plain").unwrap();
        assert_eq!(game[at..].split("\n}").next().unwrap().matches("return true;").count(), 1);
        assert!(!game.contains("#pragma rays"));
    }
    #[test]
    fn only_a_shader_that_asks_for_marks_reads_them() {
        const PLAIN: &str = "void surface(inout Surface s, Point p, Values v) { s.rough = 1; } // p.rubber";
        const ROAD: &str = "void surface(inout Surface s, Point p, Values v) { s.color *= 1 - p.rubber; }";
        let reads = |all| own(all).made["own_resolve.slang"].contains("#define OWN_ROAD");
        assert!(!reads([PLAIN; 2]) && reads([PLAIN, ROAD]));
    }
    #[test]
    fn the_step_of_a_land_knows_only_what_its_grounds_wear() {
        let on = |land, terrain, things| crate::On { land, terrain, things };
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
        assert_eq!(known("surface"), ["meadow", "sand", "moss", "gravel", "wall"]);
        assert_eq!(known("land"), ["meadow", "moss", "gravel"]);
        assert_eq!(known("ground"), ["sand", "moss"]);
        assert_eq!(known("thing"), ["moss", "gravel", "wall"]);
        assert!(own.made["own_land.slang"].contains("resolve_land_own_stuck"));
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
