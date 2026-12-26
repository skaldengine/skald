#define RASTER
#include "geometry_shared.slang"
#include "portrait_types.slang"
#include "raster_seed.slang"
#include "raster_sight.slang"

static const uint WOOD = 1 << 14;
static const float BEHIND = .005;

struct Push {
    Ref<Frame> f;
    Ref<Sight> sights;
    Ref<Field> fields;
    Ref<uint2> blocks;
    Ref<Portrait> portraits;
    Ref<uint> work;
    Ref<uint2> visible;
    Ref<uint4> orders;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] RWStructuredBuffer<uint2> CHOSEN;
[[vk::binding(2, 2)]] RWStructuredBuffer<Atomic<uint>> WORK;
[[vk::binding(3, 2)]] RWStructuredBuffer<uint4> ORDERS;
uint2 visible_at(uint at) { return VISIBLE[at]; }
void put_visible(uint at, uint2 v) { CHOSEN[at] = v; }
uint trees() { return WORK[0].load(); }
void no_trees() { WORK[0].store(0); }
uint one_more() { return WORK[0].add(1); }
void put_order(uint4 v) { ORDERS[0] = v; }
#else
uint2 visible_at(uint at) { return pc.visible[at]; }
void put_visible(uint at, uint2 v) { pc.visible[at] = v; }
uint trees() { return pc.work[0]; }
void no_trees() { pc.work[0] = 0; }
uint one_more() {
    uint old;
    InterlockedAdd(pc.work[0], 1, old);
    return old;
}
void put_order(uint4 v) { pc.orders[0] = v; }
#endif

[shader("compute")] [numthreads(1, 1, 1)]
void clear_wood(uint3 id: SV_DispatchThreadID) { no_trees(); }

[shader("compute")] [numthreads(64, 1, 1)]
void choose_wood(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    Scene e = scene(pc.f);
    uint2 b = pc.blocks[g.x];
    uint nr = b.y * 64 + t;
    Copy s;
    Kind kind;
    float shrink;
    if (!planted(e, view(pc.fields, b.x), nr, s, kind, shrink) || kind.sheet == NONE) return;
    float4 ball = seed_ball(s, kind, mesh(e, kind.mesh).sphere, shrink);
    View<Sight> eye = view(pc.sights, 0);
    for (uint k = 0; k < 5; k++)
        if (dot(eye.sides[k].xyz, ball.xyz) + eye.sides[k].w < -ball.w) return;
    uint at = one_more();
    if (at < WOOD) put_visible(at, uint2(b.x, nr));
}

[shader("compute")] [numthreads(1, 1, 1)]
void order_wood(uint3 id: SV_DispatchThreadID) { put_order(uint4(6, min(trees(), WOOD), 0, 0)); }

struct Card {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 from: FROM;
    [[vk::location(1)]] nointerpolation float3 way: WAY;
    [[vk::location(2)]] nointerpolation float2 fall: FALL;
    [[vk::location(3)]] nointerpolation float mip: MIP;
    [[vk::location(4)]] nointerpolation uint2 pic: PIC;
};
struct Hidden {
#ifdef WEB
    float depth: SV_Depth;
#else
    float depth: SV_DepthLessEqual;
#endif
};

float3 unturned(float4 a, float4 b, float4 c, float3 v) {
    float3 x = float3(a.x, b.x, c.x), y = float3(a.y, b.y, c.y), z = float3(a.z, b.z, c.z);
    return float3(dot(x, v) / dot(x, x), dot(y, v) / dot(y, y), dot(z, v) / dot(z, z));
}

[shader("vertex")]
Card wood_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) {
    Scene e = scene(pc.f);
    uint2 v = visible_at(nr);
    Card o;
    o.pos = float4(0, 0, 0, 1);
    o.from = o.way = 0;
    o.fall = 0;
    o.mip = 0;
    o.pic = 0;
    Copy s;
    Kind kind;
    float shrink;
    if (!planted(e, view(pc.fields, v.x), v.y, s, kind, shrink)) return o;
    View<Portrait> p = view(pc.portraits, kind.sheet);
    View<Sight> eye = view(pc.sights, 0);
    float size = s.scale * shrink, wide = p.ball.w * PORTRAIT_WIDE, r = wide * size * max(s.girth, 1);
    float4 a, b, c;
    rows_of(s, size, a, b, c);
    float3 mid = xform(a, b, c, p.ball.xyz), sun = eye.to_light.xyz, right, up;
    basis(sun, right, up);
    uint k = at < 3 ? at : at == 3 ? 1 : 7 - at;
    float2 q = float2(k & 1, k >> 1 & 1) * 2 - 1;
    float3 off = sun * r + (right * q.x + up * q.y) * r;
    float3 to_sun = unturned(a, b, c, sun);
    uint pic = portrait_pick(to_sun, s.v);
    float3 z = portrait_dir(pic), x, y;
    basis(z, x, y);
    float3 m = unturned(a, b, c, off) / wide, d = -to_sun / wide;
    o.pos = mul(eye.vp, float4(mid + off, 1));
    o.from = float3(dot(m, x), dot(m, y), dot(m, z));
    o.way = float3(dot(d, x), dot(d, y), dot(d, z));
    o.way.z = min(o.way.z, -.15 * length(o.way));
    float metre = mul(eye.vp, float4(sun, 0)).z;
    o.fall = float2(metre, (r * BEHIND + eye.texel) * metre);
    o.mip = clamp(log2(eye.texel * float(PORTRAIT_EDGE) / (2 * r)), 0, float(PORTRAIT_MIPS - 1));
    o.pic = uint2(pic, kind.sheet);
    return o;
}

[shader("fragment")]
Hidden wood_fs(Card v) {
    View<Portrait> p = view(pc.portraits, v.pic.y);
    float t = (.3 - v.from.z) / v.way.z;
    float2 uv = portrait_uv(v.pic.x, v.from.xy + v.way.xy * t, v.mip);
    float there = image(p.color).SampleLevel(S_LINEAR, uv, v.mip).a;
    if (there > .03) {
        float deep = image(p.shape).SampleLevel(S_LINEAR, uv, v.mip).a / there * 2 - 1;
        t = (clamp(deep, -1, 1) - v.from.z) / v.way.z;
    }
    float2 q = v.from.xy + v.way.xy * t;
    float cover = image(p.color).SampleLevel(S_LINEAR, portrait_uv(v.pic.x, q, v.mip), v.mip).a;
    float2 spot = float2(uint2(v.pos.xy) + view(pc.sights, 0).corner & 1023);
    float n = frac(52.9829189 * frac(dot(spot, float2(.06711056, .00583715))));
    if (any(abs(q) >= 1) || cover < lerp(.15, .75, n)) discard;
    Hidden o;
    o.depth = clamp(v.pos.z - t * v.fall.x - v.fall.y, 0, v.pos.z);
    return o;
}
