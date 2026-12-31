#include "common.slang"
#include "noise.slang"
#include "rays.slang"
#include "roof_rule.slang"

struct Push {
    Frame* f;
    uint dst;
    uint n;
    float size;
    uint all;
    float2 old;
    float2 now;
    int2 corner;
    uint2 part;
};
[[vk::push_constant]] Push pc;

struct Rain : IColumn {
    Frame* f;
    float2 q;
    Met below(float y, bool plants) {
        RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> r;
        RayDesc d;
        d.Origin = roof_place(f->air, q, y);
        d.Direction = f->air->rain_dir;
        d.TMin = 0;
        d.TMax = 400;
        r.TraceRayInline(TLAS[0], RAY_FLAG_NONE, plants ? 32 : 8, d);
        while (r.Proceed()) {
            if (r.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
            uint id = r.CandidateInstanceID(), prim = r.CandidatePrimitiveIndex();
            Instance* i = f->instances + id;
            Material* m = f->materials + i->materials[ray_tri(i, f->meshes + i->mesh, prim).w];
            if ((m->flags & M_GLASS) != 0 ? m->glass.kind != G_VEIL
                                          : solid_at(f, id, prim, r.CandidateTriangleBarycentrics()))
                r.CommitNonOpaqueTriangleHit();
        }
        if (r.CommittedStatus() == COMMITTED_NOTHING) return { NOTHING };
        uint flags = f->instances[r.CommittedInstanceID()].flags;
        return { d.Origin.y + d.Direction.y * r.CommittedRayT(), (flags & I_WIND) != 0, r.CommittedTriangleFrontFace(),
            (flags & I_TERRAIN) != 0 };
    }
}

[shader("compute")] [numthreads(8, 8, 1)]
void roof_trace(uint3 at: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Air* a = f->air;
    float cell = pc.size / pc.n;
    bool part = pc.part.x > 0;
    if (part && any(at.xy >= pc.part)) return;
    uint2 id = part ? uint2(int2(at.xy) + pc.corner) & (pc.n - 1) : at.xy;
    float2 u = (float2(id) + .5) * cell, q = u + round((pc.now - u) / pc.size) * pc.size;
    float2 o = abs(q - pc.old);
    bool fresh = part || pc.all != 0 || max(o.x, o.y) >= pc.size * .5;
    uint turn = (id.x * 5 + id.y * 11 + (id.y >> 2)) & 31;
    if (!fresh && turn != (f->number & 31)) return;
    Rain rain = { f, q };
    RW[pc.dst][id] = roof_of(rain, f->cam.y + 90);
}
