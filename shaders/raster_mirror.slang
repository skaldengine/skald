#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

static const float SMOOTH_TO = .4, MIRROR_FAR = 60;
static const uint MARCH = 16, HALVES = 4;

float longest(float4 from, float4 way, float near) {
    float t = 1;
    float4 a = float4(from.w - from.x, from.w + from.x, from.w - from.y, from.w + from.y);
    float4 b = float4(way.w - way.x, way.w + way.x, way.w - way.y, way.w + way.y);
    for (int k = 0; k < 4; k++)
        if (b[k] < 0) t = min(t, -a[k] / b[k]);
    return way.w < 0 ? min(t, (near * 2 - from.w) / way.w) : t;
}
float2 on_picture(float4 q) { return q.xy / q.w * .5 + .5; }
float deep(Scene f, float4 q) {
    int2 px = clamp(int2(on_picture(q) * f.res), int2(0), int2(f.res) - 1);
    float z = front_at(px);
    return z > 0 ? q.w - f.near / z : -1e5;
}
float3 blurred(float2 uv, float2 r) {
    float3 c = 0;
    for (int k = 0; k < 4; k++) c += min(before_at(uv + r * (float2(k & 1, k >> 1) - .5)), 200.);
    return c / 4;
}

float4 mirror_at(Scene f, float3 p, float3 n, float rough, uint2 px) {
    if (rough >= SMOOTH_TO) return 0;
    float3 eye = f.cam - p, v = normalize(eye);
    float w = max(dot(-eye, -float3(f.view[2].xyz)), f.near);
    float2 j = blue2(f, px, 41);
    float turn = j.y * 2 * PI, wide = rough * rough * sqrt(j.x) * .6;
    float3 a, b;
    basis(n, a, b);
    float3 d = reflect(-v, normalize(n + (a * cos(turn) + b * sin(turn)) * wide));
    float rise = dot(d, n);
    if (rise <= .01) return 0;
    float3 start = p + n * (w * .003 + .003);
    float far = min(MIRROR_FAR, 6 + w * 4);
    float4 from = mul(f.vp, float4(start, 1)), way = mul(f.vp, float4(d * far, 0));
    float most = longest(from, way, f.near), old = 0;
    if (most <= 0) return 0;
    for (uint k = 0; k < MARCH; k++) {
        float t = pow((k + .4 + j.x * .6) / MARCH, 1.7) * most, gap = (t - old) * far;
        float over = deep(f, from + way * t);
        if (over > 0 && over < gap * 1.2 + .1 + w * .01) {
            float lo = old, hi = t;
            for (uint h = 0; h < HALVES; h++) {
                float mid = (lo + hi) * .5;
                if (deep(f, from + way * mid) > 0) hi = mid;
                else lo = mid;
            }
            if (deep(f, from + way * hi) > gap * .1 + .06 + w * .01) return 0;
            float3 hit = start + d * (far * hi);
            float4 was = mul(f.vp_prev, float4(hit, 1));
            float2 now = on_picture(from + way * hi), uv = on_picture(was);
            float2 rim = min(min(now, 1 - now), min(uv, 1 - uv));
            float k0 = saturate(min(rim.x, rim.y) * 12) * smoothstep(.01, .06, rise);
            k0 *= 1 - smoothstep(.25, SMOOTH_TO, rough);
            if (was.w <= f.near || k0 <= 0) return 0;
            float cone = rough * rough * far * hi / was.w * .5;
            return float4(blurred(uv, max(float2(cone * f.res.y / f.res.x, cone), 1 / f.out_res)), k0);
        }
        old = t;
    }
    return 0;
}
