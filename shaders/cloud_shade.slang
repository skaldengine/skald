#pragma once
#include "common.slang"

float2 shade_plane(Scene f, float3 p) { return p.xz - f.sun_dir.xz / max(f.sun_dir.y, .06) * p.y; }

static const int SHADE_CELLS = 256;

float cloud_shade(Scene f, float3 p) {
    AirView a = air(f);
    if ((a.on & AIR_CLOUDS) == 0) return 1;
    float e = a.shade_size * (.5 - 1. / SHADE_CELLS);
    float2 u = clamp(shade_plane(f, p) - a.shade_center, -e, e) + a.shade_center - f.origin.xz;
    float4 s = map(a.cloud_shade).SampleLevel(S_REPEAT, u / a.shade_size, 0);
    float h = saturate((p.y - a.cloud_low) / (a.cloud_high - a.cloud_low)) * 4;
    return dot(s, saturate(1 - abs(h - float4(0, 1, 2, 3)))) + saturate(h - 3);
}
bool sunny(Scene f, float through) {
    return !saves(f, T_LIGHT_DARK) || (through > .004 && any(f.sun_color > 0));
}
static const float NO_CLOUD = .01, BANK_TOP = 1.5;

bool clouded(AirView a) {
    return max(a.cloud_a.x, a.cloud_b.x) > NO_CLOUD || max(a.cloud_a.w, a.cloud_b.w) > 0;
}
bool over_bank(Scene f, float3 d, float way) {
    AirView a = air(f);
    float top = a.bank_y + a.bank_h * BANK_TOP;
    return way <= f.fog_far || (f.cam.y > top && f.cam.y + d.y * way > top);
}
bool before_clouds(Scene f, float3 d, float way) {
    AirView a = air(f);
    bool high = clouded(a);
    if (!high && a.bank <= 0) return true;
    if (!saves(f, T_CLOUD_NEAR)) return false;
    return (a.bank <= 0 || over_bank(f, d, way)) && (!high || way < (a.cloud_low - f.cam.y) * .98);
}
