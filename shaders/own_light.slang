#pragma once
#include "own_api.slang"

namespace own {

struct Lit {
    float3 color;
    float3 normal;
    float rough;
    float metal;
    float ao;
    float3 sun;
    float3 sun_dir;
    float lit;
    float3 around;
    float3 mirror;
    float3 glow;
    float3 usual;
    float3 world;
    float3 view;
    float3 eye;
    float distance;
    float2 uv;
    int2 id;
    float white;
    float time;
};
}
