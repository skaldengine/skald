#pragma once
#include "common.slang"
#include "material_pixel.slang"
#include "raster_light.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint2> visible;
    uint split;
    uint numbers;
    uint color;
    uint motion;
    uint surface;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] Texture2D<uint> NUMBERS;
[[vk::binding(2, 2)]] [format("rgba16f")] WTexture2D<float4> COLOR;
[[vk::binding(3, 2)]] [format("rgba16f")] WTexture2D<float4> MOTION;
[[vk::binding(4, 2)]] [format("rgba8")] WTexture2D<float4> SURFACE;
uint number_at(uint2 px) { return NUMBERS.Load(int3(px, 0)); }
uint2 visible_at(uint at) { return VISIBLE[at]; }
void put_color(uint2 px, float3 c) { COLOR.Store(px, float4(c, 1)); }
void put_motion(uint2 px, float2 way) { MOTION.Store(px, float4(way, 0, 0)); }
void put_surface(uint2 px, float4 s) { SURFACE.Store(px, s); }
#else
uint number_at(uint2 px) { return TU[pc.numbers].Load(int3(px, 0)); }
uint2 visible_at(uint at) { return pc.visible[at]; }
void put_color(uint2 px, float3 c) { RW[pc.color][px] = float4(c, 1); }
void put_motion(uint2 px, float2 way) { RW[pc.motion][px] = float4(way, 0, 0); }
void put_surface(uint2 px, float4 s) { RW[pc.surface][px] = s; }
#endif

void put(uint2 px, float3 c, float2 way, float4 surface) {
    put_color(px, select(c >= 0, min(c, F16_MOST), float3(0)));
    put_motion(px, way);
    put_surface(px, surface);
}

float2 motion_of(Scene f, float2 uv, float4 old) {
    if (old.w <= 1e-6) return 0;
    return (old.xy / old.w - (uv * 2 - 1 - f.jitter * 2 * f.res_inv)) * .5;
}
bool put_lamp(Scene f, uint2 px, float3 d, float t) {
    float3 c;
    if (!lamp_in_view(f, d, t, c)) return false;
    float2 uv = (float2(px) + .5) * f.res_inv;
    put(px, through_air(f, c, d, t, false), motion_of(f, uv, mul(f.vp_prev, float4(f.cam + d * t, 1))), float4(0));
    return true;
}

void put_lit(Scene f, uint2 px, GOut o, float3 p) {
    float3 d = p - f.cam;
    float t = max(length(d), 1e-4);
    if (put_lamp(f, px, d / t, t)) return;
    float3 c = through_air(f, lit(f, o, p, int2(px)), d / t, t, false);
    put(px, c, o.motion, float4(o.normal.xy, o.material.x, 1));
}
