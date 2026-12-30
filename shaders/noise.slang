#pragma once
#include "common.slang"

uint pcg(uint v) {
    uint s = v * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}
uint seed_of(uint2 p, uint f, uint k) { return pcg(p.x + pcg(p.y + pcg(f * 16 + k))); }
float rnd(inout uint s) {
    s = pcg(s);
    return float(s >> 8) / 16777216.0;
}
float2 blue2(Scene f, uint2 p, uint k) {
    float2 b = map(f.blue_noise).Load(int3((p + uint2(k * 37, k * 73)) & 127, 0)).xy;
    return frac(b + float2(0.7548776662, 0.5698402910) * float(f.number & 255));
}
float hash1(float n) { return frac(sin(n) * 43758.5453); }
float hash31(float3 p) {
    p = frac(p * .1031);
    p += dot(p, p.zyx + 31.32);
    return frac((p.x + p.y) * p.z);
}
float vnoise(float3 p) {
    float3 i = floor(p), f = p - i;
    f = f * f * (3 - 2 * f);
    return noise_volume().SampleLevel(S_REPEAT, (i + f + .5) / 64, 0).x;
}
float3 cell_slope(float4 c, float2 f) {
    float2 k = f * f * (3 - 2 * f), d = 6 * f * (1 - f);
    float x = c.y - c.x, y = c.z - c.x, xy = c.x - c.y - c.z + c.w;
    return float3(c.x + x * k.x + y * k.y + xy * k.x * k.y, (x + xy * k.y) * d.x, (y + xy * k.x) * d.y);
}
float3 vnoise_slope(float2 p, int layer) {
    float2 i = floor(p);
    int2 a = int2(i) & 63, b = (a + 1) & 63;
    let cells = noise_volume();
    float4 c = float4(cells.Load(int4(a, layer, 0)).x, cells.Load(int4(b.x, a.y, layer, 0)).x,
        cells.Load(int4(a.x, b.y, layer, 0)).x, cells.Load(int4(b, layer, 0)).x);
    return cell_slope(c, p - i);
}
float fbm3(float3 p, int o) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + 17.1;
        a *= .5;
    }
    return s;
}
float foot_of(float3 x, float3 y) {
    float a = length(x), b = length(y);
    return min(a, b) * .8 + max(a, b) * .2;
}
float vnoise_seen(float3 p, float foot) {
    float k = smoothstep(1.1, .45, foot);
    return k > 0 ? lerp(.5, vnoise(p), k) : .5;
}
float fbm_seen(float3 p, int o, float foot) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        s += a * vnoise_seen(p, foot);
        p = p * 2.03 + 17.1;
        foot *= 2.03;
        a *= .5;
    }
    return s;
}
