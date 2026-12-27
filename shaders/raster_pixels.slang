#pragma once
#include "common.slang"
#include "material_pixel.slang"
#include "raster_air.slang"
#include "portrait_types.slang"
#include "raster_close.slang"
#include "raster_far_slots.slang"
#include "raster_light.slang"
#include "raster_mirror.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint2> visible;
    Ref<Portrait> portraits;
    uint split;
    uint mirror;
    uint numbers;
    uint color;
    uint motion;
    uint surface;
    uint close;
    uint depth;
    uint before;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] Texture2D<uint> NUMBERS;
[[vk::binding(2, 2)]] [format("rgba16f")] WTexture2D<float4> COLOR;
[[vk::binding(3, 2)]] [format("rgba16f")] WTexture2D<float4> MOTION;
[[vk::binding(4, 2)]] [format("rgba8")] WTexture2D<float4> SURFACE;
[[vk::binding(5, 2)]] Texture2D<float4> CLOSE;
[[vk::binding(6, 2)]] Texture2D<float> DEPTH;
[[vk::binding(7, 2)]] Texture2D<float4> BEFORE;
uint number_at(uint2 px) { return NUMBERS.Load(int3(px, 0)); }
uint2 visible_at(uint at) { return VISIBLE[at]; }
void put_color(uint2 px, float3 c) { COLOR.Store(px, float4(c, 1)); }
void put_motion(uint2 px, float3 way) { MOTION.Store(px, float4(way, 0)); }
void put_surface(uint2 px, float4 s) { SURFACE.Store(px, s); }
float4 close_of(int2 px) { return CLOSE.Load(int3(px, 0)); }
float front_at(int2 px) { return DEPTH.Load(int3(px, 0)); }
float3 before_at(float2 uv) { return BEFORE.SampleLevel(S_LINEAR, uv, 0).rgb; }
#else
uint number_at(uint2 px) { return TU[pc.numbers].Load(int3(px, 0)); }
uint2 visible_at(uint at) { return pc.visible[at]; }
void put_color(uint2 px, float3 c) { RW[pc.color][px] = float4(c, 1); }
void put_motion(uint2 px, float3 way) { RW[pc.motion][px] = float4(way, 0); }
void put_surface(uint2 px, float4 s) { RW[pc.surface][px] = s; }
float4 close_of(int2 px) { return T2[pc.close].Load(int3(px, 0)); }
float front_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
float3 before_at(float2 uv) { return T2[pc.before].SampleLevel(S_LINEAR, uv, 0).rgb; }
#endif

void put(uint2 px, float3 c, float3 way, float4 surface) {
    put_color(px, select(c >= 0, min(c, F16_MOST), float3(0)));
    put_motion(px, way);
    put_surface(px, surface);
}

float2 close_at(Scene f, uint2 px, float w) {
    int2 at = int2(px >> 1), end = int2(f.res + 1) / 2 - 1;
    float2 part = float2(px & 1) * .5, c = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        int2 o = int2(k & 1, k >> 1);
        float4 s = close_of(min(at + o, end));
        float2 b = lerp(1 - part, part, float2(o));
        float t = (b.x * b.y + .02) / (.01 + abs(close_depth(s) / w - 1));
        c += s.xy * t;
        sum += t;
    }
    return c / sum;
}
float2 motion_of(Scene f, float2 uv, float4 old) {
    if (old.w <= 1e-6) return 0;
    return (old.xy / old.w - (uv * 2 - 1 - f.jitter * 2 * f.res_inv)) * .5;
}
bool put_lamp(Scene f, uint2 px, float3 d, float t, float drift) {
    float3 c;
    if (!lamp_in_view(f, d, t, c)) return false;
    float2 uv = (float2(px) + .5) * f.res_inv;
    float2 way = motion_of(f, uv, mul(f.vp_prev, float4(f.cam + d * t, 1)));
    put(px, through_air(f, uv, c, d, t, false), float3(way, drift), float4(0));
    return true;
}

void put_lit(Scene f, uint2 px, GOut o, float3 p) {
    float3 d = p - f.cam;
    float t = max(length(d), 1e-4);
    if (put_lamp(f, px, d / t, t, o.motion.z)) return;
    float2 uv = (float2(px) + .5) * f.res_inv;
    float2 close = close_at(f, px, max(dot(d, -float3(f.view[2].xyz)), 1e-3));
    float4 mirror = 0;
    float rough = is_pool(o.material.w) ? min(o.material.x, .25) : o.material.x;
    if (pc.mirror != 0) mirror = mirror_at(f, p, oct_dec(o.normal.xy * 2 - 1), rough, px);
    float3 c = through_air(f, uv, lit(f, o, p, int2(px), close, mirror), d / t, t, false);
    put(px, c, o.motion, float4(o.normal.xy, o.material.x, 1));
}
