#define RASTER
#include "math.slang"
#include "raster_water_types.slang"

struct Push {
    Ref<Frame> f;
    Ref<Pool> pools;
    Ref<Bank> banks;
    Ref<Piece> pieces;
    float4 frame;
    uint eye_pool;
    uint mirror;
    uint waves;
    uint depth;
    uint face;
    uint front;
    uint before;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<Pool> POOLS;
[[vk::binding(1, 2)]] StructuredBuffer<Bank> BANKS;
[[vk::binding(2, 2)]] StructuredBuffer<Piece> PIECES;
[[vk::binding(3, 2)]] Texture2D<float4> WAVES;
[[vk::binding(4, 2)]] Texture2D<float> DEPTH;
[[vk::binding(5, 2)]] Texture2D<float4> FACE;
[[vk::binding(6, 2)]] Texture2D<float> FRONT;
[[vk::binding(7, 2)]] Texture2D<float4> BEFORE;
Pool pool_at(uint i) { return POOLS[i]; }
Bank bank_at(uint i) { return BANKS[i]; }
Piece piece_at(uint i) { return PIECES[i]; }
float4 tile_at(float2 uv, float level) { return WAVES.SampleLevel(S_REPEAT, uv, level); }
float front_at(int2 px) { return DEPTH.Load(int3(px, 0)); }
float4 face_at(int2 px) { return FACE.Load(int3(px, 0)); }
float water_front(int2 px) { return FRONT.Load(int3(px, 0)); }
float3 before_at(float2 uv) { return BEFORE.SampleLevel(S_LINEAR, uv, 0).rgb; }
#else
Pool pool_at(uint i) { return pc.pools[i]; }
Bank bank_at(uint i) { return pc.banks[i]; }
Piece piece_at(uint i) { return pc.pieces[i]; }
float4 tile_at(float2 uv, float level) { return T2[pc.waves].SampleLevel(S_REPEAT, uv, level); }
float front_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
float4 face_at(int2 px) { return T2[pc.face].Load(int3(px, 0)); }
float water_front(int2 px) { return T2[pc.front].Load(int3(px, 0)).x; }
float3 before_at(float2 uv) { return T2[pc.before].SampleLevel(S_LINEAR, uv, 0).rgb; }
#endif

#include "raster_water_face.slang"
#include "raster_water_light.slang"
