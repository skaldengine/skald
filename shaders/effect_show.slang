// Was zu sehen ist, von fern nach nah ordnen und beleuchten. Unsichtbares kostet ab hier nichts mehr.
#pragma once
#include "cloud_shade.slang"
#include "effect_light.slang"
#include "effect_types.slang"

groupshared uint sums[32];

/// Schublade nach Entfernung, 0 = am fernsten. false: nicht im Bild
bool drawer(uint i, out uint b) {
    Frame* f = pc.f;
    Part p = pc.parts[i];
    float4 q = mul(f->vp, float4(p.pos, 1));
    float r = p.size * size_over(pc.kinds + p.kind, p.age / p.life) * 1.6 + length(p.vel) * .06;
    b = 0;
    if (q.w < f->near - r) return false;
    float3 v = p.pos - f->cam;
    float d = length(v);
    // Kegel ums Bild mit etwas Luft
    if (any(abs(q.xy) > q.w * 1.02 + r * 3.2) && d > r * 2) return false;
    float s = saturate(log2(max(q.w, .15) / .15) / 12.5);
    b = min(uint((1 - s) * BINS), BINS - 1);
    return true;
}
[shader("compute")] [numthreads(1, 1, 1)]
void fx_sort() {
    pc.count->show_args = uint3((pc.count->alive[pc.at] + 63) / 64, 1, 1);
}
[shader("compute")] [numthreads(64, 1, 1)]
void fx_count(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count->alive[pc.at]) return;
    uint b;
    if (drawer(pc.lists[pc.cap * (1 + pc.at) + id.x], b)) InterlockedAdd(pc.count->bins[b], 1);
}
/// Aus Anzahlen werden Anfänge
[shader("compute")] [numthreads(32, 1, 1)]
void fx_sum(uint t: SV_GroupIndex) {
    uint n[32], s = 0;
    for (uint k = 0; k < 32; k++) n[k] = pc.count->bins[t * 32 + k];
    for (uint k = 0; k < 32; k++) s += n[k];
    sums[t] = s;
    GroupMemoryBarrierWithGroupSync();
    uint at = 0, all = 0;
    for (uint k = 0; k < 32; k++) {
        if (k < t) at += sums[k];
        all += sums[k];
    }
    for (uint k = 0; k < 32; k++) {
        pc.count->bins[t * 32 + k] = at;
        at += n[k];
    }
    if (t == 0) {
        pc.count->shown = all;
        pc.count->draw = uint4(all * 6, 1, 0, 0);
        pc.count->child_args = uint3((all + 63) / 64, 1, 1);
    }
}
[shader("compute")] [numthreads(64, 1, 1)]
void fx_place(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count->alive[pc.at]) return;
    uint i = pc.lists[pc.cap * (1 + pc.at) + id.x], b, at;
    if (!drawer(i, b)) return;
    InterlockedAdd(pc.count->bins[b], 1, at);
    pc.lists[pc.cap * 3 + at] = i;
}
/// Licht der sichtbaren Teilchen, jedes alle vier Bilder
[shader("compute")] [numthreads(64, 1, 1)]
void fx_light(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count->shown) return;
    uint i = pc.lists[pc.cap * 3 + id.x];
    Part p = pc.parts[i];
    FxKind* k = pc.kinds + p.kind;
    bool first = (p.flags & P_LIT) == 0;
    if (k->lit <= 0 || (!first && ((i + pc.f->number) & 3) != 0)) return;
    uint s = pcg(i * 31 + pcg(pc.f->number));
    float r = p.size * size_over(k, p.age / p.life);
    light_up(p, r, first, s);
    p.flags |= P_LIT;
    pc.parts[i].flags = p.flags;
    pc.parts[i].seen = p.seen;
    pc.parts[i].lamp = p.lamp;
    pc.parts[i].lamp_dir = p.lamp_dir;
}
