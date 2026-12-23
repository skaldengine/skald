// Die Karten für den Schutz nachführen: neue Ränder und alles unter bewegten Dingen sofort, das Übrige reihum mit
// einem Strahl von oben.
#include "common.slang"
#include "noise.slang"
#include "rays.slang"
#include "roof.slang"

struct Push {
    Frame* f;
    uint dst;
    uint n; // Zellen je Kante
    float size;
    uint all; // 1 = alles neu
    float2 old; // Mitte im letzten Bild
    float2 now;
    int2 corner; // erste Zelle eines Ausschnitts, der ganz neu wird
    uint2 part; // seine Größe, 0 = die ganze Karte reihum
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void roof_trace(uint3 at: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Air* a = f->air;
    float cell = pc.size / pc.n;
    bool part = pc.part.x > 0;
    if (part && any(at.xy >= pc.part)) return;
    uint2 id = part ? uint2(int2(at.xy) + pc.corner) & (pc.n - 1) : at.xy;
    // Welche Stelle der Welt diese Zelle gerade vertritt: die nächste an der Mitte
    float2 u = (float2(id) + .5) * cell, q = u + round((pc.now - u) / pc.size) * pc.size;
    float2 o = abs(q - pc.old);
    bool fresh = part || pc.all != 0 || max(o.x, o.y) >= pc.size * .5;
    uint turn = (id.x * 5 + id.y * 11 + (id.y >> 2)) & 31;
    if (!fresh && turn != (f->number & 31)) return;
    float3 dir = a->rain_dir;
    float top = f->cam.y + 90;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> r;
    RayDesc d;
    d.Origin = roof_place(a, q, top);
    d.Direction = dir;
    d.TMin = 0;
    d.TMax = 400;
    r.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 32, d);
    // Glas hält den Regen ab, auch wenn Licht hindurchgeht
    while (r.Proceed()) {
        if (r.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        uint id = r.CandidateInstanceID(), prim = r.CandidatePrimitiveIndex();
        Instance* i = f->instances + id;
        Material* m = f->materials + i->materials[(f->meshes + i->mesh)->rt_mat[prim + i->rt_first]];
        if ((m->flags & M_GLASS) != 0 ? m->glass.kind != G_VEIL
                                      : solid_at(f, id, prim, r.CandidateTriangleBarycentrics()))
            r.CommitNonOpaqueTriangleHit();
    }
    float y = r.CommittedStatus() == COMMITTED_NOTHING ? -1e4 : top + dir.y * r.CommittedRayT();
    RW[pc.dst][id] = y;
}
