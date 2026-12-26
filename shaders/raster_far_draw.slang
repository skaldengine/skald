#define RASTER
#include "geometry_shared.slang"
#include "portrait_card.slang"
#include "raster_far_slots.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint> work;
    Ref<uint2> visible;
    Ref<uint4> orders;
    Ref<Portrait> portraits;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] RWStructuredBuffer<Atomic<uint>> WORK;
[[vk::binding(2, 2)]] RWStructuredBuffer<uint4> ORDERS;
uint word(uint at) { return WORK[at].load(); }
void put_order(uint q, uint4 v) { ORDERS[q] = v; }
uint2 visible_at(uint at) { return VISIBLE[at]; }
#else
uint word(uint at) { return pc.work[at]; }
void put_order(uint q, uint4 v) { pc.orders[q] = v; }
uint2 visible_at(uint at) { return pc.visible[at]; }
#endif

[shader("compute")] [numthreads(1, 1, 1)]
void order_far(uint3 id: SV_DispatchThreadID) {
    put_order(Q_PORTRAIT, uint4(6, min(word(Q_PORTRAIT), FAR), 0, 0));
}

struct Card {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint slot: SLOT;
};
[shader("vertex")]
Card far_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) {
    Scene f = scene(pc.f);
    uint2 v = visible_at(AT_FAR + nr);
    Card o;
    o.slot = AT_FAR + nr;
    o.pos = portrait_corner(f, instance(f, thing_of(v)), view(pc.portraits, v.y), at < 3 ? at : at == 3 ? 1 : 7 - at);
    return o;
}

[shader("fragment")]
Marked far_fs(Card v) {
    Scene f = scene(pc.f);
    uint2 c = visible_at(v.slot);
    bool gone;
    Marked o = portrait_marked(f, instance(f, thing_of(c)), view(pc.portraits, c.y), v.slot, v.pos, gone);
    if (gone) discard;
    return o;
}
