#pragma once
#include "cluster.slang"
#include "glass_ties.slang"
#include "glass_types.slang"
#include "glass_unseen.slang"
#include "view.slang"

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

bool maybe(Frame* f, uint2 tile) {
    if (!saves(f, T_GLASS_GRID)) return true;
    uint2 a = min(uint2(float2(tile * 8) * 64 * f->res_inv), uint2(63));
    uint2 b = min(uint2(float2(tile * 8 + 7) * 64 * f->res_inv), uint2(63));
    for (uint y = a.y; y <= b.y; y++)
        for (uint x = a.x; x <= b.x; x++)
            if ((pc.s->grid[y * 2 + (x >> 5)] >> (x & 31) & 1) != 0) return true;
    return false;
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
        if (all(id.xy >= pc.lo) && all(id.xy < pc.hi) && maybe(f, g.xy)) {
            float2 uv = (float2(px) + .5) * f->res_inv;
            float3 d = ray_dir(f, uv);
            float lo, hi;
            bool look = span(f, px, uv, d, lo, hi), ask = saves(f, T_GLASS_UNSEEN);
            float from = lo;
            Ties ties = {};
            [loop] for (uint n = 0; n < 4 && look && lo <= hi; n++) {
                look = false;
                RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
                RayDesc r;
                r.Origin = f->cam;
                r.Direction = d;
                r.TMin = lo;
                r.TMax = hi;
                q.TraceRayInline(RaytracingAccelerationStructure(f->clear_world), RAY_FLAG_NONE, SHOWN, r);
                while (q.Proceed()) {
                    if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
                    uint id = q.CandidateInstanceID(), prim = q.CandidatePrimitiveIndex();
                    Instance* i = f->instances + id;
                    if (q.CandidateTriangleRayT() < ties.until
                        && ties.counted(id, prim, q.CandidateTriangleFrontFace(), q.CandidateTriangleBarycentrics()))
                        continue;
                    uint mat = ray_tri(i, f->meshes + i->mesh, prim).w;
                    if ((f->materials[i->materials[mat]].flags & M_GLASS) != 0)
                        q.CommitNonOpaqueTriangleHit();
                }
                if (q.CommittedStatus() == COMMITTED_NOTHING) break;
                float t = q.CommittedRayT();
                look = ask && n < 3
                    && unseen(f, q.CommittedInstanceID(), q.CommittedPrimitiveIndex(),
                        q.CommittedTriangleBarycentrics(), f->cam, d, t, hi);
                if (!look) near = t * dot(d, ahead(f));
                ties.count(q.CommittedInstanceID(), q.CommittedPrimitiveIndex(), q.CommittedTriangleFrontFace(),
                    t < ties.until);
                lo = max(from, t - gap_at(t));
                ties.until = t + gap_at(t);
            }
        }
        if (near > 0) InterlockedOr(found, 1);
        if (pc.id == 0)
            RW[pc.s->mask_out][px] = 0;
        else if (near == 0)
            near = -abs(rw_load(pc.s->near_out, px).x);
        RW[pc.s->near_out][px] = near;
    }
    GroupMemoryBarrierWithGroupSync();
    if (k == 0 && found != 0) {
        uint at;
        InterlockedAdd(pc.s->tiles->args[0], 1, at);
        (&pc.s->tiles->list[0])[at] = g.x | g.y << 16;
    }
}
