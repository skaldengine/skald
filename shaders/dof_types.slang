#pragma once
#include "develop_types.slang"
#include "math.slang"

static const float TILE = 8;

float circle(float z, float high) {
    Frame* f = pc.f;
    float r = (1 - f->focus * z / f->near) * pc.d->blur.x;
    return clamp(r, -pc.d->blur.y, pc.d->blur.y) * high;
}
float sharp_at(float2 uv) {
    Frame* f = pc.f;
    float z = T2[pc.depth].SampleLevel(S_POINT, uv, 0).x;
    if (f->glass_depth != NONE && T2[f->glass_mask].SampleLevel(S_POINT, uv, 0).x > .3)
        z = max(z, f->near / max(abs(T2[f->glass_depth].SampleLevel(S_POINT, uv, 0).x), f->near));
    return z;
}
float2 rim(Develop* d, float a) {
    float r = 1;
    if (d->blades >= 3) {
        float s = 2 * PI / d->blades, t = a - floor(a / s) * s - s * .5;
        r = lerp(cos(s * .5) / cos(t), 1, .12);
        a += d->turn;
    }
    return float2(cos(a) / d->squeeze, sin(a)) * r;
}
float passes(Develop* d, float2 p, float2 uv) {
    if (d->cats_eye <= 0) return 1;
    float2 q = p + (uv - .5) * d->cats_eye * 1.5;
    return 1 - smoothstep(.92, 1.08, length(q));
}
