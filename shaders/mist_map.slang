#pragma once
#include "common.slang"

static const uint MIST_SIDE = 32;
struct MistMap {
    float4 cells_at;
    float4 rays_at;
    uint cells[1024];
    uint rays[1024];
};
MistMap* mist_map(Frame* f) { return (MistMap*)(f->mists + f->mists_n); }

int mist_field(float4 at, float3 p) {
    float2 q = (p.xz - at.xy) * at.zw;
    if (!(all(q >= 0) && all(q < MIST_SIDE))) return -1;
    return int(uint(q.y) * MIST_SIDE + uint(q.x));
}
uint mists_here(Frame* f, float3 p) {
    if (f->mists_n == 0) return 0;
    int k = mist_field(mist_map(f)->cells_at, p);
    return k < 0 ? 0xffffffffu >> (32 - f->mists_n) : mist_map(f)->cells[k];
}
uint mists_near(Frame* f, float3 o) {
    if (f->mists_n == 0) return 0;
    int k = mist_field(mist_map(f)->rays_at, o);
    return k < 0 ? 0 : mist_map(f)->rays[k];
}
