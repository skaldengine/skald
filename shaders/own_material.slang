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
    if (w.i->skinned != nullptr) {
        // Aus dem Ruhezustand in die Haltung, wie in `project`
        float3 rt = normalize(v.rest_t - p.rest * dot(p.rest, v.rest_t)), rb = cross(p.rest, rt) * v.tangent.w;
        float3x3 rest = float3x3(rt, rb, p.rest), now = float3x3(w.t, w.b, w.n);
        p.turn = mul(transpose(now), rest);
    }
    return p;
}
void own_shade(inout Work w, VOut v) {
    Mine o = own_of(w.f, w.i, OWN_SLOT);
    if (o.nr == 0) return;
    own::Point p = own_point(w, v);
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
    own::Surface s;
    s.color = w.s.base;
    s.normal = w.s.n;
    s.rough = w.s.rough;
    s.metal = w.s.metal;
    s.glow = 0;
    s.ao = w.s.ao;
    s.opacity = 1;
    own_surface_of(w.f, o.nr, o.now, s, p);
    w.s.base = max(s.color, 0);
    w.s.n = own_safe(s.normal, w.n);
    w.s.rough = saturate(s.rough);
    w.s.metal = saturate(s.metal);
    w.s.ao = saturate(s.ao);
    w.emissive += max(s.glow, 0) * w.i->glow;
}
/// Eine Normale aus einem Spiel kann null oder keine Zahl sein
float3 own_safe(float3 n, float3 other) {
    float l = length(n);
    return l > 1e-4 && l < 1e6 ? n / l : other;
}
