// Der Lebenslauf: Plätze verteilen, Teilchen bewegen, neue und ihre Kinder in die Welt setzen.
#pragma once
#include "effect_move.slang"
#include "effect_origin.slang"
#include "effect_trail.slang"
#include "land_types.slang"

/// Nur beim ersten Mal und nach einem Wechsel der Welt: Alle Plätze sind frei
[shader("compute")] [numthreads(64, 1, 1)]
void fx_reset(uint3 id: SV_DispatchThreadID) {
    if (id.x < pc.cap) pc.lists[id.x] = pc.cap - 1 - id.x;
    if (id.x > 0) return;
    pc.count->free_n = int(pc.cap);
    pc.count->alive[0] = 0;
    pc.count->alive[1] = 0;
    pc.count->trail_next = 0;
}
/// Aufruf für den nächsten Schritt schreiben
[shader("compute")] [numthreads(1, 1, 1)]
void fx_begin() {
    pc.count->step_args = uint3((pc.count->alive[pc.at] + 63) / 64, 1, 1);
    pc.count->alive[1 - pc.at] = 0;
    pc.count->events = 0;
    pc.count->trail_verts = 0;
    pc.count->trail_rest = uint3(1, 0, 0);
}
/// Platz wieder frei
void give(uint i) {
    int e;
    InterlockedAdd(pc.count->free_n, 1, e);
    pc.lists[e] = i;
}
void keep(uint i) {
    uint k;
    InterlockedAdd(pc.count->alive[1 - pc.at], 1, k);
    pc.lists[pc.cap * (2 - pc.at) + k] = i;
}
[shader("compute")] [numthreads(64, 1, 1)]
void fx_step(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count->alive[pc.at]) return;
    uint i = pc.lists[pc.cap * (1 + pc.at) + id.x];
    Part p = pc.parts[i];
    FxKind* k = kind_of(p);
    p.pos += pc.shift;
    if ((p.flags & P_PLANE) != 0) p.plane_d += dot(unpack_n(p.plane_n), pc.shift);
    if (home_of(p) > 0 && k->follow > 0) carry(p, k, pc.world->homes + home_of(p));
    // Was seit dem letzten Bild ungesehen verging, wird in Schritten nachgeholt
    uint n = clamp(uint(ceil(pc.dt * 28)), 1u, 40u);
    float dt = pc.dt / n;
    for (uint s = 0; s < n && p.age < p.life; s++) {
        bool scan = n > 1 || ((i + pc.f->number) & 7) == 0;
        live(p, k, dt, pc.f->time - pc.dt + dt * (s + 1), scan, i);
    }
    if (p.age >= p.life) {
        if ((k->flags & FX_CHILD_END) != 0) tell(p, k, float3(0, 1, 0), i);
        give(i);
        return;
    }
    if (k->trail > 0) trace_on(p, k, i);
    pc.parts[i] = p;
    keep(i);
}

/// Freien Platz nehmen, false: alles voll
bool take(out uint i) {
    int e;
    i = 0;
    InterlockedAdd(pc.count->free_n, -1, e);
    if (e <= 0) {
        InterlockedAdd(pc.count->free_n, 1);
        return false;
    }
    i = pc.lists[e - 1];
    return true;
}
float3 ball(inout uint s) {
    float z = rnd(s) * 2 - 1, a = rnd(s) * 6.2832, r = sqrt(max(1 - z * z, 0));
    return float3(r * cos(a), z, r * sin(a)) * pow(rnd(s), 1.0 / 3);
}
/// Mittlere Farbe des Bodens unter p, sonst grau
float3 ground_color(float3 p) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = p + float3(0, .3, 0);
    r.Direction = float3(0, -1, 0);
    r.TMin = 0;
    r.TMax = 4;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 1, r);
    WALK(q, pc.f)
    if (q.CommittedStatus() == COMMITTED_NOTHING) return .25;
    Instance* i = pc.f->instances + q.CommittedInstanceID();
    Mesh* m = pc.f->meshes + i->mesh;
    uint4 tri = ray_tri(i, m, q.CommittedPrimitiveIndex());
    // Eine Landschaft hat keine Farbe je Ding, dort stehen andere Zahlen
    bool land = (i->flags & I_LAND) != 0;
    Material* t = pc.f->materials + i->materials[land ? land_first(ray_point(i, m, tri.x).color) : tri.w];
    float3 c = t->mean;
    if ((t->flags & M_TERRAIN) != 0 && i->snow > .5) c = float3(.8, .84, .9);
    return land ? c : lerp(c, c * i->tint.rgb, i->tint.a);
}
/// Aus einem Stoß wird Teilchen Nummer j. at: Ort, rot: Drehung des Stoßes
void born(FxBatch* b, float3 at, float4 rot, uint j, uint seed) {
    uint s = pcg(seed + pcg(j * 7919 + 13));
    FxKind* k = pc.kinds + b->kind;
    Part p = {};
    float back = rnd(s);
    float3 o = b->shape == 0 ? float3(rnd(s), rnd(s), rnd(s)) * 2 - 1 : ball(s);
    if (b->shape == 2) {
        float a = rnd(s) * 6.2832;
        o = float3(cos(a), rnd(s) * 2 - 1, sin(a));
    }
    float3 from = o * b->area;
    float3 v = b->vel * lerp(.72, 1.22, rnd(s)) + ball(s) * b->spread;
    if (b->outward != 0 && b->thing == 0) {
        // Beginnen alle an einem Punkt, zeigt ihr Zufall, wo außen ist
        float3 away = dot(from, from) > 1e-10 ? from : o;
        v += normalize(away + 1e-6) * b->outward * lerp(.5, 1.2, rnd(s));
    }
    p.pos = at + turned(rot, from) - b->step * back;
    p.vel = turned(rot, v);
    if (b->shape >= 3 && b->thing > 0) {
        float3 n;
        if (!on_surface(b, s, p.pos, n)) return;
        // Nur ein Teil davon brennt: Was daneben läge, entsteht nicht, also bleibt es überall gleich dicht
        if (b->shape == 4 && distance(p.pos, b->pos) > b->area.x) return;
        p.vel += n * b->outward * lerp(.5, 1.2, rnd(s));
    }
    // Erst jetzt: Gäbe es den Platz zurück, während andere einen nehmen, bekämen zwei denselben
    uint i;
    if (!take(i)) return;
    p.life = lerp(b->life.x, b->life.y, rnd(s));
    float z = rnd(s);
    p.size = lerp(b->size.x, b->size.y, z * z);
    p.turn = rnd(s) * 6.2832;
    p.kind = b->kind | b->home << 16;
    if (lies(k->look)) lay(p, rot);
    float4 c = b->tint;
    if (k->palette_n > 0) c.rgb *= half4_of(k->palette[min(uint(rnd(s) * k->palette_n), 5u)]).rgb;
    if (k->ground > 0) c.rgb *= lerp(float3(1), ground_color(at) * 1.35, k->ground);
    p.tint = to_half4(c);
    // Entstanden, bevor es dieses Bild gab: nachholen
    float late = b->age + back * b->span;
    if (late > .001) {
        uint n = clamp(uint(ceil(late * 24)), 1u, 48u);
        float dt = late / n;
        for (uint q = 0; q < n && p.age < p.life; q++) live(p, k, dt, pc.f->time - late + dt * (q + 1), true, i);
    } else if ((k->flags & HIT) != 0)
        look_ahead(p, normalize(p.vel + float3(0, -1e-3, 0)), length(p.vel) * .2 + p.size + .05);
    if (k->trail > 0) trace_from(p, i);
    pc.parts[i] = p;
    keep(i);
}
[shader("compute")] [numthreads(64, 1, 1)]
void fx_spawn(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.n) return;
    // Letzter Stoß, der nicht hinter diesem Teilchen beginnt
    uint a = 0, z = pc.batches_n;
    while (z - a > 1) {
        uint m = (a + z) / 2;
        if (pc.batches[m].first <= id.x)
            a = m;
        else
            z = m;
    }
    FxBatch* b = pc.batches + a;
    born(b, b->pos, b->rot, id.x - b->first, b->seed);
}
[shader("compute")] [numthreads(1, 1, 1)]
void fx_more() { pc.count->child_args = uint3((min(pc.count->events, EVENTS) + 15) / 16, 1, 1); }
/// Kinder fliegen von der Fläche weg, die ihr Vorgänger getroffen hat
[shader("compute")] [numthreads(16, 1, 1)]
void fx_children(uint3 id: SV_DispatchThreadID) {
    if (id.x >= min(pc.count->events, EVENTS)) return;
    FxEvent e = pc.events[id.x];
    FxBatch* b = pc.world->models + e.model;
    // Unter einer Decke gibt es keine kürzeste Drehung, da hilft nur eine halbe
    float4 r = float4(1, 0, 0, 0);
    if (e.n.y > -.9999) r = normalize(float4(cross(float3(0, 1, 0), e.n), 1 + e.n.y));
    for (uint j = 0; j < min(b->count, 24u); j++) born(b, e.pos, r, j, e.seed);
}
