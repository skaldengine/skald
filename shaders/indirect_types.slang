#pragma once
#include "scene_ref.slang"

struct Room {
    float3 pos;
    float amount;
    float3 half_;
    float fade;
    float2 turn;
    float2 pad;
};
struct Spot3 {
    uint2 at;
    uint in_;
    uint normal;
    uint2 light;
};
struct CacheCount {
    uint list;
    uint used;
    uint pad[2];
};
static const uint VOL_LEVELS = 5;
struct Indirect {
    Ref<Room> rooms;
    uint rooms_n;
    float indoor;
    Ref<uint> keys;
    Ref<uint> seen;
    Ref<Spot3> cells;
    Ref<CacheCount> now;
    Ref<CacheCount> last;
    Ref<uint> list;
    float4 vol[5];
    uint2 vol_tex[5];
    uint on;
    float fresh;
};
static const uint CACHE_N = 1u << 19;
static const uint CACHE_LIT = 16384;
static const int3 VOL_SIZE = int3(24, 16, 24);
