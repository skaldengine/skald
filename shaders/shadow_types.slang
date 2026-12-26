#pragma once
#include "scene_ref.slang"

struct Cascade {
    float4 across;
    float4 down;
    float4 near;
    float4 busy;
    float3 heart;
    float texel;
    float reach;
    float range;
    uint still;
    uint moving;
};
struct LampMap {
    float3 side;
    float near;
    float3 up;
    float open;
    float3 dir;
    float size;
    float3 pos;
    uint one;
    uint faces[6];
    float wide;
    uint pad;
};
struct Shades {
    Ref<Cascade> maps;
    Ref<LampMap> lamps;
    Ref<uint> of_lamp;
    uint count;
    uint size;
    uint soft;
    uint pad;
};
