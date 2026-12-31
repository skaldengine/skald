#define RASTER
#define RASTER_DRAWS
#include "geometry_corner.slang"
#include "geometry_holes.slang"
#include "levels.slang"

struct Solid {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
};
struct Cut {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float2 uv: UV;
    [[vk::location(2)]] float3 world: WORLD;
    [[vk::location(3)]] float3 local: LOCAL;
    [[vk::location(4)]] float4 fray: FRAY;
};

uint before(uint q) { return (pc.phase & 1) != 0 ? order_at(q).y : 0; }

Cut placed(uint slot, uint at) {
    Scene f = here();
    uint2 v = visible_at(slot);
    InstanceView i = instance(f, thing_of(v));
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, v);
    uint t = at / 3;
    Cut o;
    o.pos = float4(0, 0, 0, 1);
    o.id = slot << 7 | t;
    o.uv = 0;
    o.world = 0;
    o.local = 0;
    o.fray = 0;
    if (t >= (s.c.counts >> 8 & 0xff)) return o;
    uint3 tri = slab_tri(m, s, t);
    uint k = at % 3 == 0 ? tri.x : at % 3 == 1 ? tri.y : tri.z, color;
    float3 old;
    o.local = drawn_pos(m, s, k, color);
    corner(f, i, m, s, k, o.local, color, o.world, old);
    o.pos = mul(f.vp, float4(in_front(f, i, s.c.counts >> 16, o.world), 1));
    o.uv = slab_uv(m, s, k);
    o.fray = fray_at(m, s, k);
    return o;
}

Solid plain(uint slot, uint at) {
    Cut c = placed(slot, at);
    Solid o;
    o.pos = c.pos;
    o.id = c.id;
    return o;
}
[shader("vertex")]
Solid solid_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return plain(nr + before(Q_SOLID), at); }
[shader("vertex")]
Solid few_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return plain(CLUSTERS + nr + before(Q_FEW), at); }
[shader("fragment")]
uint solid_fs(Solid v): SV_Target0 { return v.id + 1; }

[shader("vertex")]
Cut cut_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return placed(CLUSTERS - 1 - nr - before(Q_CUT), at); }

[shader("fragment")]
uint cut_fs(Cut v, bool front: SV_IsFrontFace): SV_Target0 {
    float2 dx = ddx(v.uv), dy = ddy(v.uv);
    Scene f = here();
    uint2 c = visible_at(v.id >> 7);
    InstanceView i = instance(f, thing_of(c));
    Cluster cl = slab(f, mesh(f, i.mesh), c.y).c;
    bool land = (i.flags & I_LAND) != 0;
    MaterialView m = material(f, land ? 0 : i.materials[cl.counts >> 16]);
    bool gone = fray_gap(v.fray) || cl.grow == 0 && level_hides(level_of(c), dither(f, v.pos.xy));
    if (dissolved(f, i, v.local, v.pos.xy)) gone = true;
    if (see_through(f, i, !land && (m.flags & M_TWO_SIDED) != 0, v.world, v.pos.xy, front)) gone = true;
    if (!land && (m.flags & M_CUT) != 0) {
        float tile = m.a.tile, sharp = tile * exp2(f.mip_bias), far = saturate(length(v.world - f.cam) / 30);
        float a = image(m.a.base).SampleGrad(S_REPEAT, v.uv * tile, dx * sharp, dy * sharp).a;
        float n = (f.tests & T_LEAVES) != 0 ? .5 : dither(f, v.pos.xy);
        if (a < lerp(.5, lerp(.12, .42, n), far)) gone = true;
    }
    if (gone) discard;
    return v.id + 1;
}
