// Einstieg für die Schritte des Spiels über das ganze Bild. Nur in den Fassungen mit OWN.
#pragma once
#include "own_screen.slang"

/// Gegenstück: `Push` in crates/skald-render/src/frame/screens/mod.rs
struct Push {
    Frame* f;
    float* expo; // gemessene Belichtung, 0 = das Bild ist schon fertig entwickelt
    uint2* visible;
    uint* things;
    uint image, dest, depth, normals, motion, albedo, material, vis;
    uint2 size;
    uint row;
    float strength;
    uint count; // Dinge in der Liste
    uint flags; // STEP_…
    uint mine; // eigenes Bild nach dem letzten Durchgang, NONE = er schreibt auf den Schirm
    uint sun, around, mirror; // Licht dieses Bildes, siehe composite_types.slang
    uint turn, turns;
};
[[vk::push_constant]] Push pc;
/// Sein Bild ist neu
static const uint STEP_FIRST = 1;
/// Er schreibt mit `draw` in ein eigenes Bild
static const uint STEP_DRAW = 2;
/// Dieses Bild fasst ganze 32 Bit
static const uint STEP_WIDE = 4;

void screen_step(uint2 id) {
    if (any(id >= pc.size)) return;
    Frame* f = pc.f;
    float4 h = f->own[pc.row];
    if (h.x == 0) return;
    own::Pixel p;
    p.f = f;
    p.image = pc.image;
    p.depth = pc.depth;
    p.normals = pc.normals;
    p.motion = pc.motion;
    p.albedo = pc.albedo;
    p.material = pc.material;
    p.vis = pc.vis;
    p.visible = pc.visible;
    p.things = pc.things;
    p.count = pc.count;
    p.mine = pc.mine;
    p.shade = pc.sun;
    p.near_light = pc.around;
    p.mirror = pc.mirror;
    p.turn = int(pc.turn);
    p.turns = int(pc.turns);
    p.first = (pc.flags & STEP_FIRST) != 0;
    p.dt = f->dt;
    p.sun = f->sun_color / PI;
    p.sun_dir = f->sun_dir;
    p.id = int2(id);
    p.size = float2(pc.size);
    p.texel = 1 / p.size;
    p.uv = (float2(id) + .5) * p.texel;
    bool draws = (pc.flags & STEP_DRAW) != 0;
    // Das eigene Bild hat oft eine andere Größe als das, was auf dem Schirm steht
    float4 was = draws ? T2[pc.image].SampleLevel(S_LINEAR, p.uv, 0) : T2[pc.image].Load(int3(p.id, 0));
    p.color = was.rgb;
    float z = p.depth_of(p.uv);
    p.sky = z <= 0;
    p.world = world_of(f, p.uv, z);
    p.view = ray_dir(f, p.uv);
    p.eye = f->cam;
    p.distance = length(p.world - f->cam);
    p.white = pc.expo == nullptr ? 1 : 1 / max(f->exposure * pc.expo[0], 1e-9);
    p.time = f->time;
    if (draws) {
        float4 d = own_draw_of(f, uint(h.x), uint(h.y), p) * pc.strength;
        // Was keine Zahl ist, bliebe mit `old` für immer darin
        if (!all(isfinite(d))) d = 0;
        RW[pc.dest][id] = (pc.flags & STEP_WIDE) != 0 ? d : clamp(d, -6e4, 6e4);
        return;
    }
    float3 c = own_screen_of(f, uint(h.x), uint(h.y), p);
    c = all(isfinite(c)) ? clamp(c, 0, 6e4) : p.color;
    // Die Deckkraft sagt den Strahlen des nächsten Bildes, wo eine Lampe steht, siehe trace.slang
    RW[pc.dest][id] = float4(lerp(p.color, c, pc.strength), was.a);
}
