//! Quelltexte aus den Shadern eines Spiels bauen. Jeder steht in seinem eigenen Namensraum, davor sagt `#line`, wo er
//! wirklich steht. Dahinter folgen die Schalter, die der Rest der Engine aufruft.
use super::{Does, Kind, OwnShader, Shelf, prove::CHECK};
use anyhow::{Result, ensure};
use skald_gpu::Own;
use std::collections::BTreeSet;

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
    let head = if stick { "#define OWN_DECALS\n" } else { "" };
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
    if any(|d| d.screen) {
        let step = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid own_screens(uint3 id: SV_DispatchThreadID) { \
                    screen_step(id.xy); }\n";
        own.made.insert("own_screens.slang".into(), twin("own_screen_step.slang") + step);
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
    let resolve = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid resolve_own(uint3 id: SV_DispatchThreadID) {\n    \
                   RICH = true;\n    pixel(id);\n}\n";
    own.made.insert("own_resolve.slang".into(), twin("geometry.slang") + resolve);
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

/// Ruft jeden Shader einmal auf. Mehr braucht es nicht, um seine Fehler zu finden. Was nur beim Zeichnen läuft, darf
/// nach dem Nachbarn auf dem Bildschirm fragen und bekommt einen eigenen Einstieg
fn check(any: impl Fn(fn(Does) -> bool) -> bool) -> String {
    let drawn = "struct Seen { float4 pos: SV_Position; [[vk::location(0)]] nointerpolation uint2 id: ID; };\n\
                 [shader(\"fragment\")]\nfloat4 own_seen(Seen i): SV_Target {\n    own::Particle p = {};\n    \
                 own::Ribbon r = {};\n    p.uv = r.uv = i.pos.xy;\n    \
                 return own_particle_of(pc.f, i.id.x, i.id.y, p) + own_ribbon_of(pc.f, i.id.x, i.id.y, r);\n}\n";
    let cell = "    own::Cell c;\n    c.id = c.size = c.was.size = int3(id);\n    c.uv = p.world;\n    c.old = 0;\n    \
                c.first = false;\n    c.number = 0;\n    c.time = c.dt = 0;\n    c.was.data = pc.f->grids;\n    \
                c.was.wrap = true;\n    m += own_cell_of(pc.f, id.x, id.y, c).rgb;\n";
    let screen = "    own::Pixel q;\n    q.f = pc.f;\n    q.id = int2(id.xy);\n    q.uv = q.size = q.texel = p.world.xy;\n    \
                  q.color = q.world = q.view = q.eye = p.world;\n    q.distance = q.white = q.time = 1;\n    q.sky = false;\n    \
                  q.image = q.depth = q.normals = 0;\n    m += own_screen_of(pc.f, id.x, id.y, q);\n";
    let cell = if any(|d| d.cell) { cell } else { "" };
    let screen = if any(|d| d.screen) { screen } else { "" };
    let water = "    own::Water w = {};\n    own_water_of(pc.f, id.x, id.y, w, p);\n    \
                 m += w.color + w.normal + w.glow + w.foam_color * w.foam * w.mirror * w.clear;\n";
    let water = if any(|d| d.water) { water } else { "" };
    format!(
        "#define OWN\n#include \"own_api.slang\"\n#include \"{GAME}\"\nstruct Push {{ Frame* f; }};\n\
         [[vk::push_constant]] Push pc;\n[shader(\"compute\")] [numthreads(1, 1, 1)]\n\
         void own_check(uint3 id: SV_DispatchThreadID) {{\n    own::Point p = {{}};\n    p.world = float3(id);\n    \
         own::Surface s = {{}};\n    own_surface_of(pc.f, id.x, id.y, s, p);\n    \
         own_decal_of(pc.f, id.x, id.y, s, p);\n    \
         float3 m = own_move_of(pc.f, id.x, id.y, p) + s.color + s.normal + s.glow;\n    \
         bool h = own_hole_of(pc.f, id.x, id.y, p);\n{cell}{screen}{water}    \
         RW[0][id.xy] = float4(m, s.rough + s.metal + s.ao + s.opacity + (h ? 1 : 0));\n}}\n{}",
        if any(|d| d.particle || d.ribbon) { drawn } else { "" }
    )
}

/// Ein Text mit allem, was er einbindet
#[derive(Default)]
struct Spliced {
    text: String,
    /// Dateien der Engine kommen nach oben, außerhalb der Namensräume
    engine: BTreeSet<String>,
    /// Makros gelten nur bis zum Ende ihres Shaders
    macros: BTreeSet<String>,
}
impl Spliced {
    fn add(&mut self, shelf: &Shelf, text: &str, label: &str, seen: &mut Vec<String>) -> Result<()> {
        self.text += &format!("#line 1 \"{label}\"\n");
        for (n, l) in text.lines().enumerate() {
            let t = l.trim();
            let file = t.strip_prefix("#include").map(|r| r.trim().trim_matches(['"', '<', '>']));
            if let Some(file) = file {
                if let Some((other, name)) = shelf.sources.get(file) {
                    ensure!(seen.len() < 32, "{label}, line {}: a shader can include at most 32 files", n + 1);
                    if !seen.iter().any(|s| s == file) {
                        seen.push(file.into());
                        self.add(shelf, other, name, seen)?;
                    }
                    self.text += &format!("#line {} \"{label}\"\n", n + 2);
                    continue;
                }
                self.engine.insert(file.into());
                self.text += "\n";
                continue;
            }
            if t.starts_with("#pragma once") {
                self.text += "\n";
                continue;
            }
            if let Some(m) = t.strip_prefix("#define ") {
                let end = m.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(m.len());
                self.macros.insert(m[..end].into());
            }
            self.text += l;
            self.text += "\n";
        }
        Ok(())
    }
}

fn game(shelf: &Shelf) -> Result<String> {
    let (mut top, mut all) = (BTreeSet::new(), String::new());
    for s in &shelf.shaders {
        let mut one = Spliced::default();
        one.add(shelf, &s.text, &s.label, &mut vec![format!("{}.slang", s.name)])?;
        top.append(&mut one.engine);
        all += &format!("namespace own {{ namespace s_{} {{\n", s.name);
        if s.values.is_empty() {
            all += "struct Values { int none; };\n";
        }
        all += &one.text;
        all += "#line default\n";
        all += &load(s);
        all += "} }\n";
        one.macros.iter().for_each(|m| all += &format!("#undef {m}\n"));
    }
    top.insert("own_api.slang".into());
    let more = shelf.shaders.iter().any(|s| s.does.particle || s.does.ribbon);
    if more {
        top.insert("own_more.slang".into());
    }
    let cell = shelf.shaders.iter().any(|s| s.does.cell);
    if cell {
        top.insert("own_cell.slang".into());
    }
    let screen = shelf.shaders.iter().any(|s| s.does.screen);
    if screen {
        top.insert("own_screen.slang".into());
    }
    if shelf.shaders.iter().any(|s| s.does.water) {
        top.insert("own_pool.slang".into());
    }
    let mut out: String = top.iter().map(|f| format!("#include \"{f}\"\n")).collect();
    out += &all;
    out += &switch(shelf, "void own_surface_of(Frame* f, uint nr, uint at, inout own::Surface s, own::Point p)", |s| {
        s.does.surface.then(|| format!("own::s_{0}::surface(s, p, own::s_{0}::load_values(f, at)); break;", s.name))
    });
    out += &switch(shelf, "void own_decal_of(Frame* f, uint nr, uint at, inout own::Surface s, own::Point p)", |s| {
        s.does.decal.then(|| format!("own::s_{0}::decal(s, p, own::s_{0}::load_values(f, at)); break;", s.name))
    });
    if shelf.shaders.iter().any(|s| s.does.water) {
        out += &switch(shelf, "void own_water_of(Frame* f, uint nr, uint at, inout own::Water w, own::Point p)", |s| {
            s.does.water.then(|| format!("own::s_{0}::water(w, p, own::s_{0}::load_values(f, at)); break;", s.name))
        });
    }
    out += "/// In Metern in der Welt\n";
    out += &switch(shelf, "float3 own_move_of(Frame* f, uint nr, uint at, own::Point p)", |s| {
        s.does.moves.then(|| format!("return own::s_{0}::move(p, own::s_{0}::load_values(f, at));", s.name))
    });
    out += &switch(shelf, "bool own_hole_of(Frame* f, uint nr, uint at, own::Point p)", |s| {
        s.does.holes.then(|| format!("return own::s_{0}::hole(p, own::s_{0}::load_values(f, at));", s.name))
    });
    let drawn = |has: fn(Does) -> bool, kind: &str, name: &str| {
        let head = format!("float4 own_{name}_of(Frame* f, uint nr, uint at, own::{kind} p)");
        switch(shelf, &head, |s| {
            has(s.does).then(|| format!("return own::s_{0}::{name}(p, own::s_{0}::load_values(f, at));", s.name))
        })
    };
    if more {
        out += &drawn(|d| d.particle, "Particle", "particle");
        out += &drawn(|d| d.ribbon, "Ribbon", "ribbon");
    }
    if cell {
        out += &drawn(|d| d.cell, "Cell", "cell");
    }
    if screen {
        out += &switch(shelf, "float3 own_screen_of(Frame* f, uint nr, uint at, own::Pixel p)", |s| {
            s.does.screen.then(|| format!("return own::s_{0}::screen(p, own::s_{0}::load_values(f, at));", s.name))
        });
    }
    Ok(out)
}
fn switch(shelf: &Shelf, head: &str, case: impl Fn(&OwnShader) -> Option<String>) -> String {
    let mut t = format!("{head} {{\n    switch (nr) {{\n");
    for (k, s) in shelf.shaders.iter().enumerate() {
        if let Some(c) = case(s) {
            t += &format!("    case {}: {c}\n", k + 1);
        }
    }
    t += "    default: break;\n    }\n";
    t += if head.starts_with("bool") {
        "    return false;\n}\n"
    } else if head.starts_with("float3") {
        "    return float3(0);\n}\n"
    } else if head.starts_with("float4") {
        "    return float4(0);\n}\n"
    } else {
        "}\n"
    };
    t
}
/// Werte aus der Tabelle holen, je Feld eine Zeile. Gegenstück: `table.rs`
fn load(s: &OwnShader) -> String {
    let mut t = String::from("Values load_values(Frame* f, uint at) {\n    Values v;\n    float4 r;\n");
    if s.values.is_empty() {
        t += "    v.none = 0;\n";
    }
    for (k, v) in s.values.iter().enumerate() {
        let n = &v.name;
        t += &format!("    r = f->own[at + {k}];\n    ");
        t += &match v.kind {
            Kind::Float(n4) => format!("v.{n} = r.{};\n", &"xyzw"[..n4]),
            Kind::Int => format!("v.{n} = int(r.x);\n"),
            Kind::Bool => format!("v.{n} = r.x != 0;\n"),
            Kind::Image => {
                format!("v.{n}.color_id = int(r.x);\n    v.{n}.normal_id = int(r.y);\n    v.{n}.orm_id = int(r.z);\n")
            }
            Kind::Grid => format!(
                "v.{n}.data = f->grids + uint(r.x);\n    v.{n}.size = int3(int(r.y), int(r.z), int(abs(r.w)));\n    \
                 v.{n}.wrap = r.w < 0;\n"
            ),
        };
    }
    t + "    return v;\n}\n"
}
