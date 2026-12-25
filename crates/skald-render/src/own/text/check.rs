//! Ein kleiner Rechenschritt, der jeden Shader des Spiels einmal ruft.
use super::{Does, GAME};

/// Ruft jeden Shader einmal auf. Mehr braucht es nicht, um seine Fehler zu finden. Was nur beim Zeichnen läuft, darf
/// nach dem Nachbarn auf dem Bildschirm fragen und bekommt einen eigenen Einstieg
pub(super) fn check(any: impl Fn(fn(Does) -> bool) -> bool) -> String {
    let drawn = "struct Seen { float4 pos: SV_Position; [[vk::location(0)]] nointerpolation uint2 id: ID; };\n\
                 [shader(\"fragment\")]\nfloat4 own_seen(Seen i): SV_Target {\n    own::Particle p = {};\n    \
                 own::Ribbon r = {};\n    p.uv = r.uv = i.pos.xy;\n    \
                 return own_particle_of(pc.f, i.id.x, i.id.y, p) + own_ribbon_of(pc.f, i.id.x, i.id.y, r);\n}\n";
    let cell = "    own::Cell c;\n    c.id = c.size = c.was.size = int3(id);\n    c.uv = p.world;\n    c.old = 0;\n    \
                c.first = c.sight = false;\n    c.number = 0;\n    c.time = c.dt = 0;\n    c.was.data = pc.f->grids;\n    \
                c.was.wrap = true;\n    m += own_cell_of(pc.f, id.x, id.y, c).rgb;\n";
    let screen = "    own::Pixel q;\n    q.f = pc.f;\n    q.id = int2(id.xy);\n    q.uv = q.size = q.texel = p.world.xy;\n    \
                  q.color = q.world = q.view = q.eye = p.world;\n    q.distance = q.white = q.time = 1;\n    \
                  q.sky = q.first = false;\n    q.dt = 0;\n    q.sun = q.sun_dir = p.world;\n    \
                  q.turn = q.turns = 1;\n    q.mine = q.shade = q.near_light = q.mirror = 0;\n    \
                  q.image = q.depth = q.normals = q.motion = q.albedo = q.material = q.vis = q.count = 0;\n    \
                  q.visible = nullptr;\n    q.things = nullptr;\n    m += own_screen_of(pc.f, id.x, id.y, q);\n    \
                  m += own_draw_of(pc.f, id.x, id.y, q).rgb;\n";
    let speck = "    own::Speck k;\n    k.id = k.count = 1;\n    k.pos = k.trail = k.eye = p.world;\n    \
                 k.size = k.soft = k.time = k.random = 1;\n    k.color = 1;\n    k.was.size = int3(id);\n    \
                 k.was.wrap = true;\n    k.was.data = pc.f->grids;\n    own_speck_of(pc.f, id.x, id.y, k);\n    \
                 m += k.pos + k.trail + k.color.rgb * k.size * k.soft;\n";
    let speck = if any(|d| d.speck) { speck } else { "" };
    let cell = if any(|d| d.cell) { cell } else { "" };
    let light = "    own::Lit l;\n    l.color = l.normal = l.sun = l.sun_dir = l.around = l.mirror = p.world;\n    \
                 l.glow = l.usual = l.world = l.view = l.eye = p.world;\n    l.rough = l.metal = l.ao = l.lit = .5;\n    \
                 l.distance = l.white = l.time = 1;\n    l.uv = p.world.xy;\n    l.id = int2(id.xy);\n    \
                 m += own_light_of(pc.f, id.x, id.y, l);\n";
    let light = if any(|d| d.light) { light } else { "" };
    let screen = if any(|d| d.screen || d.draw) { screen } else { "" };
    let water = "    own::Water w = {};\n    own_water_of(pc.f, id.x, id.y, w, p);\n    \
                 m += w.color + w.normal + w.glow + w.foam_color * w.foam * w.mirror * w.clear;\n";
    let water = if any(|d| d.water) { water } else { "" };
    let ui = "struct Shown { float4 pos: SV_Position; [[vk::location(0)]] nointerpolation uint2 id: ID; };\n\
              [shader(\"fragment\")]\nfloat4 own_shown(Shown i): SV_Target {\n    own::Ui u = {};\n    \
              u.uv = u.at = u.size = i.pos.xy;\n    return own_ui_of(pc.f, i.id.x, i.id.y, u);\n}\n";
    let ui = if any(|d| d.ui) { ui } else { "" };
    format!(
        "#define OWN\n#include \"own_api.slang\"\n#include \"{GAME}\"\nstruct Push {{ Frame* f; }};\n\
         [[vk::push_constant]] Push pc;\n[shader(\"compute\")] [numthreads(1, 1, 1)]\n\
         void own_check(uint3 id: SV_DispatchThreadID) {{\n    own::Point p = {{}};\n    p.world = float3(id);\n    \
         own::Surface s = {{}};\n    own_surface_of(pc.f, id.x, id.y, s, p);\n    \
         own_decal_of(pc.f, id.x, id.y, s, p);\n    \
         float3 m = own_move_of(pc.f, id.x, id.y, p) + s.color + s.normal + s.glow;\n    \
         bool h = own_hole_of(pc.f, id.x, id.y, p);\n{cell}{speck}{screen}{light}{water}    \
         RW[0][id.xy] = float4(m, s.rough + s.metal + s.ao + s.opacity + (h ? 1 : 0));\n}}\n{ui}{}",
        if any(|d| d.particle || d.ribbon) { drawn } else { "" }
    )
}
