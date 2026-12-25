#pragma once
#include "cluster.slang"
#include "common.slang"
#include "math.slang"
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
static const uint Q_NODES = 0;
static const uint Q_CLUSTERS = 16;
static const uint Q_SOLID = 18;
static const uint Q_CUT = 20;
static const uint Q_RETRY = 22;
static const uint Q_LATE_NODES = 23;
static const uint Q_LATE_THINGS = 24;
static const uint Q_PAGES = 25;
static const uint Q_BLOCKS = 26;
static const uint Q_LATE_SEEDS = 27;
static const uint Q_ROWS = 28;
static const uint Q_LATE_BLOCKS = 29;
static const uint Q_BLOCKS_AGAIN = 30;
static const uint Q_TRIS = 31;
static const uint Q_DICE = 32;
static const uint Q_PATCH = 34;
static const uint Q_LEAVING = 36;
static const uint Q_PORTRAIT = 37;
static const uint Q_ORDER = 39;
static const uint Q_OWN = 40;
static const uint WIDE = 256;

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

float3 obj_center(Instance* i, float4 s) {
    return i->skinned != nullptr ? i->origin.xyz + s.xyz * i->origin.w : xform(i->m0, i->m1, i->m2, s.xyz);
}
