// Was am Aussehen eines Gewässers ein Shader des Spiels ändern darf. Ohne OWN_WATER bleibt davon nur, was die Szene
// sagt, und die Helfer hier geben ihren Wert unverändert zurück: Niemand zahlt für etwas, das er nicht benutzt.
#pragma once
#include "water_types.slang"

struct Dress {
    float3 color; // des tiefen Wassers
    float murk; // Trübung je Meter
    float3 absorb; // Verlust je Meter
#ifdef OWN_WATER
    float mirror; // Anteil des Spiegelbilds
    float3 froth; // Farbe des Schaums, malgenommen
    float3 glow;
#endif
};
Dress dress_of(Water* w) {
    Dress o;
    o.color = w->color;
    o.murk = w->murk;
    o.absorb = w->absorb;
#ifdef OWN_WATER
    o.mirror = 1;
    o.froth = 1;
    o.glow = 0;
#endif
    return o;
}
#ifdef OWN_WATER
float shiny(Dress o, float k) { return k * o.mirror; }
float3 shiny(Dress o, float3 c) { return c * o.mirror; }
float3 dyed(Dress o, float3 c) { return c * o.froth; }
float3 aglow(Dress o, float3 c, float k) { return c + o.glow * k; }
#else
float shiny(Dress o, float k) { return k; }
float3 shiny(Dress o, float3 c) { return c; }
float3 dyed(Dress o, float3 c) { return c; }
float3 aglow(Dress o, float3 c, float k) { return c; }
#endif
