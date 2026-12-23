// Welche Bildpunkte zeigen Durchsichtiges? Ein Strahl je Punkt in der kleinen Welt. Ergebnis: eine Liste von Kacheln.
#pragma once
#include "cluster.slang"
#include "glass_types.slang"
#include "view.slang"

/// Von wo bis wo der Blick reicht: bis zum ersten Undurchsichtigen, je nach Durchgang vor oder hinter dem Wasser
bool span(Frame* f, int2 px, float2 uv, float3 d, out float lo, out float hi) {
    float c = dot(d, ahead(f));
    float z = T2[pc.s->depth].Load(int3(px, 0)).x;
    lo = 0;
    hi = z > 0 ? f->near / z / c : 2000;
    if (pc.s->water == NONE) return true;
    float w = T2[pc.s->water].Load(int3(px, 0)).x;
    float t = w > 0 ? f->near / w / c : 1e9;
    if (pc.behind != 0) {
        lo = t;
        return t < hi;
    }
    hi = min(hi, t);
    return true;
}

groupshared uint found;

[shader("compute")] [numthreads(8, 8, 1)]
void find(uint3 id: SV_DispatchThreadID, uint3 g: SV_GroupID, uint k: SV_GroupIndex) {
    Frame* f = pc.f;
    if (k == 0) found = 0;
    GroupMemoryBarrierWithGroupSync();
    int2 px = int2(id.xy);
    if (all(float2(px) < f->res)) {
        float near = 0;
        if (all(id.xy >= pc.lo) && all(id.xy < pc.hi)) {
            float2 uv = (float2(px) + .5) * f->res_inv;
            float3 d = ray_dir(f, uv);
            float lo, hi;
            if (span(f, px, uv, d, lo, hi)) {
                RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
                RayDesc r;
                r.Origin = f->cam;
                r.Direction = d;
                r.TMin = lo;
                r.TMax = hi;
                q.TraceRayInline(RaytracingAccelerationStructure(f->clear_world), RAY_FLAG_NONE, 0xff, r);
                while (q.Proceed()) {
                    if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
                    // Gemischtes: der Korken der Flasche steht schon im Bild
                    Instance* i = f->instances + q.CandidateInstanceID();
                    uint mat = ray_tri(i, f->meshes + i->mesh, q.CandidatePrimitiveIndex()).w;
                    if ((f->materials[i->materials[mat]].flags & M_GLASS) != 0)
                        q.CommitNonOpaqueTriangleHit();
                }
                if (q.CommittedStatus() != COMMITTED_NOTHING) near = q.CommittedRayT() * dot(d, ahead(f));
            }
        }
        if (near > 0) InterlockedOr(found, 1);
        // Der erste Durchgang fragt nur, wo etwas ist. Später bleibt stehen, was allein hinter dem Wasser liegt
        if (pc.id == 0)
            RW[pc.s->mask_out][px] = 0;
        else if (near == 0)
            near = -abs(RW[pc.s->near_out][px].x);
        RW[pc.s->near_out][px] = near;
    }
    GroupMemoryBarrierWithGroupSync();
    if (k == 0 && found != 0) {
        uint at;
        InterlockedAdd(pc.s->tiles->args[0], 1, at);
        (&pc.s->tiles->list[0])[at] = g.x | g.y << 16;
    }
}
