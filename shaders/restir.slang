#pragma once
#include "brdf.slang"
#include "lamp_surface.slang"
#include "lights.slang"

struct Reservoir {
    uint light;
    uint u;
    float w;
    uint dark;
};
static const uint NO_LAMP = 0xffff;

float2 spot_of(uint u) { return float2(u & 0xffff, u >> 16) / 65535.0; }
uint pack_spot(float2 u) {
    uint2 v = uint2(saturate(u) * 65535);
    return v.x | v.y << 16;
}

float worth(LampSurf s, Light l, Ray2Lamp r) {
    float3 d, g;
    if ((l.flags & s.channels) == 0) return 0;
    lamp_on(s, l, r, d, g);
    return lum(d) * s.matt + min(lum(g) * s.blank, 1e4);
}
float worth(Frame* f, LampSurf s, uint light, uint u) {
    if (light == NO_LAMP) return 0;
    Light l = f->lights[light];
    return worth(s, l, to_lamp(l, s.p, spot_of(u)));
}
bool any_spot(Light l) { return l.kind <= L_SPOT; }
