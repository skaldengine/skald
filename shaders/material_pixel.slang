#pragma once
#include "common.slang"
#include "geometry_triangle.slang"
#include "paint_cover.slang"
#include "view.slang"

static bool RICH = false;
static bool STUCK = true;
static bool FINE = true;
#ifdef OWN
static bool BARE = false;
#else
static const bool BARE = false;
#endif
static bool SPARE_HIDDEN = false;
static bool SPARE_SIDE = false;
static bool SPARE_DRY = false;
void spare(Scene f) {
    SPARE_HIDDEN = saves(f, T_MATERIALS_HIDDEN);
    SPARE_SIDE = saves(f, T_MATERIALS_SIDE);
    SPARE_DRY = saves(f, T_MATERIALS_DRY);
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
    Cover cover;
};
void hide(inout Work w, float k, float share, float top = 0) {
    if (w.special == K_PAINT * 4)
        w.cover = covered(w.cover, k, share, top);
    else if (k > .5)
        w.special = top;
}

bool is_soft(Work w) { return w.sss > (w.special == LEAF * 4 ? 0 : .3); }

float3 stretch(InstanceView i) {
    return max(float3(length(float3(i.m0.x, i.m1.x, i.m2.x)), length(float3(i.m0.y, i.m1.y, i.m2.y)),
        length(float3(i.m0.z, i.m1.z, i.m2.z))), 1e-4);
}
float3 stretch(Work w) {
    return (w.m.flags & M_METRES) != 0 && !given(w.i.skinned) ? stretch(w.i) : 1;
}

struct GOut {
    float4 albedo;
    float4 normal;
    float4 material;
    float3 motion;
    float4 emissive;
};

float3 motion_of(Scene f, VOut v) {
    float4 q = mul(f.vp_prev, float4(v.world + v.shift, 1));
    float2 ndc = v.pixel * f.res_inv * 2 - 1;
    return float3((q.xy / q.w - (ndc - f.jitter * 2 * f.res_inv)) * .5, drift_of(f, v.shift));
}
float relief_end(Scene f, float height) { return min(height * f.lod_px * .5, 45); }
float relief_fade(Scene f, float height, float dist) {
    float end = relief_end(f, height);
    return smoothstep(end, end * .55, dist);
}
