#pragma once
#include "math.slang"
#include "scene_ref.slang"

#ifdef WEB
[[vk::binding(6, 1)]] SamplerState S_LINEAR;
[[vk::binding(7, 1)]] SamplerState S_POINT;
[[vk::binding(0, 2)]] Texture2D<float4> HARD;
[[vk::binding(1, 2)]] Texture2D<float4> FRONT;
[[vk::binding(2, 2)]] Texture2D<float4> SIDE;
[[vk::binding(3, 2)]] Texture2D<float4> UP;
#define HARD_OF(f) HARD
#define FRONT_OF(f) FRONT
#define SIDE_OF(f) SIDE
#define UP_OF(f) UP
#else
[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(1, 0)]] WTexture2D<float4> RW[];
[[vk::binding(2, 0)]] SamplerState SMP[];
#include "image_access.slang"
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define HARD_OF(f) T2[f.mask]
#define FRONT_OF(f) T2[f.l0]
#define SIDE_OF(f) T2[f.lx]
#define UP_OF(f) T2[f.ly]
#endif
#define FLAT ONE(pc.f)

struct Sprite {
    float2 pos, ax, ay;
    float4 uv, cell, tint;
    uint color, normal, glow, layer, flags;
    float glow_power, lit, dissolve, sway, seed;
    uint flash, outline;
    float outline_width, gloss;
};
static const uint S_REPEAT = 1, S_PLAIN = 2, S_DOT = 4, S_ADD = 8, S_MIRROR = 16, NONE = 0xffffffff;

struct Layer {
    float4 tint;
    float haze, blur;
    float ground;
    float ripple;
};
struct Glim {
    float3 pos;
    float range;
    float3 color;
    float radius;
    float2 dir, cone;
    uint flags;
    float air;
};
static const uint G_SHADOW = 1, G_SUN = 2;
static const uint RAYS = 2048;

struct Flat {
    float2 half_size;
    float2 size;
    float texels, time;
    uint pixel, lit;
    float3 ambient;
    float soak;
    float3 haze;
    float air;
    uint l0, lx, ly, mask;
    float bounce;
    uint steps, around, count;
    float4 back[4];
    float2 origin;
    float2 halo;
    float2 nudge, slide;
};
bool odd_at(View<Flat> f, float2 at) {
    int2 p = int2(floor(at + f.origin));
    return (p.x + p.y & 1) != 0;
}
float2 flat_uv(View<Flat> f, float2 p) { return p / f.half_size * float2(.5, -.5) + .5; }
float2 flat_pos(View<Flat> f, float2 uv) { return (uv - .5) * float2(2, -2) * f.half_size; }

float4 rgba8(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
float hash12(float2 p) {
    float3 q = frac(float3(p.xyx) * .1031);
    q += dot(q, q.yzx + 33.33);
    return frac((q.x + q.y) * q.z);
}
float value2(float2 p) {
    float2 i = floor(p), f = frac(p);
    f = f * f * (3 - 2 * f);
    return lerp(lerp(hash12(i), hash12(i + float2(1, 0)), f.x),
        lerp(hash12(i + float2(0, 1)), hash12(i + 1), f.x), f.y);
}
