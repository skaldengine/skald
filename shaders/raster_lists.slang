#pragma once
#include "field_types.slang"
#include "geometry_shared.slang"
#include "raster_far_slots.slang"

static const uint NODES = 1 << 17;
static const uint CLUSTERS = 1 << 18;
static const uint SOLID = CLUSTERS / 8 * 5;
static const uint PAGES = 1 << 18;
static const uint ANSWERS = 1 << 15;
static const uint FEW = 1 << 17;
static const uint CORNERS = 372;
static const uint FEW_CORNERS = 96;
static const uint Q_FEW = 42;

static const uint COUNTERS = 64;
static const uint AT_NODES = COUNTERS;
static const uint AT_CLUSTERS = AT_NODES + NODES * 4;
static const uint AT_RETRY = AT_CLUSTERS + CLUSTERS * 2;
static const uint AT_LATE_NODES = AT_RETRY + CLUSTERS * 2;
static const uint AT_LATE_THINGS = AT_LATE_NODES + NODES * 2;
static const uint AT_FEED = AT_LATE_THINGS + NODES;
static const uint AT_ASKED = AT_FEED + PAGES;
static const uint AT_ANSWERS = AT_ASKED + PAGES;

struct Push {
    Ref<Frame> f;
    Ref<uint> work;
    Ref<uint2> visible;
    Ref<uint4> orders;
    Ref<Field> fields;
    Ref<uint2> blocks;
    Ref<Instance> rows;
    uint phase;
    uint level;
    uint2 pyramid_size;
    uint pyramid_mips;
    uint first_row;
    uint most_rows;
    float far_px;
    uint pyramid;
};
PASS(Push);

[ForceInline] Scene here() { return scene(pc.f); }

#ifdef WEB
#ifdef RASTER_DRAWS
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] StructuredBuffer<uint4> ORDERS;
#else
[[vk::binding(0, 2)]] RWStructuredBuffer<Atomic<uint>> WORK;
[[vk::binding(1, 2)]] RWStructuredBuffer<uint2> VISIBLE;
[[vk::binding(2, 2)]] RWStructuredBuffer<uint4> ORDERS;
[[vk::binding(3, 2)]] Texture2D<float> PYRAMID;

uint word(uint at) { return WORK[at].load(); }
void set_word(uint at, uint v) { WORK[at].store(v); }
uint add_word(uint at, uint n) { return WORK[at].add(n); }
uint raise_word(uint at, uint v) { return WORK[at].max(v); }
void put_visible(uint at, uint2 v) { VISIBLE[at] = v; }
void put_order(uint q, uint4 v) { ORDERS[q] = v; }
uint page_entry(uint id) { return SCENE_TABLE.Load<Ref<uint>>(here().pages.at)[id]; }
float pyramid_at(int3 at) { return PYRAMID.Load(at); }
#endif
uint2 visible_at(uint at) { return VISIBLE[at]; }
uint4 order_at(uint q) { return ORDERS[q]; }
#else
uint word(uint at) { return pc.work[at]; }
void set_word(uint at, uint v) { pc.work[at] = v; }
uint add_word(uint at, uint n) {
    uint old;
    InterlockedAdd(pc.work[at], n, old);
    return old;
}
uint raise_word(uint at, uint v) {
    uint old;
    InterlockedMax(pc.work[at], v, old);
    return old;
}
void put_visible(uint at, uint2 v) { pc.visible[at] = v; }
void put_order(uint q, uint4 v) { pc.orders[q] = v; }
uint page_entry(uint id) { return pages(here()).table[id]; }
float pyramid_at(int3 at) { return T2[pc.pyramid].Load(at).x; }
uint2 visible_at(uint at) { return pc.visible[at]; }
uint4 order_at(uint q) { return pc.orders[q]; }
#endif

#if !defined(WEB) || !defined(RASTER_DRAWS)
uint append(uint q, uint n, uint per) { return add_word(q, n); }
uint count_of(uint q) { return word(q); }

uint2 pair(uint first, uint k) { return uint2(word(first + k * 2), word(first + k * 2 + 1)); }
void put_pair(uint first, uint k, uint2 v) {
    set_word(first + k * 2, v.x);
    set_word(first + k * 2 + 1, v.y);
}
uint room_for(uint q) { return q == Q_FEW ? FEW : q == Q_SOLID ? SOLID : CLUSTERS - SOLID; }
uint node_room() { return NODES; }
uint cluster_room() { return CLUSTERS; }
uint2 node_at(uint list, uint k) { return pair(AT_NODES, list * NODES + k); }
void put_node(uint list, uint k, uint2 v) { put_pair(AT_NODES, list * NODES + k, v); }
uint2 late_node_at(uint k) { return pair(AT_LATE_NODES, k); }
void put_late_node(uint k, uint2 v) { put_pair(AT_LATE_NODES, k, v); }
uint late_thing_at(uint k) { return word(AT_LATE_THINGS + k); }
void put_late_thing(uint k, uint v) { set_word(AT_LATE_THINGS + k, v); }
uint2 cluster_entry(uint k) { return pair(AT_CLUSTERS, k); }
void put_cluster(uint k, uint2 v) { put_pair(AT_CLUSTERS, k, v); }
uint2 retry_at(uint k) { return pair(AT_RETRY, k); }
void put_retry(uint k, uint2 v) { put_pair(AT_RETRY, k, v); }

uint2 pyramid_size() { return pc.pyramid_size; }
uint pyramid_mips() { return pc.pyramid_mips; }
float farthest(float2 lo, float2 hi, float mip) {
    int m = int(mip);
    int2 last = max(int2(pc.pyramid_size) >> m, 1) - 1;
    float2 size = float2(last + 1);
    int2 a = clamp(int2(lo * size), 0, last), b = clamp(int2(hi * size), 0, last);
    return min(min(pyramid_at(int3(a, m)), pyramid_at(int3(b, m))),
        min(pyramid_at(int3(a.x, b.y, m)), pyramid_at(int3(b.x, a.y, m))));
}
#endif
