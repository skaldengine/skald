#pragma once
#include "common.slang"

float haze_from(Scene f, float y, float3 d, float t) {
    float a = f.fog_far, b = min(t, 900);
    if (b <= a) return 0;
    if (f.fog_fade <= 0) return (b - a) * f.fog_density * .30;
    float H = f.fog_height, s = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float low = max(y + s * a, 0), top = max(y + s * b, 0);
    float dense = min(abs((exp(-low / H) - exp(-top / H)) * H / s), b - a);
    return f.fog_density * (dense + .07 * (b - a));
}
float haze_depth(Scene f, float3 d, float t) { return haze_from(f, f.cam.y, d, t); }
float hg(float c, float g) {
    float g2 = g * g;
    return (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * c, 1e-3), 1.5));
}
float sun_in_fog(Scene f, float c) { return (hg(c, .65) * .8 + .02) * lerp(sq(saturate(c)), 1, f.fog_back); }
