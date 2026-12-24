// Ein Teilchen bewegen: Schwere, Wind, Wirbel, Luftwiderstand, dann der Zusammenstoß mit der Welt.
#pragma once
#include "effect_force.slang"
#include "effect_types.slang"
#include "ground_maps.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"

/// Wirbel in der Luft, in m/s
float3 swirl(FxKind* k, float3 p, float t) {
    float3 q = (p - pc.f->origin) * k->swirl_scale + float3(0, -t, t * .37) * k->swirl_speed;
    float3 a = float3(vnoise(q), vnoise(q + 31.7), vnoise(q + 67.3)) - .5;
    float3 b = float3(vnoise(q * 2.7 + 11), vnoise(q * 2.7 + 47.1), vnoise(q * 2.7 + 83.9)) - .5;
    return (a * 2.6 + b * 1.2) * k->swirl;
}
/// Füße, Leiber, Klingen und Druckwellen, die Luft vor sich herschieben
float3 stirred(float3 p, float age) {
    float3 v = blown(p, age);
    for (uint i = 0; i < pc.f->treads_n; i++) {
        Tread t = pc.f->treads[i];
        float3 d = p - t.pos;
        float r = t.radius * 1.6 + .2, w = saturate(1 - dot(d, d) / (r * r));
        v += w * w * (t.vel * .7 + normalize(d + float3(0, .05, 0)) * length(t.vel) * .35);
    }
    return v;
}
/// Fläche voraus suchen. Sie gilt für die nächsten Bilder, ein Strahl je Bild wäre zu teuer
void look_ahead(inout Part p, float3 dir, float reach) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = p.pos - dir * .02;
    r.Direction = dir;
    r.TMin = 0;
    r.TMax = reach + .02;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, r);
    WALK(q, pc.f)
    p.flags &= ~P_PLANE;
    if (q.CommittedStatus() == COMMITTED_NOTHING) return;
    Instance* i = pc.f->instances + q.CommittedInstanceID();
    Mesh* m = pc.f->meshes + i->mesh;
    uint4 t = ray_tri(i, m, q.CommittedPrimitiveIndex());
    float3 n;
    if (i->skinned != nullptr) {
        n = unpack_n(i->skinned[t.x].normal);
    } else {
        Point a = ray_point(i, m, t.x);
        n = cross(ray_point(i, m, t.y).pos - a.pos, ray_point(i, m, t.z).pos - a.pos);
        n = dot(n, n) > 1e-14 ? normalize(n) : a.normal;
    }
    n = xform_n(i->m0, i->m1, i->m2, n);
    if (dot(n, dir) > 0) n = -n;
    p.flags |= P_PLANE;
    p.plane_n = pack_n(n);
    p.plane_d = dot(n, r.Origin + dir * q.CommittedRayT());
}
/// Meldet einen Aufprall oder ein Ende: je Quelle des Folgeeffekts ein Eintrag
void tell(Part p, FxKind* k, float3 n, uint i) {
    uint e;
    InterlockedAdd(pc.count->events, k->childs, e);
    FxEvent v;
    v.pos = p.pos + n * .01;
    v.n = n;
    v.seed = pcg(i * 911 + pcg(uint(p.age * 7919) + pc.f->number));
    for (uint c = 0; c < k->childs && e + c < EVENTS; c++) {
        v.model = k->child + c;
        v.seed = pcg(v.seed);
        pc.events[e + c] = v;
    }
}
/// Aufprall auf die gemerkte Fläche
void meet(inout Part p, FxKind* k, float size, uint i) {
    if ((p.flags & P_PLANE) == 0) return;
    float3 n = unpack_n(p.plane_n);
    float off = k->look == L_SMOKE ? size * .3 : k->look == L_LEAF || k->look == L_COIN ? .006 : size * .5;
    float gap = dot(n, p.pos) - p.plane_d - off;
    if (gap > 0) return;
    // Weit dahinter: Die Fläche war kleiner, als es schien
    if (gap < -.6) {
        p.flags &= ~P_PLANE;
        return;
    }
    p.pos -= n * gap;
    uint hit = k->flags & HIT;
    float vn = dot(p.vel, n);
    if (vn < 0) {
        float3 along = p.vel - n * vn;
        if (hit == HIT_BOUNCE) {
            uint s = pcg(i + uint(p.age * 6007));
            float3 rough = (float3(rnd(s), rnd(s), rnd(s)) - .5) * -vn * .5;
            p.vel = along * .55 + n * -vn * k->bounce + rough * k->bounce;
            if (-vn < .5 && n.y > .5) p.flags |= P_REST;
        } else if (hit == HIT_SLIDE)
            p.vel = along * .9;
        else if (hit == HIT_LAND) {
            p.vel = 0;
            if (n.y > .35) p.flags |= P_REST;
        }
    }
    if ((k->flags & FX_CHILD_HIT) != 0 && (p.flags & P_HIT) == 0) tell(p, k, n, i);
    p.flags |= P_HIT;
    if (hit == HIT_DIE) p.age = p.life;
}
/// Wasser: untergehen, vergehen oder mit der Strömung treiben
void wade(inout Part p, FxKind* k, float dt, uint i) {
    float y = water_at(pc.f, p.pos.xz);
    if (y < -9000 || p.pos.y > y + .01) return;
    if ((p.flags & P_HIT) == 0) {
        if ((k->flags & FX_CHILD_HIT) != 0) tell(p, k, float3(0, 1, 0), i);
        p.flags |= P_HIT;
    }
    if ((k->flags & FX_FLOATS) == 0) {
        if (p.pos.y < y - .02) p.age = p.life;
        return;
    }
    float2 v = 0;
    if (pc.flow != NONE)
        v = T2[pc.flow].SampleLevel(S_LINEAR, (p.pos.xz - pc.f->water_area.xy) * pc.f->water_area.z, 0).xy;
    p.pos.y = y + .008;
    p.vel = lerp(p.vel, float3(v.x, 0, v.y), saturate(dt * 5));
    p.flags &= ~(P_REST | P_PLANE);
}
/// Ein Zeitschritt. now: Uhrzeit für die Wirbel, scan: jetzt nach Flächen sehen
void live(inout Part p, FxKind* k, float dt, float now, bool scan, uint i) {
    p.age += dt;
    float size = p.size * size_over(k, p.age / p.life);
    if ((p.flags & P_REST) != 0) {
        // Aufgewirbelt wird nur Leichtes
        if (k->wind > .2) {
            float3 v = stirred(p.pos, p.age);
            if (dot(v, v) > .5) {
                p.vel = v * k->wind + float3(0, length(v) * .4, 0);
                p.flags &= ~(P_REST | P_PLANE | P_HIT);
            }
        }
        return;
    }
    float3 air = pc.wind * k->wind;
    if (k->swirl > 0) air += swirl(k, p.pos, now);
    if (k->wind > 0 && pc.f->treads_n + pc.world->gusts_n > 0) air += stirred(p.pos, p.age) * min(k->wind, 1);
    if (k->wind > 0 && pc.world->flows_n > 0) {
        float inside;
        float3 v = flow_air(pc.world->flows, pc.world->flows_n, p.pos, inside);
        air = lerp(air, v, inside * saturate(k->wind * 1.5));
    }
    p.vel.y -= k->gravity * dt;
    if (home_of(p) > 0) drawn_in(p, k, pc.world->homes + home_of(p), dt);
    p.vel = lerp(air, p.vel, exp(-k->drag * dt));
    if ((k->flags & HIT) != 0) {
        float l = length(p.vel);
        // Das Bild sieht jedes Teilchen jedes achte Mal nach, so weit muss der Blick reichen
        if (scan) look_ahead(p, l > .05 ? p.vel / l : float3(0, -1, 0), l * max(dt, .017) * 10 + size + .05);
    }
    p.pos += p.vel * dt;
    if ((k->flags & HIT) != 0) meet(p, k, size, i);
    if ((k->flags & FX_WATER) != 0 && pc.f->water_map != NONE) wade(p, k, dt, i);
}
