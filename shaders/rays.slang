// Strahlen gegen die Szene: Schatten, und ob ein ausgeschnittenes Blatt getroffen ist.
#pragma once
#include "common.slang"

/// Trifft der Strahl ein Blatt oder die Luft daneben?
bool solid_at(Frame* f, uint id, uint prim, float2 bc) {
    Instance* i = f->instances + id;
    Mesh* m = f->meshes + i->mesh;
    uint pr = prim + i->rt_first;
    Material* mt = f->materials + i->materials[m->rt_mat[pr]];
    if ((mt->flags & M_GLASS) != 0) return false; // siehe through() in glass_light.slang
    if ((mt->flags & M_CUT) == 0) return true;
    float2 uv = m->verts[m->rt_idx[pr * 3]].uv * (1 - bc.x - bc.y) + m->verts[m->rt_idx[pr * 3 + 1]].uv * bc.x
        + m->verts[m->rt_idx[pr * 3 + 2]].uv * bc.y;
    let level = tex_level(mt->a.base, 512);
    return T2[NonUniformResourceIndex(mt->a.base)].SampleLevel(S_REPEAT, uv * mt->a.tile, level).a > .5;
}

/// Strahl zu Ende führen: Löcher zwischen Blättern zählen nicht als Treffer
#define WALK(q, f) \
    while (q.Proceed()) { \
        if (q.CandidateType() == CANDIDATE_NON_OPAQUE_TRIANGLE \
            && solid_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics())) \
            q.CommitNonOpaqueTriangleHit(); \
    }

/// Ist der Weg versperrt? mask: welche Dinge zählen
bool shadowed(Frame* f, float3 o, float3 d, float tmin, float tmax, uint mask) {
    if (tmax <= tmin) return false;
    RayQuery<RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = tmin;
    r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, mask, r);
    WALK(q, f)
    return q.CommittedStatus() != COMMITTED_NOTHING;
}
