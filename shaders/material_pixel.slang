#pragma once
#include "common.slang"
#include "geometry_triangle.slang"

static bool RICH = false;
static bool STUCK = true;
static bool SPARE_HIDDEN = false;
static bool SPARE_SIDE = false;
static bool SPARE_DRY = false;
static uint CUT = 0;
bool cut(uint k) { return (CUT >> k & 1) != 0; }
void spare(Scene f) {
    SPARE_HIDDEN = saves(f, T_MATERIALS_HIDDEN);
    SPARE_SIDE = saves(f, T_MATERIALS_SIDE);
    SPARE_DRY = saves(f, T_MATERIALS_DRY);
    CUT = f.tests_b >> 8;
}
struct Surf {
    float3 base;
    float height;
    float3 n;
    float ao, rough, metal, mask;
};

struct Work {
    Scene f;
    InstanceView i;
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

float relief_end(Scene f, float height) { return min(height * f.lod_px * .5, 45); }
float relief_fade(Scene f, float height, float dist) {
    float end = relief_end(f, height);
    return smoothstep(end, end * .55, dist);
}
