// Auf der Oberfläche eines Dings entstehen: eine brennende Figur, ein Stein, der zerfällt.
#pragma once
#include "effect_types.slang"
#include "math.slang"
#include "rays.slang"

/// Punkt auf einer Figur. Unter acht zufälligen Dreiecken gewinnt eines nach seiner Fläche, sonst klebte alles im
/// Gesicht, wo sie klein sind
bool on_figure(Instance* i, Mesh* m, uint tris, inout uint s, out float3 p, out float3 n) {
    float sum = 0;
    p = n = 0;
    for (uint k = 0; k < 8; k++) {
        uint4 t = ray_tri(i, m, min(uint(rnd(s) * tris), tris - 1));
        SkinnedVertex a = i->skinned[t.x], b = i->skinned[t.y], c = i->skinned[t.z];
        float area = length(cross(b.pos - a.pos, c.pos - a.pos));
        sum += area;
        if (area <= 0 || rnd(s) * sum > area) continue;
        float u = sqrt(rnd(s)), v = rnd(s);
        p = a.pos * (1 - u) + b.pos * (u * (1 - v)) + c.pos * (u * v);
        n = unpack_n(a.normal);
    }
    p = xform(i->m0, i->m1, i->m2, p);
    n = xform_n(i->m0, i->m1, i->m2, n);
    return sum > 0;
}
/// Punkt auf festen Dingen: von außen auf sie zielen, bis ein Strahl trifft
bool on_solid(uint row, Instance* i, Mesh* m, inout uint s, out float3 p, out float3 n) {
    float3 mid = xform(i->m0, i->m1, i->m2, m->sphere.xyz);
    float r = m->sphere.w * i->scale;
    p = n = 0;
    for (uint k = 0; k < 8; k++) {
        float z = rnd(s) * 2 - 1, a = rnd(s) * 6.2832, z2 = rnd(s) * 2 - 1, a2 = rnd(s) * 6.2832;
        float3 from = float3(sqrt(1 - z * z) * float2(cos(a), sin(a)), z).xzy;
        float3 to = float3(sqrt(1 - z2 * z2) * float2(cos(a2), sin(a2)), z2).xzy * .8 * rnd(s);
        RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
        RayDesc ray;
        ray.Origin = mid + from * r * 1.02;
        ray.Direction = normalize(to - from);
        ray.TMin = 0;
        ray.TMax = r * 2.1;
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, ray);
        WALK(q, pc.f)
        if (q.CommittedStatus() == COMMITTED_NOTHING) continue;
        // Große Netze haben mehrere Zeilen, jede mit einem Teil: Gleiches Netz am gleichen Ort ist dasselbe Ding
        Instance* o = pc.f->instances + q.CommittedInstanceID();
        float3 off = float3(o->m0.w - i->m0.w, o->m1.w - i->m1.w, o->m2.w - i->m2.w);
        if (q.CommittedInstanceID() != row && (o->mesh != i->mesh || dot(off, off) > 1e-6)) continue;
        uint4 t = ray_tri(o, m, q.CommittedPrimitiveIndex());
        n = xform_n(o->m0, o->m1, o->m2, ray_point(o, m, t.x).normal);
        p = ray.Origin + ray.Direction * q.CommittedRayT();
        return true;
    }
    return false;
}
bool on_surface(FxBatch* b, inout uint s, out float3 p, out float3 n) {
    uint row = b->thing - 1;
    Instance* i = pc.f->instances + row;
    Mesh* m = pc.f->meshes + i->mesh;
    if (i->skinned != nullptr && b->tris > i->rt_first) return on_figure(i, m, b->tris - i->rt_first, s, p, n);
    return on_solid(row, i, m, s, p, n);
}
