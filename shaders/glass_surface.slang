// Eine durchsichtige Fläche, so genau wie der Blick sie sieht: Normale mit Relief, Schmutz, Kratzer, Blei.
#pragma once
#include "decals_flat.slang"
#include "glass_light.slang"
#include "glass_rain.slang"
#include "glass_types.slang"
#include "scene_rays.slang"

/// Was der Blickstrahl als Nächstes trifft, durchsichtig oder nicht
struct Next {
    bool any, clear;
    float t;
    uint id, prim;
    uint body; // erste Zeile des Dings: So gehören alle Teile eines großen Netzes zusammen
    float2 bc;
};
bool is_glass(Frame* f, uint id, uint prim) {
    Instance* i = f->instances + id;
    if ((i->flags & I_GLASS) == 0) return false;
    if ((i->flags & I_CLEAR) != 0) return true;
    return (f->materials[i->materials[ray_tri(i, f->meshes + i->mesh, prim).w]].flags & M_GLASS) != 0;
}
/// solid: auch Undurchsichtiges. Sonst genügt die kleine Welt, in der nur Durchsichtiges steht
Next next(Frame* f, float3 o, float3 d, float tmin, float tmax, bool solid) {
    Next r = {};
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc y;
    y.Origin = o;
    y.Direction = d;
    y.TMin = tmin;
    y.TMax = max(tmax, tmin);
    if (solid)
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 129, y);
    else
        q.TraceRayInline(RaytracingAccelerationStructure(f->clear_world), RAY_FLAG_NONE, 0xff, y);
    while (q.Proceed()) {
        if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        uint id = q.CandidateInstanceID(), prim = q.CandidatePrimitiveIndex();
        float2 bc = q.CandidateTriangleBarycentrics();
        if (is_glass(f, id, prim) || solid_at(f, id, prim, bc) && !slips(f, id, bc))
            q.CommitNonOpaqueTriangleHit();
    }
    if (q.CommittedStatus() == COMMITTED_NOTHING) return r;
    r.any = true;
    r.t = q.CommittedRayT();
    r.id = q.CommittedInstanceID();
    Instance* i = f->instances + r.id;
    r.body = r.id - (i->rays != nullptr ? i->rt_first : 0);
    r.prim = q.CommittedPrimitiveIndex();
    r.bc = q.CommittedTriangleBarycentrics();
    r.clear = is_glass(f, r.id, r.prim);
    return r;
}

struct Side {
    float3 p, n; // Ort, Normale gegen den Blick
    float3 flat; // Normale des Dreiecks nach außen, ohne Relief
    bool front; // der Blick geht hinein
    Glass g;
    uint mat;
    float3 col; // Farbe des Glases
    float lead; // Anteil undurchsichtig: Bleirute, Rahmen
    float3 lead_col;
    float2 dirt;
    float drop; // wie sehr ein Regentropfen dort steht
    float rough;
    float3 emissive;
    float keep; // 1 = ganz da, 0 = aufgelöst
    float2 uv;
    float3 lp, prev; // Ort im Modell und im letzten Bild
    float seed;
};
/// px: Größe eines Bildpunkts an der Stelle in Metern. fine: mit Kratzern, Abdrücken und Aufklebern der Welt
Side face_at(Frame* f, Next h, float3 o, float3 d, float px, bool fine = true) {
    Side s;
    Pane a = pane_at(f, h.id, h.prim, h.bc);
    Instance* i = a.i;
    uint4 ix = a.ix;
    s.p = o + d * h.t;
    s.lp = a.lp;
    s.uv = a.uv;
    s.g = a.m->glass;
    s.mat = i->materials[ix.w];
    s.keep = saturate(1 - abs(i->dissolve)); // unter null: gleichmäßig durchscheinend, wie in fs_cut
    s.seed = i->variation;
    float3 w = float3(1 - h.bc.x - h.bc.y, h.bc), e1 = a.e1, e2 = a.e2;
    if (i->skinned != nullptr) {
        SkinnedVertex* k = i->skinned;
        e1 = k[ix.y].pos - k[ix.x].pos;
        e2 = k[ix.z].pos - k[ix.x].pos;
        s.prev = k[ix.x].prev * w.x + k[ix.y].prev * w.y + k[ix.z].prev * w.z;
        s.flat = normalize(cross(e1, e2));
    } else {
        s.prev = xform(i->p0, i->p1, i->p2, a.lp);
        s.flat = xform_n(i->m0, i->m1, i->m2, cross(e1, e2));
    }
    if (dot(s.flat, a.n) < 0) s.flat = -s.flat;
    s.front = dot(s.flat, d) < 0;
    float3 n = a.n;
    // Relief: geschmolzene Wellen, Kratzer, Textur
    float3 q = a.lp / s.g.scale;
    if (s.g.wavy > 0) {
        float3 b = float3(vnoise(q), vnoise(q + 31.7), vnoise(q + 57.1)) - .5;
        b += .45 * (float3(vnoise(q * 2.7 + 9), vnoise(q * 2.7 + 41), vnoise(q * 2.7 + 73)) - .5);
        n += b * s.g.wavy;
    }
    s.dirt = fine && px < .02 ? grime(s.g, a.lp, a.n, px) : float2(s.g.dirt * .25);
    if (fine && px < .0015) n += scratch(s.g, a.lp) * smoothstep(.0015, .0003, px);
    Layer l = a.m->a;
    // So viele Bildpunkte ist die Textur breit. Bei eigenen Koordinaten sagt das Dreieck, wie viele Meter das sind
    float2 u1 = a.u1, u2 = a.u2;
    float det = u1.x * u2.y - u2.x * u1.y, per = l.tile;
    if ((a.m->flags & M_UV_A) != 0) per *= sqrt(abs(det) / max(length(cross(e1, e2)) * sq(i->scale), 1e-9));
    float wide = clamp(1 / max(px * per, 1e-5), 8, 4096);
    float4 c = stain(a, wide);
    s.col = c.rgb;
    s.lead = c.w;
    s.lead_col = float3(.055, .058, .062);
    s.rough = saturate(s.g.rough + s.dirt.y * .16);
    if (s.g.textured != 0 && (a.m->flags & M_UV_A) != 0) {
        float2 uv = a.uv * l.tile;
        float k = tex_level(l.norm, wide);
        float2 r = (T2[NonUniformResourceIndex(l.norm)].SampleLevel(S_REPEAT, uv, k).xy * 2 - 1) * l.bump;
        if (abs(det) > 1e-12) {
            float3 t = (e1 * u2.y - e2 * u1.y) / det, b = (e2 * u1.x - e1 * u2.x) / det;
            if (i->skinned == nullptr) {
                t = float3(dot(i->m0.xyz, t), dot(i->m1.xyz, t), dot(i->m2.xyz, t));
                b = float3(dot(i->m0.xyz, b), dot(i->m1.xyz, b), dot(i->m2.xyz, b));
            }
            n += normalize(t) * r.x + normalize(b) * r.y;
        }
    }
    if (i->dirt != 0 && s.g.kind != G_VEIL) {
        float4 m = mud(i, s.p, a.lp, a.n, px);
        s.lead_col = lerp(s.lead_col, m.rgb, m.a / max(m.a + s.lead * (1 - m.a), 1e-4));
        s.lead = 1 - (1 - s.lead) * (1 - m.a);
    }
    s.drop = 0;
    if (s.g.kind != G_VEIL && (f->air->wet > .004 || i->wet.x > 0)) {
        float4 r = rain_on(f, i, s.p, a.lp, a.n, s.prev, s.g.kind == G_SOLID, px);
        n = lerp(n, a.n, r.w * .7) + r.xyz;
        s.dirt *= 1 - r.w;
        s.drop = dot(r.xyz, r.xyz) > .02 ? r.w : 0;
        s.rough = lerp(s.rough, saturate(s.g.rough * .7), r.w);
    }
    n = normalize(n);
    s.n = s.front ? n : -n;
    float over = dot(s.n, d);
    if (over > -.02) s.n = normalize(s.n - d * (over + .02));
    s.emissive = a.m->emissive * i->glow * s.col;
    if (fine && f->decals_n != 0 || (i->flags >> 16 & 31) != 0) {
        // Aufkleber auf Glas: Wo er deckt, ist es zu
        Flat k = { s.lead_col, 0, s.rough, 0, 0 };
        decals_flat(f, i, s.p, s.front ? a.n : -a.n, a.lp, a.n, px, k);
        s.lead_col = k.base;
        s.lead = lerp(s.lead, 1, k.cover);
        s.emissive = lerp(s.emissive, k.glow, k.cover);
    }
    return s;
}
