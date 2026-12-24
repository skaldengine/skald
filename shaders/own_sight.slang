// Strahlen, die ein Shader des Spiels selbst losschickt, siehe „Rays of your own“ in docs/en/shaders.md. Nur in
// Schritten über das Bild und in Rechenschritten: Materialien ruft schon jeder Strahl, dort käme keiner ans Ende.
#pragma once
#include "cluster.slang"
#include "land_types.slang"
#include "rays.slang"

namespace own {
/// Was ein Strahl trifft
struct Hit {
    bool any; // false: Der Weg ist frei
    float distance; // in Metern. Ohne Treffer so weit, wie der Strahl reichte
    float3 world;
    float3 normal; // der Fläche, zeigt gegen den Strahl
    float3 color; // im Mittel, ohne Licht
};
}

/// Taugt das als Strahl? Mit etwas, das keine Zahl ist, darf die Karte tun, was sie will
bool own_aimed(float3 from, inout float3 dir, inout float far) {
    float l = length(dir);
    far = min(far, 2000);
    if (!(l > 1e-6) || !(far > .001) || !all(isfinite(from)) || !isfinite(l)) return false;
    dir /= l;
    return true;
}
own::Hit own_look(Frame* f, float3 from, float3 dir, float far) {
    own::Hit h;
    h.any = false;
    h.distance = 0;
    h.world = from;
    h.normal = h.color = 0;
    if (!own_aimed(from, dir, far)) return h;
    h.distance = far;
    h.world = from + dir * far;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = from;
    r.Direction = dir;
    r.TMin = .0005;
    r.TMax = far;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 0x3, r);
    WALK(q, f)
    if (q.CommittedStatus() == COMMITTED_NOTHING) return h;
    Instance* i = f->instances + q.CommittedInstanceID();
    Mesh* m = f->meshes + i->mesh;
    uint4 t = ray_tri(i, m, q.CommittedPrimitiveIndex());
    float2 bc = q.CommittedTriangleBarycentrics();
    float3 w = float3(1 - bc.x - bc.y, bc);
    float3 n;
    uint slot = t.w;
    bool land = (i->flags & I_LAND) != 0;
    if (i->skinned != nullptr)
        n = unpack_n(i->skinned[t.x].normal) * w.x + unpack_n(i->skinned[t.y].normal) * w.y
            + unpack_n(i->skinned[t.z].normal) * w.z;
    else {
        Point a = ray_point(i, m, t.x);
        n = a.normal * w.x + ray_point(i, m, t.y).normal * w.y + ray_point(i, m, t.z).normal * w.z;
        if (land) slot = land_first(a.color);
    }
    n = xform_n(i->m0, i->m1, i->m2, n);
    h.any = true;
    h.distance = q.CommittedRayT();
    h.world = from + dir * h.distance;
    h.normal = dot(n, dir) > 0 ? -n : n;
    float3 c = f->materials[i->materials[slot]].mean;
    h.color = land ? c : lerp(c, c * i->tint.rgb, i->tint.a);
    return h;
}
/// Steht nichts dazwischen?
bool own_free(Frame* f, float3 from, float3 to) {
    float3 d = to - from;
    float far = length(d);
    if (!own_aimed(from, d, far)) return true;
    return !shadowed(f, from, d, .0005, far - .001, 1);
}
/// Für Rechenschritte: Sie laufen vor dem neuen Bild und fühlen die Welt des letzten, deren Dinge heute eine andere
/// Nummer haben können. Deshalb zählt nur der Abstand, und Laub gilt als voll. -1: nichts getroffen
float own_feel(float3 from, float3 dir, float far) {
    if (!own_aimed(from, dir, far)) return -1;
    RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = from;
    r.Direction = dir;
    r.TMin = .0005;
    r.TMax = far;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, r);
    q.Proceed();
    return q.CommittedStatus() == COMMITTED_NOTHING ? -1 : q.CommittedRayT();
}
