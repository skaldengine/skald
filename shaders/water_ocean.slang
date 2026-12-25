#pragma once
#include "common.slang"

struct OceanBin {
    float2 wave;
    float turns;
};
struct OceanTrail {
    float2 lo, hi;
    uint first, count;
    float wide, pad;
};
struct Ocean {
    float* shelf;
    OceanTrail* trails;
    float4* points;
    uint move0, move1;
    uint tilt0, tilt1;
    uint foam;
    uint wake;
    uint trails_n;
    float2 edge;
    float2 corner;
    float2 wind;
    float2 wake_at;
    float height;
    float peak;
    float ripple;
    float rough;
    float limit;
};
static const uint OCEAN = 256;
static const float OCEAN_WAKE = 384;
static const uint OCEAN_WAKE_N = 512;
static const int OCEAN_SHELF = 256;
static const float OCEAN_STEP = 4;

float ocean_calm(float deep, float height) {
    float x = clamp(.6 * deep / max(height, .01), 0, 1e3);
    return x / sqrt(sqrt(1 + x * x * x * x));
}
float ocean_depth(Ocean* o, float level, float2 p) {
    if (o->shelf == nullptr) return 1e4;
    float2 u = (p - o->corner) / OCEAN_STEP;
    float2 e = min(u, float(OCEAN_SHELF - 1) - u);
    float rim = min(e.x, e.y);
    if (rim <= 0) return 1e4;
    int2 c = min(int2(u), int2(OCEAN_SHELF - 2));
    float2 f = u - float2(c);
    int i = c.y * OCEAN_SHELF + c.x;
    float a = lerp(o->shelf[i], o->shelf[i + 1], f.x);
    float b = lerp(o->shelf[i + OCEAN_SHELF], o->shelf[i + OCEAN_SHELF + 1], f.x);
    float out_ = saturate(1 - rim / 24);
    return level - lerp(a, b, f.y) + out_ * out_ * 400;
}
float4 ocean_map(uint map, float edge, float2 p, float px) {
    return T2[map].SampleLevel(S_REPEAT, p / edge + .5 / OCEAN, log2(max(px * OCEAN / edge, 1)));
}
float3 ocean_move(Ocean* o, float2 p, float px) {
    return (ocean_map(o->move0, o->edge.x, p, px) + ocean_map(o->move1, o->edge.y, p, px)).xzy;
}
float ocean_at(Ocean* o, float level, float2 p) {
    float2 q = p;
    float k = ocean_calm(ocean_depth(o, level, p), o->height);
    if (k <= 0) return 0;
    for (int i = 0; i < 4; i++) {
        q = p - ocean_move(o, q, 0).xz * k;
        if (i == 1) k = ocean_calm(ocean_depth(o, level, q), o->height);
    }
    return ocean_move(o, q, 0).y * k;
}
float2 ocean_slope(Ocean* o, float2 p, float px, float k, out float y) {
    float4 m = ocean_map(o->move0, o->edge.x, p, px) + ocean_map(o->move1, o->edge.y, p, px);
    y = m.z;
    float4 t = (ocean_map(o->tilt0, o->edge.x, p, px) + ocean_map(o->tilt1, o->edge.y, p, px)) * k;
    float xx = 1 + t.z, zz = 1 + t.w, xz = m.w * k;
    return float2(zz * t.x - xz * t.y, xx * t.y - xz * t.x) / max(xx * zz - xz * xz, .35);
}
