#include "common.slang"
#include "noise.slang"
#include "rays.slang"
#include "roof.slang"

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

static const float NOTHING = -1e4;
static const float THICK = .4;
static const float ROOM = 1.2;

float fall(Frame* f, float3 from, uint mask, out bool plant) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> r;
    RayDesc d;
    d.Origin = from;
    d.Direction = f->air->rain_dir;
    d.TMin = 0;
    d.TMax = 400;
    r.TraceRayInline(TLAS[0], RAY_FLAG_NONE, mask, d);
    while (r.Proceed()) {
        if (r.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        uint id = r.CandidateInstanceID(), prim = r.CandidatePrimitiveIndex();
        Instance* i = f->instances + id;
        Material* m = f->materials + i->materials[ray_tri(i, f->meshes + i->mesh, prim).w];
        if ((m->flags & M_GLASS) != 0 ? m->glass.kind != G_VEIL
                                      : solid_at(f, id, prim, r.CandidateTriangleBarycentrics()))
            r.CommitNonOpaqueTriangleHit();
    }
    plant = false;
    if (r.CommittedStatus() == COMMITTED_NOTHING) return NOTHING;
    plant = (f->instances[r.CommittedInstanceID()].flags & I_WIND) != 0;
    return from.y + d.Direction.y * r.CommittedRayT();
}
float roof_below(Frame* f, float2 q, float y) {
    bool plant;
    float roof = fall(f, roof_place(f->air, q, y), 8, plant);
    if (roof <= NOTHING) return NOTHING;
    float under = fall(f, roof_place(f->air, q, roof - THICK), 8, plant);
    return under > NOTHING && roof - THICK - under > ROOM ? roof : NOTHING;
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
    bool plant;
    float y = fall(f, roof_place(a, q, f->cam.y + 90), 32, plant);
    if (plant) {
        float roof = roof_below(f, q, y);
        if (roof > NOTHING) {
            y = roof;
            plant = false;
        }
    }
    RW[pc.dst][id] = marked_plant(y, plant);
}
