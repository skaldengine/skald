// Strahlen gegen die Szene: Schatten, und ob ein ausgeschnittenes Blatt getroffen ist.
#pragma once
#include "cluster.slang"
#include "common.slang"
#include "noise.slang"
#include "scene_rays.slang"
#include "scene_rays.slang"
#ifdef OWN
#include "own_rays.slang"
#endif

/// So weit hebt ein Strahl von der gezeichneten Fläche ab. Je Meter Abstand weicht sie bis zu 1 / lod_px vom Modell ab,
/// sein Strahlennetz noch einmal ein wenig, siehe allowed() in res/stream/rays.rs. Sonst läge sie im eigenen Schatten
float lift_at(Frame* f, float dist) { return .0025 + dist * max(.0012, 1 / f->lod_px + .0005); }

/// Trifft der Strahl ein Blatt oder die Luft daneben?
bool solid_at(Frame* f, uint id, uint prim, float2 bc) {
    Instance* i = f->instances + id;
    Mesh* m = f->meshes + i->mesh;
    uint4 t = ray_tri(i, m, prim);
    Material* mt = f->materials + i->materials[t.w];
    if ((mt->flags & M_GLASS) != 0) return false; // siehe through() in glass_light.slang
#ifdef OWN
    if ((mt->flags & M_PIERCED) != 0 && own_open(f, i, m, t, bc)) return false;
#endif
    if ((mt->flags & M_CUT) == 0) return true;
    float2 uv = ray_uv(i, m, t.x) * (1 - bc.x - bc.y) + ray_uv(i, m, t.y) * bc.x + ray_uv(i, m, t.z) * bc.y;
    let level = tex_level(mt->a.base, 512);
    return T2[NonUniformResourceIndex(mt->a.base)].SampleLevel(S_REPEAT, uv * mt->a.tile, level).a > .5;
}

/// Lässt ein Ding, das gleichmäßig durchscheint, diesen Strahl vorbei? So wird auch sein Schatten blasser. Ein Körper
/// wird vorn und hinten getroffen, deshalb die Wurzel. Fast nie gibt es so ein Ding,
/// dann liest hier auch niemand die Tabelle der Dinge
bool slips(Frame* f, uint id, float2 bc) {
    if (f->thin == 0) return false;
    float gone = -f->instances[id].dissolve;
    if (gone <= 0) return false;
    uint s = pcg(asuint(bc.x) + pcg(asuint(bc.y) + f->number));
    return rnd(s) < sqrt(gone);
}
/// Strahl zu Ende führen: Löcher zwischen Blättern zählen nicht als Treffer
#define WALK(q, f) \
    while (q.Proceed()) { \
        if (q.CandidateType() == CANDIDATE_NON_OPAQUE_TRIANGLE \
            && solid_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics()) \
            && !slips(f, q.CandidateInstanceID(), q.CandidateTriangleBarycentrics())) \
            q.CommitNonOpaqueTriangleHit(); \
    }

/// Ist der Weg versperrt? mask: welche Dinge zählen. Endet ein Strahl vor seinem Anfang, oder ist sein Ende keine Zahl,
/// darf die Karte tun, was sie will, bis hin zum Absturz: Das gilt für jeden Strahl
bool shadowed(Frame* f, float3 o, float3 d, float tmin, float tmax, uint mask) {
    if (!(tmax > tmin)) return false;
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
