#pragma once
#include "geometry_shared.slang"
#include "portrait_types.slang"

struct Queue {
    uint x, y, z;
    uint n;
};
struct Lists {
    Queue q[41];
    uint bins[64];
    uint starts[64];
};
struct Seed {
    float3 pos;
    float scale;
    int16_t rot[4];
    uint16_t kind;
    uint16_t variation;
    uint paint;
};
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
    Seed* seeds;
    float4* blocks;
    Kind* kinds;
    uint count;
    uint block_count;
    float snow;
    float far;
    uint rt;
    float least;
    float fewer;
    float reach;
    Walker* walkers;
    Gait* gaits;
    float part;
    float was;
    float time;
    uint pad_w;
    uint* paints;
    float2* marks;
    float2 limit;
};

struct Sieve {
    Lists* l;
    uint2* nodes[2];
    uint2* clusters;
    uint2* visible;
    uint2* retry;
    uint2* late_nodes;
    uint* late_things;
    uint2* answer;
    uint max_nodes;
    uint max_clusters;
    uint max_solid;
    uint max_answer;
    uint hzb;
    uint hzb_mips;
    uint2 hzb_size;
    Field* fields;
    uint2* blocks;
    uint2* late_seeds;
    uint first_row;
    uint max_rows;
    uint max_late;
    uint max_dice;
    uint2* dice;
    uint max_patches;
    uint max_portraits;
    Portrait* portraits;
    float far_px;
    float lit;
    uint* own_px;
};
struct Push {
    Frame* f;
    Sieve* w;
    uint phase;
    uint level;
    uint vis;
    uint2 size;
    uint dst[5];
};
[[vk::push_constant]] Push pc;

uint append(uint q, uint n, uint per) {
    uint all = WaveActiveSum(n), at = 0;
    Queue* k = &pc.w->l->q[q];
    if (WaveIsFirstLane()) InterlockedAdd(k->n, all, at);
    at = WaveReadLaneFirst(at);
    if (WaveIsFirstLane() && all > 0) {
        uint g = (at + all + per - 1) / per;
        InterlockedMax(k->x, min(g, WIDE));
        InterlockedMax(k->y, (g - 1) / WIDE + 1);
    }
    return at + WavePrefixSum(n);
}

[ForceInline] Scene here() { return scene(pc.f); }
[ForceInline] uint count_of(uint q) { return pc.w->l->q[q].n; }
[ForceInline] uint node_room() { return pc.w->max_nodes; }
[ForceInline] uint cluster_room() { return pc.w->max_clusters; }
[ForceInline] uint2 node_at(uint list, uint k) { return pc.w->nodes[list][k]; }
[ForceInline] void put_node(uint list, uint k, uint2 v) { pc.w->nodes[list][k] = v; }
[ForceInline] uint2 late_node_at(uint k) { return pc.w->late_nodes[k]; }
[ForceInline] void put_late_node(uint k, uint2 v) { pc.w->late_nodes[k] = v; }
[ForceInline] uint late_thing_at(uint k) { return pc.w->late_things[k]; }
[ForceInline] void put_late_thing(uint k, uint v) { pc.w->late_things[k] = v; }
[ForceInline] uint2 cluster_entry(uint k) { return pc.w->clusters[k]; }
[ForceInline] void put_cluster(uint k, uint2 v) { pc.w->clusters[k] = v; }
[ForceInline] uint2 retry_at(uint k) { return pc.w->retry[k]; }
[ForceInline] void put_retry(uint k, uint2 v) { pc.w->retry[k] = v; }
[ForceInline] uint page_entry(uint id) { return pc.f->pages->table[id]; }
[ForceInline] uint2 pyramid_size() { return pc.w->hzb_size; }
[ForceInline] uint pyramid_mips() { return pc.w->hzb_mips; }
[ForceInline] float farthest(float2 lo, float2 hi, float mip) {
    Texture2D<float4> h = T2[pc.w->hzb];
    return min(min(h.SampleLevel(S_MIN, lo, mip).x, h.SampleLevel(S_MIN, hi, mip).x),
        min(h.SampleLevel(S_MIN, float2(lo.x, hi.y), mip).x, h.SampleLevel(S_MIN, float2(hi.x, lo.y), mip).x));
}
