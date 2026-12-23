// Aufkleber: Blut, Moos, Risse, Nässe, Runen. Ein Punkt fragt decal_world, in welchen Quadern er liegt.
#pragma once
#include "common.slang"
#include "material_layers.slang"
#include "math.slang"
#include "noise.slang"
#ifdef OWN_DECALS
#include "own_decal.slang"
#endif

/// Mehr übereinander sieht ein Punkt nicht
static const uint STACK = 8;

/// Nummern der Aufkleber an einem Ort in der Welt, unterste zuerst
uint decals_at(Frame* f, float3 p, out uint id[STACK]) {
    id = {};
    uint n = 0;
    RayQuery<RAY_FLAG_NONE> q;
    RayDesc r;
    r.Origin = p;
    r.Direction = float3(0, 1, 0);
    r.TMin = 0;
    r.TMax = 1e-4;
    q.TraceRayInline(RaytracingAccelerationStructure(f->decal_world), RAY_FLAG_NONE, 0xff, r);
    while (q.Proceed()) {
        uint k = q.CandidateInstanceID();
        if (n == STACK) {
            // Voll: der unterste weicht
            if (k <= id[0]) continue;
            for (uint i = 1; i < STACK; i++) id[i - 1] = id[i];
            n--;
        }
        uint at = n++;
        for (; at > 0 && id[at - 1] > k; at--) id[at] = id[at - 1];
        id[at] = k;
    }
    return n;
}

/// Was ein Aufkleber an einer Stelle beiträgt
struct Dab {
    float a; // Deckkraft
    Surf s;
    float3 glow;
};
#ifdef OWN_DECALS
static Under UNDER; // Fläche unter dem nächsten `dab`, nur für Shader des Spiels
#endif
/// p, n, dx, dy: Ort, Normale und Zuwachs je Bildpunkt im Raum des Aufklebers, Welt oder Modell
bool dab(Frame* f, Decal d, float3 p, float3 n, float3 dx, float3 dy, out Dab o) {
    o = {};
    float3 q = xform(d.m0, d.m1, d.m2, p);
    if (any(abs(q) > 1) || f->time < d.born || f->time > d.ends) return false;
    float k = saturate((f->time - d.born) / d.fade_in) * saturate((d.ends - f->time) / d.fade);
    // Schräges und die Enden des Quaders laufen aus
    k *= smoothstep(d.angle, lerp(d.angle, 1, .3), dot(n, normalize(d.m2.xyz))) * smoothstep(1, .7, abs(q.z));
    if (k <= 0) return false;
    if (d.edge > 0) k *= smoothstep(1, 1 - d.edge, length(q.xy));
    float2 uv = d.uv.xy + (q.xy * float2(.5, -.5) + .5) * d.uv.zw;
    float2 ux = float2(dot(d.m0.xyz, dx), -dot(d.m1.xyz, dx)) * .5 * d.uv.zw;
    float2 uy = float2(dot(d.m0.xyz, dy), -dot(d.m1.xyz, dy)) * .5 * d.uv.zw;
    Material m = f->materials[d.material];
    o.s = fetch(m.a, uv, ux, uy);
    float a = o.s.height * k;
#ifdef OWN_DECALS
    if (d.own == 2) a = k; // ohne Textur ein volles Quadrat
#endif
    if (d.ragged > 0) {
        float3 w = float3(q.xy * 3, d.seed * 37);
        float z = vnoise(w) * .6 + vnoise(w * 2.9) * .4;
        a = (a * (1 + d.ragged) - z * d.ragged) / (1 - .6 * d.ragged);
    }
    o.s.base *= d.tint;
    o.glow = m.emissive * d.glow * lerp(1, o.s.mask, saturate(m.glow_mask));
#ifdef OWN_DECALS
    if (d.own != 0) {
        a = saturate(a);
        own_dab(f, d, UNDER, q, n, dx, dy, o.s, o.glow, a);
    }
#endif
    o.a = saturate(a) * d.alpha;
    return o.a >= .004;
}

/// Achse aus dem Raum des Aufklebers in die Welt. Bei Figuren dreht sie mit der Haut
float3 turned(Work w, VOut v, float3 a, bool local) {
    if (!local) return a;
    Instance* i = w.i;
    if (i->skinned == nullptr) return normalize(float3(dot(i->m0.xyz, a), dot(i->m1.xyz, a), dot(i->m2.xyz, a)));
    float3 n = normalize(v.rest), t = normalize(v.rest_t - n * dot(n, v.rest_t));
    return w.t * dot(a, t) + w.b * dot(a, cross(n, t) * v.tangent.w) + w.n * dot(a, n);
}
void stick(inout Work w, VOut v, Decal d, bool local) {
    Dab o;
    float3 n = local ? normalize(v.rest) : dot(v.geo, w.view) < 0 ? -v.geo : v.geo;
#ifdef OWN_DECALS
    if (d.own != 0) {
        Under u = { v.world, w.n, w.view, turned(w, v, normalize(d.m0.xyz), local),
            turned(w, v, normalize(d.m1.xyz), local), w.wx, w.wy, w.dist, false };
        UNDER = u;
    }
#endif
    if (!(local ? dab(w.f, d, v.local, n, w.lx, w.ly, o) : dab(w.f, d, v.world, n, w.wx, w.wy, o))) return;
    float3 x = turned(w, v, normalize(d.m0.xyz), local), y = turned(w, v, normalize(d.m1.xyz), local);
    // Kräftiges Relief ersetzt das der Fläche, statt sich darauf zu türmen
    float3 r = x * o.s.n.x - y * o.s.n.y;
    w.s.n = normalize(lerp(w.s.n, w.n, o.a * d.normal * .5) + r * o.a * d.normal);
    w.s.base = lerp(w.s.base, o.s.base, o.a * d.color);
    w.s.rough = lerp(w.s.rough, o.s.rough, o.a * d.rough);
    // Bei Haut, Haar und Augen heißt dieser Kanal etwas anderes, siehe face.slang
    if ((w.m.flags & M_BODY) == 0) w.s.metal = lerp(w.s.metal, o.s.metal, o.a * d.metal);
    w.s.ao *= lerp(1, o.s.ao, o.a * d.normal);
    w.sss *= 1 - o.a * d.color;
    w.sparkle *= 1 - o.a;
    float wet = o.a * d.wet;
    w.s.base *= lerp(1, .45, wet * (1 - w.s.metal));
    w.s.rough = lerp(w.s.rough, .05 + .15 * w.s.rough, wet);
    w.s.n = normalize(lerp(w.s.n, w.n, wet * .6));
    w.emissive = w.emissive * (1 - o.a * d.color) + o.glow * o.a;
}
/// Alles, was an diesem Bildpunkt klebt. Figuren nehmen nur, was an ihnen haftet
void decals(inout Work w, VOut v) {
    uint own = w.i->flags >> 16 & 31;
    for (uint k = 0; k < own; k++) stick(w, v, w.i->decals[k], true);
    if (w.f->decals_n == 0 || w.i->skinned != nullptr) return;
    uint id[STACK], n = decals_at(w.f, v.world, id);
    for (uint k = 0; k < n; k++) stick(w, v, w.f->decals[id[k]], false);
}

/// Vereinfacht für Treffer von Strahlen und für Glas
struct Flat {
    float3 base, glow;
    float rough, metal;
    float cover;
};
void press(inout Flat s, Dab o, Decal d) {
    s.base = lerp(s.base, o.s.base, o.a * d.color) * lerp(1, .5, o.a * d.wet);
    s.rough = lerp(lerp(s.rough, o.s.rough, o.a * d.rough), .1, o.a * d.wet);
    s.metal = lerp(s.metal, o.s.metal, o.a * d.metal);
    s.glow = s.glow * (1 - o.a * d.color) + o.glow * o.a;
    s.cover = lerp(s.cover, 1, o.a * d.color);
}
#ifdef OWN_DECALS
/// Dasselbe wie in `stick`, so genau, wie es ein Strahl braucht. i: das Ding, an dem er haftet, oder null
void under_ray(Frame* f, Instance* i, Decal d, float3 p, float3 n, float px) {
    if (d.own == 0) return;
    float3 x = normalize(d.m0.xyz), y = normalize(d.m1.xyz), t, b;
    if (i != nullptr) {
        x = normalize(float3(dot(i->m0.xyz, x), dot(i->m1.xyz, x), dot(i->m2.xyz, x)));
        y = normalize(float3(dot(i->m0.xyz, y), dot(i->m1.xyz, y), dot(i->m2.xyz, y)));
    }
    basis(n, t, b);
    float3 eye = f->cam - p;
    float dist = max(length(eye), 1e-4);
    Under u = { p, n, eye / dist, x, y, t * px, b * px, dist, true };
    UNDER = u;
}
#endif
/// p, n: Welt, lp, ln: im Modell. px: Breite eines Bildpunkts an der Stelle
void decals_flat(Frame* f, Instance* i, float3 p, float3 n, float3 lp, float3 ln, float px, inout Flat s) {
    Dab o;
    float3 t, b;
    uint own = i->flags >> 16 & 31;
    if (own > 0) {
        basis(ln, t, b);
        float k = px / max(i->scale, 1e-4);
        for (uint j = 0; j < own; j++) {
#ifdef OWN_DECALS
            under_ray(f, i, i->decals[j], p, n, px);
#endif
            if (dab(f, i->decals[j], lp, ln, t * k, b * k, o)) press(s, o, i->decals[j]);
        }
    }
    if (f->decals_n == 0 || i->skinned != nullptr) return;
    uint id[STACK], c = decals_at(f, p, id);
    if (c == 0) return;
    basis(n, t, b);
    for (uint j = 0; j < c; j++) {
#ifdef OWN_DECALS
        under_ray(f, nullptr, f->decals[id[j]], p, n, px);
#endif
        if (dab(f, f->decals[id[j]], p, n, t * px, b * px, o)) press(s, o, f->decals[id[j]]);
    }
}
