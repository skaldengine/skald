// Der Shader eines Spiels im Bild: Er bekommt die Fläche aus den Lagen des Materials und ändert sie. Tönung, Dreck,
// Nässe und Schnee kommen danach wie bei jedem anderen Material. Nur in den Fassungen mit OWN.
#pragma once
#include "material_pixel.slang"
#include "own_api.slang"

/// Material des Bildpunkts im Netz, und wo er ohne Verschiebung läge. Setzt `pixel`
static uint OWN_SLOT;
static float3 OWN_BASE;

own::Point own_point(Work w, VOut v) {
    own::Point p = own_begin(w.f, w.i, v.world);
    p.view = w.view;
    p.distance = w.dist;
    p.local = v.local;
    p.normal = w.n;
    p.back = dot(w.n, v.normal) < 0;
    p.rest = normalize(v.rest);
    p.uv = v.uv;
    p.color = v.color;
    p.tangent = w.t;
    p.across = w.b;
    p.dwx = w.wx;
    p.dwy = w.wy;
    p.dlx = w.lx;
    p.dly = w.ly;
    p.dux = w.ux;
    p.duy = w.uy;
    if ((w.m.flags & M_TERRAIN) != 0) own_soil(p, w.f, w.wx, w.wy);
    if (w.i->skinned != nullptr) {
        // Aus dem Ruhezustand in die Haltung, wie in `project`
        float3 rt = normalize(v.rest_t - p.rest * dot(p.rest, v.rest_t)), rb = cross(p.rest, rt) * v.tangent.w;
        float3x3 rest = float3x3(rt, rb, p.rest), now = float3x3(w.t, w.b, w.n);
        p.turn = mul(transpose(now), rest);
    }
    return p;
}
/// Den Shader des Spiels eine Fläche ändern lassen. n: ihre Normale ohne Textur. Rückgabe: was sie leuchtet
/// Welche Shader hier stehen: alle, die für Böden, die für Dinge. Siehe crates/skald-render/src/own/on.rs
enum Whose { ANY, GROUND, THING };
float3 own_change<let W : Whose>(Frame* f, uint nr, uint at, own::Point p, float3 n, inout Surf a) {
    own::Surface s;
    s.color = a.base;
    s.normal = a.n;
    s.rough = a.rough;
    s.metal = a.metal;
    s.glow = 0;
    s.ao = a.ao;
    s.opacity = 1;
    if (W == Whose.GROUND)
        own_ground_of(f, nr, at, s, p);
    else if (W == Whose.THING)
        own_thing_of(f, nr, at, s, p);
    else
        own_surface_of(f, nr, at, s, p);
    a.base = max(s.color, 0);
    a.n = own_safe(s.normal, n);
    a.rough = saturate(s.rough);
    a.metal = saturate(s.metal);
    a.ao = saturate(s.ao);
    return max(s.glow, 0);
}
void own_shade<let W : Whose>(inout Work w, VOut v) {
    Mine o = own_of(w.f, w.i, OWN_SLOT);
    if (o.nr == 0) return;
    own::Point p = own_point(w, v);
#ifdef OWN_MOVES
    if ((w.i->flags & I_MOVED) != 0 && o.reach > 0) {
        float3 n = w.n;
        p.world = OWN_BASE;
        float3 bent = own_bent(w.f, o, p, n);
        if (dot(bent, n) < 0) bent = -bent;
        p.world = v.world;
        // Was die Lagen an Unebenheit haben, bleibt auf der gebogenen Fläche liegen
        w.s.n = normalize(w.s.n + bent - n);
        w.n = p.normal = bent;
        w.t = p.tangent = normalize(w.t - bent * dot(bent, w.t));
        w.b = p.across = cross(bent, w.t) * v.tangent.w;
    }
#endif
    w.emissive += own_change<W>(w.f, o.nr, o.now, p, w.n, w.s) * w.i->glow;
}
/// Einer der Böden einer Landschaft, bevor sie sich mischen. id: Nummer seines Materials. Rückgabe: sein Leuchten
float3 own_ground(Work w, float3 world, uint id, inout Surf s) {
    float4 h = w.f->own[id];
    if (h.x == 0) return 0;
    own::Point p = own_begin(w.f, w.i, world);
    p.view = w.view;
    p.distance = w.dist;
    p.normal = w.n;
    p.color = 1;
    own_soil(p, w.f, w.wx, w.wy);
    return own_change<Whose.ANY>(w.f, uint(h.x), uint(h.y), p, w.n, s);
}
/// Eine Normale aus einem Spiel kann null oder keine Zahl sein
float3 own_safe(float3 n, float3 other) {
    float l = length(n);
    return l > 1e-4 && l < 1e6 ? n / l : other;
}
