#pragma once
#include "common.slang"
#include "rooms.slang"
#include "volume.slang"

float3 ambient_at(Frame* f, float3 p, float3 n) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, n, w)) return glow_on(w, n);
    return lerp(f->ambient * .30, f->ambient, n.y * .5 + .5) * (1 - indoor_at(f, p));
}
float3 ambient_mean(Frame* f, float3 p) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, 0, w)) return w.mean;
    return f->ambient * (1 - indoor_at(f, p));
}
float3 ambient_down(Frame* f, float3 p) { return ambient_at(f, p, float3(0, 1, 0)); }
float3 ambient_foam(Frame* f, float3 p, float3 v) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, v, w)) return glow_on(w, normalize(v + float3(0, .6, 0)));
    return f->ambient * (1 - indoor_at(f, p));
}
float3 ambient_fog(Frame* f, float3 p) {
    Glow w;
    float3 own = f->fog_own > 0 ? f->fog_color * f->fog_own * (1 - indoor_at(f, p)) : 0;
    if (f->fog_own >= 1) return own;
    if (f->indirect->on != 0 && glow_at(f, p, 0, w)) return w.mean * .30 * f->sky_look * (1 - f->fog_own) + own;
    float3 sky = (f->ambient * .5 / PI + f->sky_horizon * f->sky_intensity * .12) * f->sky_look;
    return sky * (1 - indoor_at(f, p)) * (1 - f->fog_own) + own;
}
