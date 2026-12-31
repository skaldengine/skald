#pragma once
#include "noise.slang"

float3 cell(int3 p, int n, uint k) {
    uint3 q = uint3(((p % n) + n) % n);
    uint s = pcg(q.x + pcg(q.y + pcg(q.z + pcg(k))));
    return float3(rnd(s), rnd(s), rnd(s));
}
float knots(float3 u, int n, uint k) {
    float3 p = u * n, i = floor(p), f = p - i;
    float d = 9;
    for (int z = -1; z <= 1; z++)
        for (int y = -1; y <= 1; y++)
            for (int x = -1; x <= 1; x++) {
                float3 o = float3(x, y, z), r = o + cell(int3(i + o), n, k) - f;
                d = min(d, dot(r, r));
            }
    return saturate(1 - sqrt(d));
}
float slopes(float3 u, int n, uint k) {
    float3 p = u * n, i = floor(p), f = p - i, w = f * f * f * (f * (f * 6 - 15) + 10);
    float r = 0;
    for (int c = 0; c < 8; c++) {
        float3 o = float3(c & 1, c >> 1 & 1, c >> 2);
        float3 g = normalize(cell(int3(i + o), n, k) * 2 - 1 + 1e-4), q = lerp(1 - w, w, o);
        r += dot(g, f - o) * q.x * q.y * q.z;
    }
    return r * 1.5;
}
float slopes_sum(float3 u, int n, int o, uint k) {
    float s = 0, a = .5, m = 0;
    for (int i = 0; i < o; i++) {
        s += a * slopes(u, n, k + i);
        m += a;
        a *= .55;
        n *= 2;
    }
    return s / m;
}
float knots_sum(float3 u, int n, uint k) {
    return knots(u, n, k) * .625 + knots(u, n * 2, k + 1) * .25 + knots(u, n * 4, k + 2) * .125;
}
float stretch(float x, float a, float b, float c, float d) { return c + (x - a) / (b - a) * (d - c); }

float2 veil_parts(float2 u) {
    float2 q = u + .035 * float2(slopes_sum(float3(u, .7), 5, 4, 33), slopes_sum(float3(u, .9), 5, 4, 38));
    float drift = slopes_sum(float3(q, .2), 4, 2, 43) * 1.2 + .45, fine = 0, a = .5;
    for (int i = 0; i < 5; i++) {
        float2 g = float2(q.x + q.y, q.y - q.x) * (1 << i);
        fine += a * (1 - abs(slopes(float3(frac(float2(g.x, g.y * 5)), .3), 6, 47 + i)));
        a *= .55;
    }
    return float2(drift, pow(fine * .95, 3) * 1.6);
}
float veil_plan(float2 u) {
    float2 v = veil_parts(u);
    float end = max(v.y * .25, 1e-3), drift = v.x > end ? v.x : end * exp(v.x / end - 1);
    return saturate(saturate(drift) * v.y);
}
