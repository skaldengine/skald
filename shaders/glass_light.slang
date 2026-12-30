#pragma once
#include "cluster.slang"
#include "common.slang"
#include "glass_pattern.slang"
#include "math.slang"
#include "sky.slang"
#ifdef OWN
#include "own_veil.slang"
#endif

struct Pane {
    Instance* i;
    Material* m;
    float3 n;
    float3 lp;
    float2 uv;
    uint4 ix;
    float3 e1, e2;
    float2 u1, u2;
};
Pane pane_at(Frame* f, uint id, uint prim, float2 bc) {
    Pane s;
    s.i = f->instances + id;
    Mesh* m = f->meshes + s.i->mesh;
    uint4 ix = ray_tri(s.i, m, prim);
    s.m = f->materials + s.i->materials[ix.w];
    float3 w = float3(1 - bc.x - bc.y, bc);
    Point a = ray_point(s.i, m, ix.x), b = ray_point(s.i, m, ix.y), c = ray_point(s.i, m, ix.z);
    s.lp = a.pos * w.x + b.pos * w.y + c.pos * w.z;
    s.uv = a.uv * w.x + b.uv * w.y + c.uv * w.z;
    s.ix = ix;
    s.e1 = b.pos - a.pos;
    s.e2 = c.pos - a.pos;
    s.u1 = b.uv - a.uv;
    s.u2 = c.uv - a.uv;
    SkinnedVertex* k = s.i->skinned;
    float3 n = k != nullptr
        ? unpack_n(k[ix.x].normal) * w.x + unpack_n(k[ix.y].normal) * w.y + unpack_n(k[ix.z].normal) * w.z
        : a.normal * w.x + b.normal * w.y + c.normal * w.z;
    s.n = xform_n(s.i->m0, s.i->m1, s.i->m2, n);
    return s;
}
float texels(Pane s, float area, float px) {
    float per = s.m->a.tile, det = s.u1.x * s.u2.y - s.u2.x * s.u1.y;
    if ((s.m->flags & M_UV_A) != 0) per *= sqrt(abs(det) / max(area, 1e-9));
    return clamp(1 / max(px * per, 1e-5), 8, 4096);
}
float4 stain(Pane s, float px) {
    float3 t = lerp(float3(1), s.i->tint.rgb, s.i->tint.a);
    if (s.m->glass.textured == 0) return float4(t, 0);
    Layer l = s.m->a;
    float2 uv = (s.m->flags & M_UV_A) != 0 ? s.uv : abs(s.n.y) > .7 ? s.lp.xz : s.lp.xy;
    float k = tex_level(l.base, px);
    float4 b = T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, uv * l.tile, k);
    float lead = T2[NonUniformResourceIndex(l.orm)].SampleLevel(S_REPEAT, uv * l.tile, k).b * l.metal;
    return float4(b.rgb * l.tint.rgb * t, lead);
}
float fresnel(float c, float k) {
    float s2 = k * k * (1 - c * c);
    if (s2 >= 1) return 1;
    float g = sqrt(1 - s2);
    return .5 * (sq((k * c - g) / (k * c + g)) + sq((c - k * g) / (c + k * g)));
}
float pane_fresnel(float c, float ior) {
    float r = fresnel(c, 1 / ior);
    return 2 * r / (1 + r);
}

struct Way {
    float3 t, add;
    float first, mirror;
    float3 n;
};
Way way(Frame* f, float3 o, float3 d, float tmax, float px, uint mask) {
    Way r = { float3(1), float3(0), tmax, 0, float3(0) };
    float3 deep = 0, open = 0;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_FORCE_NON_OPAQUE> q;
    RayDesc y;
    y.Origin = o;
    y.Direction = d;
    y.TMin = .0005;
    y.TMax = max(tmax, y.TMin);
    q.TraceRayInline(RaytracingAccelerationStructure(f->clear_world), RAY_FLAG_NONE, mask, y);
    while (q.Proceed()) {
        if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        Pane s = pane_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics());
        if ((s.m->flags & M_GLASS) == 0) continue;
        Glass* g = &s.m->glass;
        float t = q.CandidateTriangleRayT(), nd = dot(s.n, d), c = abs(nd), keep = saturate(1 - abs(s.i->dissolve));
        float4 col = stain(s, px);
        float back = 0;
        if (g->kind == G_SOLID) {
            float3 a = (g->absorb + g->haze * .25) * keep;
            float side = nd < 0 ? -1 : 1;
            deep += a * t * side;
            open -= a * side;
            r.t *= lerp(float3(1), col.rgb * sqrt(saturate(c * 1.15)), keep);
            back = fresnel(max(c, .05), 1 / g->ior);
        } else if (g->kind == G_PANE) {
            back = pane_fresnel(max(c, .05), g->ior);
            float3 a = exp(-g->absorb * g->thick / max(sqrt(1 - (1 - c * c) / sq(g->ior)), .2));
            r.t *= lerp(float3(1), a * col.rgb * (1 - back) * (1 - col.w) * (1 - g->dirt * .35), keep);
        } else {
            float a = saturate(veil(f, *g, s.lp, s.uv, s.n, c, s.i->variation).a);
            float3 glow = s.m->emissive * s.i->glow * col.rgb;
#ifdef OWN
            if ((s.m->flags & M_OWN) != 0) {
                float2 bc = q.CandidateTriangleBarycentrics();
                own_veil(f, s.i, s.ix, bc, o + d * t, d, t * .01, true, col.rgb, glow, a);
            }
#endif
            a *= keep;
            if (g->add == 0) r.t *= lerp(float3(1), 1 - a, .85);
            r.add += glow * a;
        }
        if (t < r.first) {
            r.first = t;
            r.mirror = back * keep;
            r.n = nd < 0 ? s.n : -s.n;
        }
    }
    r.t *= exp(-max(deep + max(open, 0) * tmax, 0));
    return r;
}
float3 through(Frame* f, float3 o, float3 d, float tmax) {
    if (!CLEAR || f->glass_n == 0) return 1;
    float3 r = 1, deep = 0, open = 0;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_FORCE_NON_OPAQUE> q;
    RayDesc y;
    y.Origin = o;
    y.Direction = d;
    y.TMin = .0005;
    y.TMax = max(tmax, y.TMin);
    q.TraceRayInline(RaytracingAccelerationStructure(f->clear_world), RAY_FLAG_NONE, 7, y);
    while (q.Proceed()) {
        if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        Pane s = pane_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics());
        if ((s.m->flags & M_GLASS) == 0) continue;
        Glass* g = &s.m->glass;
        float nd = dot(s.n, d), c = max(abs(nd), .05), keep = saturate(1 - abs(s.i->dissolve));
        float4 col = stain(s, 256);
        float3 a = col.rgb;
        if (g->kind == G_SOLID) {
            float3 w = (g->absorb + g->haze * .25) * keep * (nd < 0 ? -1 : 1);
            deep += w * q.CandidateTriangleRayT();
            open -= w;
            a *= sqrt(saturate(c * 1.15));
        } else if (g->kind == G_PANE)
            a *= exp(-g->absorb * g->thick / max(sqrt(1 - (1 - c * c) / sq(g->ior)), .2))
                * (1 - pane_fresnel(c, g->ior)) * (1 - col.w) * (1 - g->dirt * .35);
        else
            a = g->add != 0 ? 1 : 1 - saturate(g->opacity * .6 + g->rim * .25);
        r *= lerp(float3(1), a, keep);
    }
    return r * exp(-max(deep + max(open, 0) * tmax, 0));
}
void glass_before(Frame* f, float3 o, float3 d, float tmax, float blur, out float3 tint, out float3 add) {
    tint = 1;
    add = 0;
    if (!CLEAR || f->glass_n == 0) return;
    Way w = way(f, o, d, tmax, 256, 0xff);
    if (w.first >= tmax) return;
    tint = w.t;
    add = w.add + w.mirror * sky_map(f, reflect(d, w.n), max(blur, 1));
}
float3 behind_glass(Frame* f, float3 o, float3 d, float tmax, float blur, float3 c) {
    float3 tint, add;
    glass_before(f, o, d, tmax, blur, tint, add);
    return c * tint + add;
}
