#pragma once
#include "scene_types.slang"

struct Seed {
    float3 pos;
    float scale;
    int16_t rot[4];
    uint16_t kind;
    uint16_t variation;
    uint paint;
};
struct SeedWords {
    float3 pos;
    float scale;
    uint2 rot;
    uint kind;
    uint paint;
};
#ifdef RASTER
typealias SeedRow = SeedWords;
#else
typealias SeedRow = Seed;
#endif
struct Kind {
    uint mesh;
    uint flags;
    float lod_bias;
    float far;
    float limit;
    float amount;
    float reach;
    uint paint;
    uint sheet;
};
struct Walker {
    float3 a;
    float phase;
    float3 b;
    float pace;
    int16_t yaw[2];
    float scale;
    uint16_t gait;
    uint16_t variation;
    uint tint;
};
struct Gait {
    uint first;
    uint count;
    float rate;
    uint pad;
};
struct Field {
    Ref<SeedRow> seeds;
    Ref<float4> blocks;
    Ref<Kind> kinds;
    uint count;
    uint block_count;
    float snow;
    float far;
    uint rt;
    float least;
    float fewer;
    float reach;
    Ref<Walker> walkers;
    Ref<Gait> gaits;
    float part;
    float was;
    float time;
    uint pad_w;
    Ref<uint> paints;
    Ref<float2> marks;
    float2 limit;
};
typealias FieldView = View<Field>;
