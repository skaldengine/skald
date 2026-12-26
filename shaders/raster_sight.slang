#pragma once
#include "scene_ref.slang"

struct Sight {
    float4x4 vp;
    float4 sides[5];
    float4 to_light;
    float3 mid;
    float reach;
    float texel;
    float spread;
    uint2 corner;
};
