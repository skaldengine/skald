// Bänder, die ein Shader des Spiels zeichnet. Nur in den Fassungen mit OWN, siehe crates/skald-render/src/own.
#pragma once
#include "own_more.slang"
#include "particles_types.slang"

/// h: Zeile aus der Tabelle der Werte. room: Weg bis zur Fläche dahinter
float4 own_band(float4 h, float2 uv, float way, float kind, float4 color, float3 at, float room) {
    Frame* f = pc.f;
    own::Ribbon r;
    r.uv = uv;
    r.way = way;
    r.part = int(kind + .5);
    r.color = color;
    r.world = at;
    r.distance = length(f->cam - at);
    r.time = f->time;
    r.room = room;
    r.pixel = max(fwidth(uv.x), fwidth(uv.y));
    float4 c = own_ribbon_of(f, uint(h.x), uint(h.y), r);
    if (room < 0) discard;
    return own_clean(c);
}
