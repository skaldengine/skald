#pragma once
#include "common.slang"
#include "geometry_triangle.slang"
#include "paint_cover.slang"
#include "stretched.slang"
#include "view.slang"

static bool RICH = false;
static bool STUCK = true;
static bool FINE = true;
#ifdef OWN
static bool BARE = false;
#else
static const bool BARE = false;
#endif
#ifdef OWN_PAINTS
#define STILL false
#else
#define STILL BARE
#endif
static bool ON_LAND = false;
static bool SNOWY = false;
static float2 KEEPS = 1;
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
    float3 sizes;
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

float3 stretch(InstanceView i) { return stretch(i.m0, i.m1, i.m2); }
bool uneven(Work w) { return (w.i.flags & I_STRETCHED) != 0; }
bool metres(Work w) { return (w.m.flags & M_METRES) != 0 && !given(w.i.skinned); }
float3 sizes(Work w) { return uneven(w) || metres(w) ? stretch(w.i) : 1; }
float3 stretch(Work w) { return metres(w) ? w.sizes : 1; }
float3 bring(Work w, float3 g) {
    bool wide = uneven(w);
    if (wide) g = g * w.i.scale / w.sizes;
    g = carried(w.i.m0, w.i.m1, w.i.m2, g);
    return wide ? along(w.n, g) : g;
}
float3 set_down(Work w, VOut v, float3 r, float3 n) {
    float3 o;
    if (given(w.i.skinned)) {
        float3 rt = normalize(v.rest_t - r * dot(r, v.rest_t)), rb = cross(r, rt);
        float s3 = v.tangent.w;
        o = w.t * dot(n, rt) + w.b * s3 * dot(n, rb) + w.n * dot(n, r);
    } else {
        if (uneven(w)) {
            float up = dot(n, r);
            float3 now = normalize(v.rest / w.sizes);
            n = now * up + along(now, n - r * up);
        }
        o = carried(w.i.m0, w.i.m1, w.i.m2, n / w.sizes);
    }
    return normalize(o);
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
