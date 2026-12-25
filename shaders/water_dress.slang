#pragma once
#include "water_types.slang"

struct Dress {
    float3 color;
    float murk;
    float3 absorb;
#ifdef OWN_WATER
    float mirror;
    float3 froth;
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
