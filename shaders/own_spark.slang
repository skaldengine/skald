// Teilchen, die ein Shader des Spiels zeichnet. Nur in den Fassungen mit OWN, siehe crates/skald-render/src/own.
#pragma once
#include "effect_look.slang"
#include "own_more.slang"

/// h: Zeile aus der Tabelle der Werte, Shader und erste Zeile seiner Werte
float4 own_spark(Look v, float4 h) {
    Frame* f = pc.f;
    own::Particle p;
    p.uv = v.uv;
    p.age = saturate(v.k.z);
    p.random = v.k.y;
    p.color = v.color;
    // Im Mittel über alle Richtungen, wie bei Staub
    p.light = lerp(float3(1), v.sun * .16 + v.lamp * .2 + v.sky * .8, saturate(v.lit));
    p.size = v.size;
    p.world = v.at;
    p.distance = length(f->cam - v.at);
    p.view = (f->cam - v.at) / max(p.distance, 1e-4);
    p.time = f->time;
    p.room = room(v);
    // Beim Hieb steht dort sein Bogen, siehe `put` in effect_draw.slang
    p.soft = saturate(p.room / (uint(v.k.x + .5) == L_ARC ? .05 : max(v.k.w, .001)));
    p.pixel = max(fwidth(v.uv.x), fwidth(v.uv.y));
    float4 c = own_particle_of(f, uint(h.x), uint(h.y), p);
    if (p.room < 0) discard;
    return own_clean(c);
}
