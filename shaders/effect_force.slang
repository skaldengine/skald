// Kräfte, die nicht von der Luft kommen: die Quelle zieht ihre Teilchen an, lässt sie kreisen oder nimmt sie mit,
// Druckwellen schieben sie weg. Gegenstück: `EffectHome` und `EffectGust` in crates/skald-render/src/view/effects.rs
#pragma once
#include "effect_types.slang"
#include "math.slang"

float4 back_turn(float4 q) { return float4(-q.xyz, q.w); }
/// Was in einer Ebene liegt, nimmt die seiner Quelle: Ihre y-Achse steht darauf, vorn ist -z. Die Achsen kommen aus der
/// gepackten Richtung, denn nur die hat, wer sie später zeichnet
void lay(inout Part p, float4 rot) {
    float3 ahead = turned(rot, float3(0, 0, -1)), x, y;
    p.plane_n = pack_n(turned(rot, float3(0, 1, 0)));
    basis(unpack_n(p.plane_n), x, y);
    p.plane_d = atan2(dot(ahead, y), dot(ahead, x));
}
/// Von der Bewegung der Quelle seit dem letzten Bild macht das Teilchen einen Teil mit
void carry(inout Part p, FxKind* k, FxHome* h) {
    float4 back = back_turn(h->last_rot);
    float3 there = h->pos + turned(h->rot, turned(back, p.pos - h->last));
    p.pos = lerp(p.pos, there, k->follow);
    p.vel = lerp(p.vel, turned(h->rot, turned(back, p.vel)), k->follow);
    if (lies(k->look)) lay(p, h->rot);
}
void drawn_in(inout Part p, FxKind* k, FxHome* h, float dt) {
    if (k->pull == 0 && k->orbit == 0) return;
    float3 d = h->pos + turned(h->rot, k->pull_at * h->scale) - p.pos;
    float l = length(d), reach = k->pull_range * h->scale;
    if ((k->flags & FX_SINK) != 0 && l < p.size + length(p.vel) * dt + .01) p.age = p.life;
    if (reach > 0 && l > reach) return;
    float w = reach > 0 ? 1 - (l / reach) * (l / reach) : 1;
    // Um die Achse herum, von oben gesehen gegen den Uhrzeiger. In der Mitte ruht beides, sonst zittert es dort
    float3 side = cross(turned(h->rot, float3(0, 1, 0)), -d);
    p.vel += (d * (k->pull / max(l, .05)) + side * (k->orbit / max(length(side), .05))) * (w * dt);
}
/// Luft, die eine Druckwelle vor sich herschiebt: am stärksten vorn, hinter ihr ruht sie bald wieder
/// Was mit ihr zusammen entstand, etwa der Rauch derselben Explosion, bleibt unberührt
float3 blown(float3 p, float age) {
    float3 v = 0;
    for (uint i = 0; i < pc.world->gusts_n; i++) {
        FxGust g = pc.world->gusts[i];
        float3 d = p - g.pos;
        float l = length(d);
        if (l > g.front || g.front <= 0 || age < g.age + .05) continue;
        v += d * (g.power * (1 - l / g.radius) * lerp(.35, 1, l / g.front) / max(l, .1));
    }
    return v;
}
