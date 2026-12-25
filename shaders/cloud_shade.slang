#pragma once
#include "common.slang"

float2 shade_plane(Frame* f, float3 p) { return p.xz - f->sun_dir.xz / max(f->sun_dir.y, .06) * p.y; }

static const int SHADE_CELLS = 256;

float cloud_shade(Frame* f, float3 p) {
    Air* a = f->air;
    if ((a->on & AIR_CLOUDS) == 0) return 1;
    float e = a->shade_size * (.5 - 1. / SHADE_CELLS);
    float2 u = clamp(shade_plane(f, p) - a->shade_center, -e, e) + a->shade_center - f->origin.xz;
    float4 s = T2[a->cloud_shade].SampleLevel(S_REPEAT, u / a->shade_size, 0);
    float h = saturate((p.y - a->cloud_low) / (a->cloud_high - a->cloud_low)) * 4;
    return dot(s, saturate(1 - abs(h - float4(0, 1, 2, 3)))) + saturate(h - 3);
}
bool sunny(Frame* f, float through) {
    return !saves(f, T_LIGHT_DARK) || (through > .004 && any(f->sun_color > 0));
}
bool before_clouds(Frame* f, float way) {
    Air* a = f->air;
    return saves(f, T_CLOUD_NEAR) && a->bank <= 0 && way < (a->cloud_low - f->cam.y) * .98;
}
