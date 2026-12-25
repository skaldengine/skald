#pragma once
#include "own_api.slang"

namespace own {

struct Water {
    float3 color;
    float clear;
    float3 normal;
    float foam;
    float3 foam_color;
    float mirror;
    float3 glow;

    float depth;
    float3 flow;
    float fall;
};
}
