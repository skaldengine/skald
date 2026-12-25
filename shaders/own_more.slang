#pragma once
#include "own_api.slang"

namespace own {

struct Particle {
    float2 uv;
    float age;
    float random;
    float4 color;
    float3 light;
    float size;
    float3 world;
    float3 view;
    float distance;
    float time;
    float room;
    float soft;
    float pixel;
};
struct Ribbon {
    float2 uv;
    float way;
    int part;
    float4 color;
    float3 world;
    float distance;
    float time;
    float room;
    float pixel;
};
}

float4 own_clean(float4 c) {
    if (!all(isfinite(c))) return 0;
    return float4(clamp(c.rgb, 0, 6e4), saturate(c.a));
}
