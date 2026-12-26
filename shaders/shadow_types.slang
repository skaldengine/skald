#pragma once
#include "scene_ref.slang"

struct Cascade {
    float4 across;
    float4 down;
    float4 near;
    float4 busy;
    float texel;
    float reach;
    float range;
    uint still;
    uint moving;
    uint3 pad;
};
struct Shades {
    Ref<Cascade> maps;
    uint count;
    uint size;
    uint soft;
    uint pad;
};
