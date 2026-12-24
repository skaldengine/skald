// Strahlen für Haut und Haar: Schatten der Lampen ohne ihren Glanz, Licht durch dünne Stellen, Umgebung.
#pragma once
#include "cloud_shade.slang"
#include "face_light.slang"
#include "trace.slang"

/// Ist der Weg versperrt? Durch Haare kommt ein Teil des Lichts
bool blocked(Frame* f, float3 o, float3 d, float tmax, inout uint s) {
    if (!(tmax > .0005)) return false;
    RayQuery<RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = .0005;
    r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, r);
    while (q.Proceed()) {
        if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        uint id = q.CandidateInstanceID(), pr = q.CandidatePrimitiveIndex();
        Instance* i = f->instances + id;
        uint m = i->materials[ray_tri(i, f->meshes + i->mesh, pr).w];
        if ((f->materials[m].flags & M_HAIR) != 0 && rnd(s) < .55) continue;
        float2 bc = q.CandidateTriangleBarycentrics();
        if (solid_at(f, id, pr, bc) && !slips(f, id, bc)) q.CommitNonOpaqueTriangleHit();
    }
    return q.CommittedStatus() != COMMITTED_NOTHING;
}

/// Wie viel Licht aus Richtung d durch die Haut bis zu diesem Punkt dringt
float3 behind(Frame* f, float3 p, float3 n, float3 d, float tmax, inout uint s) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_CULL_NON_OPAQUE> q;
    RayDesc r;
    r.Origin = p - n * .0012;
    r.Direction = d;
    r.TMin = .0002;
    r.TMax = .022;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, r);
    q.Proceed();
    if (q.CommittedStatus() == COMMITTED_NOTHING) return 0;
    float t = q.CommittedRayT();
    return blocked(f, r.Origin + d * (t + .0015), d, tmax, s) ? float3(0) : through_skin(t * 1000 + 1.2);
}

/// Eine Lampe auswählen. e: ihr Licht mit Gewicht, hochgerechnet auf alle
bool choose(Frame* f, float3 p, float3 n, float wrap, float2 u, inout uint s, out float3 dir, out float tmax,
    out float3 e) {
    float sum = 0, best = 1;
    uint id = 0;
    e = 0;
    dir = 0;
    tmax = 0;
    Cell near = cell_at(f, p);
    for (uint k = 0; k < near.n; k++) {
        float3 d;
        float di;
        float3 c = lamp(f, near.at + k, p, d, di);
        c *= share(n, d, wrap);
        float g = lum(c);
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            id = f->lamps->entries[near.at + k].light & 0xffff;
            best = g;
            e = c;
        }
    }
    if (sum <= 0) return false;
    e *= sum / best;
    Light l = f->lights[id];
    Ray2Lamp r = to_lamp(l, p, u);
    dir = r.dir;
    tmax = (l.flags & LF_BARE) != 0 ? 0 : r.free;
    return true;
}

struct FaceRays {
    float3 diff, lit;
    float sun, hit;
};
/// diff: Licht der Umgebung und durch die Haut, lit: Lampen mit Schatten, siehe arrives() in face_light.slang
/// away: so weit sollen die Strahlen mindestens von der Fläche weg beginnen, siehe Instance.lift
FaceRays face_rays(Frame* f, uint2 px, float3 p, float3 n, float4 mt, bool hair, float away, bool gi,
    inout uint s) {
    FaceRays o = {};
    float dist = length(f->cam - p);
    float lift = max(hair ? .004 : .0012 + dist * max(.0008, 1 / f->lod_px), away);
    float3 at = p + n * lift, dir, e;
    float tmax;
    float2 u = blue2(f, px, 0);
    float3 t, b;
    basis(f->sun_dir, t, b);
    float r = sqrt(u.x) * f->sun_radius, k = 2 * PI * u.y;
    float3 ds = normalize(f->sun_dir + t * r * cos(k) + b * r * sin(k));
    // Unter einem berechneten Himmel werfen auch ferne Berge Schatten
    float far = (f->air->on & AIR_SKY) != 0 ? 7000 : 300;
    float through = cloud_shade(f, p);
    if (!sunny(f, through)) o.sun = 0;
    else if (hair || dot(n, f->sun_dir) > 0)
        o.sun = blocked(f, hair ? p + ds * lift : at, ds, far, s) ? 0 : 1;
    else if (mt.z > .1)
        o.sun = behind(f, p, n, ds, far, s).r * mt.z;
    o.sun *= through;
    if (choose(f, p, n, hair ? WRAP_HAIR : WRAP_SKIN, blue2(f, px, 1), s, dir, tmax, e)
        && !blocked(f, hair ? p + dir * lift : at, dir, tmax, s))
        o.lit = e;
    if (!hair && mt.z > .1 && choose(f, p, -n, .3, blue2(f, px, 3), s, dir, tmax, e))
        o.diff += e * behind(f, p, n, dir, tmax, s) * mt.z / PI;
    if (gi) {
        float3 d = cosine_dir(n, blue2(f, px, 2));
        Hit h;
        float3 c = trace_lit(f, hair ? p + d * lift : at, d, 60, .08, 0, false, s, h);
        o.diff += limit(h.sky ? sky_map(f, d, 1) : c, f, 12);
        o.hit = h.t;
    } else
        o.diff += ambient_at(f, p, n);
    return o;
}
