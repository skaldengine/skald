// Was am Aussehen eines Gewässers ein Shader des Spiels ändern darf. Ohne ihn gilt, was die Szene sagt.
#pragma once
#include "water_types.slang"

struct Dress {
    float3 color; // des tiefen Wassers
    float murk; // Trübung je Meter
    float3 absorb; // Verlust je Meter
    float mirror; // Anteil des Spiegelbilds
    float3 froth; // Farbe des Schaums, malgenommen
    float3 glow;
};
Dress dress_of(Water* w) {
    Dress o;
    o.color = w->color;
    o.murk = w->murk;
    o.absorb = w->absorb;
    o.mirror = 1;
    o.froth = 1;
    o.glow = 0;
    return o;
}
