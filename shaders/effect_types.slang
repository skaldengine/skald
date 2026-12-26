#pragma once
#include "common.slang"
#include "flow_grid.slang"

struct Part {
    float3 pos;
    float age;
    float3 vel;
    float life;
    uint kind;
    uint flags;
    float size;
    float turn;
    uint2 tint;
    uint seen;
    uint lamp_dir;
    uint2 lamp;
    uint plane_n;
    float plane_d;
};
static const uint P_REST = 1;
static const uint P_HIT = 2;
static const uint P_LIT = 4;
static const uint P_PLANE = 8;

struct FxKind {
    uint2 color[16];
    uint size[8];
    uint look, flags;
    float gravity, drag;
    float wind, swirl, swirl_scale, swirl_speed;
    float bounce, ground, lit, stretch;
    float spin, soft;
    uint child, childs;
    uint2 palette[6];
    uint palette_n;
    float follow;
    float pull, orbit;
    float3 pull_at;
    float pull_range;
    float trail, trail_width;
    uint own;
    float sweep;
};
static const uint L_SMOKE = 0, L_GLOW = 1, L_CHUNK = 2, L_SPARK = 3, L_FLAME = 4, L_DROP = 5, L_LEAF = 6, L_MOTE = 7;
static const uint L_FLASH = 8, L_STAR = 9, L_SHARD = 10, L_PAPER = 11, L_BUBBLE = 12;
static const uint L_RING = 13, L_SHELL = 14, L_COIN = 15, L_ARC = 16, L_RUNE = 17, L_CRACK = 18, L_STAIN = 19;
static const uint L_VORTEX = 20, L_ZAP = 21;
static const uint L_HAZE = 22, L_SHOCK = 23;
static const uint HIT = 7, HIT_SLIDE = 1, HIT_BOUNCE = 2, HIT_LAND = 3, HIT_DIE = 4;
static const uint FX_SINKS = 8, FX_FLOATS = 16, FX_CHILD_HIT = 32, FX_CHILD_END = 64, FX_WATER = 128;
static const uint FX_SINK = 256;

struct FxBatch {
    float3 pos;
    uint count;
    float3 step;
    uint kind;
    float3 area;
    uint shape;
    float3 vel;
    float spread;
    float4 rot;
    float4 tint;
    float2 life;
    float2 size;
    float age, span, outward;
    uint seed;
    uint first;
    uint home;
    uint thing;
    uint tris;
};
struct FxHome {
    float3 pos;
    float scale;
    float4 rot;
    float3 last;
    uint pad;
    float4 last_rot;
};
struct FxGust {
    float3 pos;
    float radius;
    float power;
    float front;
    float age;
    uint pad;
};
struct FxTrail {
    uint owner;
    uint head;
    uint2 pad;
    float4 at[16];
};
static const uint TRAILS = 4096, TRAIL = 16;
struct FxWorld {
    FxBatch* models;
    FxHome* homes;
    FxGust* gusts;
    FxTrail* trails;
    uint* trailing;
    FlowGrid* flows;
    uint gusts_n;
    uint flows_n;
};
struct FxEvent {
    float3 pos;
    uint model;
    float3 n;
    uint seed;
};
static const uint EVENTS = 4096;
static const uint BINS = 1024;
struct FxCount {
    int free_n;
    uint alive[2];
    uint events;
    uint3 step_args;
    uint shown;
    uint3 child_args;
    uint trail_next;
    uint4 draw;
    uint3 show_args;
    uint pad1;
    uint trail_verts;
    uint3 trail_rest;
    uint bins[BINS];
};

struct Push {
    Frame* f;
    Part* parts;
    uint* lists;
    FxCount* count;
    FxKind* kinds;
    FxBatch* batches;
    FxWorld* world;
    FxEvent* events;
    uint depth, sheet_a, sheet_b, flow;
    uint n, cap;
    float dt;
    uint at;
    float3 wind;
    uint pane;
    float3 shift;
    uint batches_n;
};
[[vk::push_constant]] Push pc;

#ifdef RASTER
float half_of(uint v) { return unpackHalf2x16ToFloat(v & 0xffff).x; }
float4 half4_of(uint2 p) { return float4(unpackHalf2x16ToFloat(p.x), unpackHalf2x16ToFloat(p.y)); }
uint2 to_half4(float4 v) { return uint2(packHalf2x16(v.xy), packHalf2x16(v.zw)); }
#else
float half_of(uint v) { return f16tof32(v); }
float4 half4_of(uint2 p) { return float4(f16tof32(p.x), f16tof32(p.x >> 16), f16tof32(p.y), f16tof32(p.y >> 16)); }
uint2 to_half4(float4 v) {
    uint4 h = f32tof16(v);
    return uint2(h.x | h.y << 16, h.z | h.w << 16);
}
#endif
float4 color_over(FxKind* k, float q) {
    float x = saturate(q) * 15;
    uint i = min(uint(x), 14u);
    return lerp(half4_of(k->color[i]), half4_of(k->color[i + 1]), x - i);
}
float size_at(FxKind* k, uint i) { return half_of(k->size[i >> 1] >> ((i & 1) * 16)); }
float size_over(FxKind* k, float q) {
    float x = saturate(q) * 15;
    uint i = min(uint(x), 14u);
    return lerp(size_at(k, i), size_at(k, i + 1), x - i);
}
FxKind* kind_of(Part p) { return pc.kinds + (p.kind & 0xffff); }
uint home_of(Part p) { return p.kind >> 16; }
float3 turned(float4 q, float3 v) { return v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
bool lies(uint look) { return look == L_RING || (look >= L_ARC && look <= L_VORTEX); }
