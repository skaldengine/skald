#pragma once
#include "common.slang"

static const uint MIST_SIDE = 32;

int mist_field(float4 at, float3 p) {
    float2 q = (p.xz - at.xy) * at.zw;
    if (!(all(q >= 0) && all(q < MIST_SIDE))) return -1;
    return int(uint(q.y) * MIST_SIDE + uint(q.x));
}
uint mists_all(Frame* f) { return f->mists_n == 0 ? 0 : 0xffffffffu >> (32 - f->mists_n); }
uint mists_here(Frame* f, float3 p) {
    if (!given(f->mist_map)) return mists_all(f);
    int k = mist_field(f->mist_map->cells_at, p);
    return k < 0 ? mists_all(f) : f->mist_map->cells[k];
}
uint mists_near(Frame* f, float3 o) {
    if (!given(f->mist_map)) return mists_all(f);
    int k = mist_field(f->mist_map->rays_at, o);
    return k < 0 ? 0 : f->mist_map->rays[k];
}
