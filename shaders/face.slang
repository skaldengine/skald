#pragma once
#include "scene_ref.slang"

struct Face {
    Ref<uint> slot;
    Ref<int> now;
    Ref<int> prev;
    uint2 pad;
    float4 folds[4];
    float wet;
    float tears;
    float flush;
    float pupil;
};

#ifndef WEB
static const float FACE_ONE = 16777216;

float2x3 face_move(uint* slot, int* sum, uint v) {
    uint s = slot[v];
    if (sum == nullptr || s == 0xffffffff) return float2x3(0);
    int* p = sum + s * 6;
    return float2x3(float3(p[0], p[1], p[2]), float3(p[3], p[4], p[5])) / FACE_ONE;
}
#endif

static const uint M_SKIN = 1u << 20;
static const uint M_TEETH = 1u << 21;
static const uint M_EYE = 1u << 22;
static const uint M_HAIR = 1u << 23;
static const uint M_FOLD_MAPS = 1u << 24;
static const uint M_BODY = M_SKIN | M_TEETH | M_EYE | M_HAIR;

static const float K_STAY = 1 / 255.;
static const float K_POOL = 2 / 255.;
static const float K_SKIN = 5 / 255.;
static const float K_HAIR = 10 / 255.;
static const float K_EYE = 15 / 255.;
static const float K_FUR = 22 / 255.;
static const float K_PAINT = 29 / 255.;
static const float K_FABRIC = 36 / 255.;
static const float K_FABRIC_SOFT = 58 / 255.;
bool is_fabric(float w) { return w > 34.5 / 255. && w < 59.5 / 255.; }
bool is_kind(float w, float k) { return abs(w - k) < .008; }
bool is_stay(float w) { return abs(w - K_STAY) < .002; }
bool is_pool(float w) { return abs(w - K_POOL) < .002; }

float3 through_skin(float mm) { return exp(-mm * float3(.28, .85, 1.3)); }
float3 through_red(float r) { return pow(max(r, 1e-5), float3(1, 3.04, 4.64)); }
