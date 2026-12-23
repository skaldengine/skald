// Die Karten des Bodens nachführen: neue Ränder sofort, das Übrige reihum mit einem Strahl von oben.
#include "contact_map.slang"
#include "math.slang"
#include "noise.slang"

struct Push {
    Frame* f;
    uint height;
    uint color;
    uint tilt;
    uint n; // Zellen je Kante
    float size;
    uint all; // 1 = alles neu
    float2 old; // Mitte im letzten Bild
    float2 now;
};
[[vk::push_constant]] Push pc;

static const uint GROUND = 64; // so meldet world.rs das Gelände an
static const uint THINGS = 8; // alles Feste außer Figuren und Pflanzen
static const float AROUND = .55; // so weit wirkt ein Stein auf den Boden neben sich, in Metern

/// Wie nah das Nächste steht, das nicht selbst Boden ist: sechs kurze Strahlen knapp über dem Boden
float nearby(Frame* f, float3 p, float3 n, float turn) {
    float best = 0;
    for (int k = 0; k < 6; k++) {
        float a = (k + turn) * 1.04719755;
        float3 d = float3(cos(a), 0, sin(a));
        RayDesc r;
        r.Origin = p + float3(0, .10, 0);
        r.Direction = normalize(d - n * dot(d, n));
        r.TMin = 0;
        r.TMax = AROUND;
        RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, THINGS, r);
        q.Proceed();
        if (q.CommittedStatus() == COMMITTED_NOTHING) continue;
        if ((f->instances[q.CommittedInstanceID()].flags & I_TERRAIN) != 0) continue;
        best = max(best, 1 - q.CommittedRayT() / AROUND);
    }
    return best;
}

[shader("compute")] [numthreads(8, 8, 1)]
void contact_trace(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    float cell = pc.size / pc.n;
    // Welche Stelle der Welt diese Zelle gerade vertritt: die nächste an der Mitte
    float2 u = (float2(id.xy) + .5) * cell, xz = u + round((pc.now - u) / pc.size) * pc.size;
    float2 o = abs(xz - pc.old);
    bool fresh = pc.all != 0 || max(o.x, o.y) >= pc.size * .5;
    uint turn = (id.x * 5 + id.y * 11 + (id.y >> 2)) & 63;
    if (!fresh && turn != (f->number & 63)) return;
    // Liegen mehrere Böden übereinander, etwa ein Gang im Berg, zählt der in Höhe der Kamera
    float want = f->cam.y - 1.6, top = f->cam.y + 120, best = 1e9;
    float3 at = float3(xz.x, NO_GROUND, xz.y), n = float3(0, 1, 0);
    float4 color = 0;
    uint mat = 0;
    RayDesc d;
    d.Origin = float3(xz.x, top, xz.y);
    d.Direction = float3(0, -1, 0);
    d.TMin = 0;
    d.TMax = 400;
    RayQuery<RAY_FLAG_FORCE_NON_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, GROUND, d);
    while (q.Proceed()) {
        float y = top - q.CandidateTriangleRayT();
        if (abs(y - want) >= best) continue;
        Instance* i = f->instances + q.CandidateInstanceID();
        Mesh* m = f->meshes + i->mesh;
        uint pr = q.CandidatePrimitiveIndex() + i->rt_first;
        if ((i->flags & I_LAND) != 0) continue; // seine Ecken tragen keine Farbe
        uint id_m = i->materials[m->rt_mat[pr]];
        if ((f->materials[id_m].flags & M_TERRAIN) == 0) continue;
        float2 bc = q.CandidateTriangleBarycentrics();
        float3 w = float3(1 - bc.x - bc.y, bc);
        Vertex* a = m->verts + m->rt_idx[pr * 3];
        Vertex* b = m->verts + m->rt_idx[pr * 3 + 1];
        Vertex* c = m->verts + m->rt_idx[pr * 3 + 2];
        best = abs(y - want);
        // Das Strahlennetz liegt um seinen Fehler tiefer, siehe world.rs
        at.y = y + m->rt_error;
        n = xform_n(i->m0, i->m1, i->m2,
            unpack_n(a->normal) * w.x + unpack_n(b->normal) * w.y + unpack_n(c->normal) * w.z);
        color = unpack_u8(a->color) * w.x + unpack_u8(b->color) * w.y + unpack_u8(c->color) * w.z;
        mat = id_m;
    }
    if (n.y < 0) n = -n;
    float near = at.y > NO_GROUND && cell < .2 ? nearby(f, at, n, hash1(id.x * 13.7 + id.y * 7.1)) : 0;
    RW[pc.height][id.xy] = float4(at.y, near, 0, 0);
    RW[pc.color][id.xy] = color;
    RW[pc.tilt][id.xy] = float4(n.xz * .5 + .5, float2(mat & 255, mat >> 8) / 255);
}
