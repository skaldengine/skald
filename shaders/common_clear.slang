#pragma once
#include "scene_ref.slang"

#ifdef NO_CLEAR
static const bool CLEAR = false;
#else
static const bool CLEAR = true;
#endif
static const uint I_GLASS = 128;
static const uint I_CLEAR = 64;
static const uint M_GLASS = 1u << 14;
static const uint SHOWN = 64;

struct Glass {
    float3 absorb;
    uint kind;
    float3 haze_color;
    float haze;
    float ior, rough, dispersion, thick;
    float dirt, scratches, flaws, flaw_size;
    float wavy, scale, opacity, rim;
    float rim_power, soft, edge, distort;
    float3 flow;
    float ragged;
    uint add, pattern, bounces, textured;
};
static const uint G_SOLID = 1;
static const uint G_PANE = 2;
static const uint G_VEIL = 4;

struct Decal {
    float4 m0, m1, m2;
    float4 uv;
    float3 tint;
    uint material;
    float alpha;
    float color, normal, rough, metal;
    float wet;
    float glow;
    float angle;
    float edge, ragged;
    float born, ends, fade_in, fade;
    float seed;
    uint own;
};
static const uint WIPER = 0xffffffff;

#define CLEAR_FRAME uint glass_n, glass_tint, glass_depth, decals_n; Ref<Decal> decals; uint glass_mask, tests_b; \
    Address clear_world, decal_world;
