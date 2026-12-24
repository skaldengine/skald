//! Quelltexte aus den Shadern eines Spiels bauen. Jeder steht in seinem eigenen Namensraum, davor sagt `#line`, wo er
//! wirklich steht. Dahinter folgen die Schalter, die der Rest der Engine aufruft.
mod check;
mod game;

use super::{Does, Shelf, prove::CHECK};
use anyhow::Result;
use check::check;
use game::game;
use skald_gpu::Own;

/// Alle Shader des Spiels zusammen
const GAME: &str = "own_game.slang";
/// Rechnen Treffer von Strahlen aus oder fragen nach Löchern
const RAYS: [&str; 8] = [
    "cache_update.slang",
    "glass.slang",
    "rt.slang",
    "rt_clear.slang",
    "rt_rays.slang",
    "rt_sparse.slang",
    "rt_sparse_clear.slang",
    "volume_update.slang",
];
/// Auswahl: braucht nur Platz für verschobene Ecken, nicht den Text des Spiels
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
    // Was kein Shader des Spiels tut, soll auch nirgends dastehen
    let mut head = String::new();
    for (on, word) in [(stick, "OWN_DECALS"), (any(|d| d.moves), "OWN_MOVES")] {
        if on {
            head += &format!("#define {word}\n");
        }
    }
    let twin = |of: &str| format!("{head}#define OWN\n#include \"{of}\"\n#include \"{GAME}\"\n");
    if stick {
        // Aufkleber liegen auf Dingen, die selbst keinen Shader des Spiels haben. Deshalb ohne OWN
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid resolve_stuck(uint3 id: SV_DispatchThreadID) \
                    {\n    RICH = true;\n    pixel(id);\n}\n";
        let text = format!("{head}#include \"geometry.slang\"\n#include \"{GAME}\"\n{step}");
        own.made.insert("own_stuck.slang".into(), text);
    }
    let (solid, wet) = (stick || any(|d| d.things()), any(|d| d.water));
    if solid {
        things(own, twin, any(|d| d.moves), any(|d| d.moves || d.holes));
    }
    if solid || wet {
        // Spiegelbilder zeigen Dinge mit eigenem Shader. Gibt es keine, bleibt ihr Teil draußen
        let of = if solid { twin("water.slang") } else { format!("#include \"water.slang\"\n#include \"{GAME}\"\n") };
        own.made.insert("own_water.slang".into(), format!("{}{of}", if wet { "#define OWN_WATER\n" } else { "" }));
        own.twins.insert("water.slang:shade_water".into(), "own_water.slang".into());
    }
    for (on, file, of, entries) in [
        (any(|d| d.particle), "own_effects.slang", "effects.slang", ["fx_vs", "fx_fs"]),
        (any(|d| d.ribbon), "own_particles.slang", "particles.slang", ["ribbons_vs", "ribbons_fs"]),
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
/// Alle Schritte, die ein Material brauchen
fn things(own: &mut Own, twin: impl Fn(&str) -> String, moves: bool, cut: bool) {
    for f in RAYS {
        own.made.insert(format!("own_{f}"), twin(f));
        own.twins.insert(f.into(), format!("own_{f}"));
    }
    // Eine kleine und eine große Fassung wie bei `resolve`
    let resolve = [("resolve_own", false), ("resolve_own_large", true)].map(|(name, on)| {
        format!(
            "[shader(\"compute\")] [numthreads(64, 1, 1)]\nvoid {name}(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {{\n    \
             RICH = {on};\n    STUCK = {on};\n    own_pixel(g, t);\n}}\n"
        )
    });
    own.made.insert("own_resolve.slang".into(), twin("geometry.slang") + &resolve.concat());
    let land = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid resolve_land_own(uint3 id: SV_DispatchThreadID) \
                {\n    STUCK = true;\n    land_pixel(id);\n}\n";
    own.made.insert("own_land.slang".into(), twin("land.slang") + land);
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
