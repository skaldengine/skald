#pragma once
#include "cluster_grow.slang"
#include "geometry_shared.slang"

static const uint S_NODES = 0;
static const uint S_CLUSTERS = 8;
static const uint S_SOLID = 16;
static const uint S_CUT = 32;
static const uint S_TRIS = 48;

static const uint COUNTERS = 64;
static const uint NODES = 1 << 16;
static const uint CLUSTERS = 1 << 16;
static const uint ROOM = 1 << 14;
static const uint SOLID = ROOM / 8 * 5;
static const uint CORNERS = 372;
static const uint AT_CLUSTERS = COUNTERS + NODES * 4;

static const uint ASK_NODES = 1 << 17;
static const uint ASK_CLUSTERS = 1 << 18;
static const uint PAGES = 1 << 18;
static const uint AT_FEED = COUNTERS + ASK_NODES * 7 + ASK_CLUSTERS * 4;
static const uint AT_ASKED = AT_FEED + PAGES;

struct Sight {
    float4x4 vp;
    float4 sides[5];
    float4 to_light;
    float3 mid;
    float reach;
    float texel;
    float spread;
    uint2 corner;
};
struct Push {
    Ref<Frame> f;
    Ref<Sight> sights;
    Ref<uint> seeds;
    Ref<uint> work;
    Ref<uint2> visible;
    Ref<uint4> orders;
    Ref<uint> asks;
    uint level;
    uint count;
};
PASS(Push);

[ForceInline] Scene here() { return scene(pc.f); }
[ForceInline] View<Sight> sight(uint k) { return view(pc.sights, k); }
static const uint THINGS = 0xfffff;
uint sight_of(uint x) { return x >> 20 & 15; }

#ifdef WEB
#ifdef SHADOW_DRAWS
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
#else
[[vk::binding(0, 2)]] RWStructuredBuffer<Atomic<uint>> WORK;
[[vk::binding(1, 2)]] RWStructuredBuffer<uint2> VISIBLE;
[[vk::binding(2, 2)]] RWStructuredBuffer<uint4> ORDERS;
[[vk::binding(3, 2)]] RWStructuredBuffer<Atomic<uint>> ASKS;

uint word(uint at) { return WORK[at].load(); }
void set_word(uint at, uint v) { WORK[at].store(v); }
uint add_word(uint at, uint n) { return WORK[at].add(n); }
void put_visible(uint at, uint2 v) { VISIBLE[at] = v; }
void put_order(uint q, uint4 v) { ORDERS[q] = v; }
void set_ask(uint at, uint v) { ASKS[at].store(v); }
uint add_ask(uint at, uint n) { return ASKS[at].add(n); }
uint raise_ask(uint at, uint v) { return ASKS[at].max(v); }
uint page_entry(uint id) { return SCENE_TABLE.Load<Ref<uint>>(here().pages.at)[id]; }
#endif
uint2 visible_at(uint at) { return VISIBLE[at]; }
#else
uint word(uint at) { return pc.work[at]; }
void set_word(uint at, uint v) { pc.work[at] = v; }
uint add_word(uint at, uint n) {
    uint old;
    InterlockedAdd(pc.work[at], n, old);
    return old;
}
void put_visible(uint at, uint2 v) { pc.visible[at] = v; }
void put_order(uint q, uint4 v) { pc.orders[q] = v; }
void set_ask(uint at, uint v) { pc.asks[at] = v; }
uint add_ask(uint at, uint n) {
    uint old;
    InterlockedAdd(pc.asks[at], n, old);
    return old;
}
uint raise_ask(uint at, uint v) {
    uint old;
    InterlockedMax(pc.asks[at], v, old);
    return old;
}
uint page_entry(uint id) { return pages(here()).table[id]; }
uint2 visible_at(uint at) { return pc.visible[at]; }
#endif

uint room_at(uint view, bool cut, uint nr) { return view * ROOM + (cut ? ROOM - 1 - nr : nr); }
