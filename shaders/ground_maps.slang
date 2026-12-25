#pragma once
#include "common.slang"
#include "math.slang"

float water_at(Frame* f, float2 xz) {
    float2 uv = (xz - f->water_area.xy) * f->water_area.z;
    if (f->water_map == NONE || any(uv < .002) || any(uv > .998)) return -1e4;
    return T2[f->water_map].SampleLevel(S_LINEAR, uv, 0).x;
}

static const uint TRAIL_N = 2048;
float2 trail(Frame* f, float2 xz) {
    if (f->trail_size <= 0) return 0;
    float2 uv = (xz - f->trail_center) / f->trail_size + .5;
    float2 e = min(uv, 1 - uv);
    float k = saturate((min(e.x, e.y) - .002) * 12);
    if (k <= 0) return 0;
    float2 at = float2(f->trail_at & 0xffff, f->trail_at >> 16) / float(TRAIL_N);
    return T2[f->trail_tex].SampleLevel(S_REPEAT, uv + at, 0).xy * k;
}
float pit_open(Frame* f, float2 xz, float deep) {
    if (deep <= .003) return 1;
    static const float2 to[4] = { float2(1, 0), float2(0, 1), float2(-1, 0), float2(0, -1) };
    float hidden = 0;
    [unroll] for (uint k = 0; k < 4; k++) {
        float near = (deep - trail(f, xz + to[k] * .05).x) / .05, far = (deep - trail(f, xz + to[k] * .11).x) / .11;
        float up = sq(max(max(near, far), 0));
        hidden += up / (1 + up);
    }
    return 1 - hidden * .25;
}
bool pit_wall(Frame* f, float2 xz, float deep, float3 d) {
    if (deep <= .003 || d.y <= 0) return false;
    float flat = max(length(d.xz), 1e-3), reach = min(deep / d.y * flat, .5);
    [unroll] for (uint k = 1; k <= 6; k++) {
        float t = reach * k / 6.;
        if (deep - trail(f, xz + d.xz / flat * t).x > t * d.y / flat + .004) return true;
    }
    return false;
}
