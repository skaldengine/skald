#pragma once
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#ifndef RASTER
#include "particles_types.slang"
#endif
#ifdef OWN
#include "own_band.slang"
#endif

struct Band {
    float3 pos;
    float kind;
    float4 color;
    float2 uv;
    float seed;
    uint own;
};
#ifdef RASTER
struct Push {
    Ref<Frame> f;
    Ref<Band> bands;
    uint depth;
};
PASS(Push);
#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<Band> BANDS;
[[vk::binding(1, 2)]] Texture2D<float> DEPTH;
Band band_at(uint i) { return BANDS[i]; }
float depth_at(int2 px) { return DEPTH.Load(int3(px, 0)); }
#else
Band band_at(uint i) { return pc.bands[i]; }
float depth_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
#endif
bool hidden(float2 px, float w) { return false; }
#else
[ForceInline] Band band_at(uint i) { return ((Band*)pc.p)[i]; }
[ForceInline] float depth_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
[ForceInline] bool hidden(float2 px, float w) { return other_side(pc.pane, px, w); }
#endif

struct B {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float kind: KIND;
    [[vk::location(3)]] float w: W;
    [[vk::location(4)]] float seed: SEED;
#ifdef OWN
    [[vk::location(5)]] float3 at: PLACE;
    [[vk::location(6)]] nointerpolation uint own: MINE;
#endif
};
[shader("vertex")]
B ribbons_vs(uint vi: SV_VertexID) {
    Band a = band_at(vi);
    B o;
    float4 q = mul(scene(pc.f).vp, float4(a.pos, 1));
    o.pos = PLACED(q);
    o.uv = a.uv;
    o.color = a.color;
    o.kind = a.kind;
    o.w = q.w;
    o.seed = a.seed;
#ifdef OWN
    o.at = a.pos;
    o.own = a.own;
#endif
    return o;
}
[shader("fragment")]
Over ribbons_fs(B v) {
    Scene f = scene(pc.f);
    float px = fwidth(v.uv.x) + 1e-4;
    if (hidden(v.pos.xy, v.w)) discard;
    float z = depth_at(int2(v.pos.xy));
    float sd = z <= 0 ? SKY_FAR : f.near / z, a = 0, x = v.uv.x, y = v.uv.y, t = f.time;
    float3 c = v.color.rgb;
#ifdef OWN
    float4 h = v.own != 0 ? f.own[v.own] : float4(0);
    if (h.x > 0) {
        float4 q = own_band(h, v.uv, v.seed, v.kind, v.color, v.at, sd - v.w);
        return over(f, q * (v.kind > 1.5 ? smoothstep(.6, 3.2, v.w) : 1));
    }
#endif
    if (v.kind < .5) {
        float n = fbm3(float3(v.seed * 2.2, y * 3.4 - t * 1.4, t * 1.8), 4), edge = pow(y, 2.2);
        float rest = edge * 1.25 + n * .9 - .62 - x * 1.25;
        a = smoothstep(0, .45, rest) * (1 - x) * smoothstep(1, .985, y);
        float hot = smoothstep(.80, .97, y) * pow(1 - x, 4);
        c = lerp(c, lum(c) * 1.6 + c, hot);
        a = max(a, hot * smoothstep(1, .985, y));
        a *= saturate((sd - v.w) * 6 + .3);
    } else if (v.kind < 1.5) {
        float k = abs(y);
        float core = smoothstep(.20, .10, k), shine = exp(-k * k * 9) * .16;
        a = core + shine;
        c = lerp(c, lum(c).xxx * 1.4 + c * .6, core);
        a *= smoothstep(1, .7, k) + core;
        if (sd < v.w - .05) discard;
    } else if (v.kind < 2.5) {
        float n = fbm3(float3(v.seed * .9, y * 1.6 + x * 3, t * 1.5), 3);
        a = pow(y, 3.0) * smoothstep(.15, .75, n + y * .35) + .25 * smoothstep(.90, .99, y);
        a *= saturate((sd - v.w + .25) * 5);
    } else if (v.kind < 3.5) {
        float n = vnoise(float3(cos(v.seed) * y * 5, sin(v.seed) * y * 5, t * 1.2));
        float rim = smoothstep(.93, .97, y) * smoothstep(1, .985, y);
        float front = smoothstep(.10, 0, abs(y - x)) * step(y, x + .1);
        a = rim * .9 + front * .55 + step(y, x) * (.07 + .16 * n * n) + .03;
        a *= saturate((sd - v.w + .25) * 5);
    } else if (v.kind > 4.5) {
        float p = frac((x + abs(y) * .55) / 2.4) * 2.4;
        float arrow = smoothstep(0, max(.10, px), p) * smoothstep(1.75, 1.75 - max(.10, px), p);
        a = lerp(arrow, .7, smoothstep(.5, 1.6, px)) * smoothstep(1, .72, abs(y)) * .62;
        a *= saturate((sd - v.w + .3) * 5);
    } else {
        float n = fbm3(float3(v.seed * 1.1, y * 2.2 - t * 3, t), 3);
        a = pow(1 - y, 4.5) * smoothstep(.25, .8, n + .3 * (1 - y)) * .8;
        a *= saturate((sd - v.w) * 4 + .2);
    }
    if (v.kind > 1.5) a *= smoothstep(.6, 3.2, v.w);
    a = saturate(a) * v.color.a;
    return over(f, float4(c * a, v.kind > 4.5 ? a * .85 : 0));
}
