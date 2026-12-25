#pragma once
#include "common.slang"

static bool RICH = false;
static bool STUCK = true;
static bool SPARE_HIDDEN = false;
static bool SPARE_SIDE = false;
static bool SPARE_DRY = false;
void spare(Frame* f) {
    SPARE_HIDDEN = saves(f, T_MATERIALS_HIDDEN);
    SPARE_SIDE = saves(f, T_MATERIALS_SIDE);
    SPARE_DRY = saves(f, T_MATERIALS_DRY);
}
struct VOut {
    float2 pixel;
    float3 world, dwx, dwy;
    float3 place;
    float3 local, dlx, dly;
    float2 uv, dux, duy;
    float3 geo, normal;
    float4 tangent;
    float4 color;
    float bend;
    float3 shift;
    float3 rest, rest_t;
    uint2 ids;
};

struct Surf {
    float3 base;
    float height;
    float3 n;
    float ao, rough, metal, mask;
};

struct Work {
    Frame* f;
    Instance* i;
    Material m;
    float3 n, t, b;
    float3 view;
    float dist;
    float bias;
    float3 wx, wy;
    float3 lx, ly;
    float2 ux, uy;
    Surf s;
    float3 emissive;
    float3 geo;
    float sparkle, sss, special;
    float snowed;
};

struct GOut {
    float4 albedo;
    float4 normal;
    float4 material;
    float2 motion;
    float4 emissive;
};

float relief_end(Frame* f, float height) { return min(height * f->lod_px * .5, 45); }
float relief_fade(Frame* f, float height, float dist) {
    float end = relief_end(f, height);
    return smoothstep(end, end * .55, dist);
}
