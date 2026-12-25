#include "geometry_corner.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint2> visible;
};
PASS(Push);

struct Corner {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float2 uv: UV;
};

[shader("vertex")]
Corner draw_corner(uint at: SV_VertexID, uint nr: SV_InstanceID) {
    Scene f = scene(pc.f);
    uint2 v = pc.visible[nr];
    InstanceView i = instance(f, thing_of(v));
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, v);
    uint t = at / 3;
    Corner o;
    o.pos = float4(0, 0, 0, 1);
    o.id = nr << 7 | t;
    o.uv = 0;
    if (t >= (s.c.counts >> 8 & 0xff)) return o;
    uint k = slab_tri(m, s, t)[at % 3], color;
    float3 p = drawn_pos(m, s, k, color), now, old;
    corner(f, i, m, s, k, p, color, now, old);
    o.pos = mul(f.vp, float4(now, 1));
    o.uv = slab_uv(m, s, k);
    return o;
}

[shader("fragment")]
uint draw_number(Corner v): SV_Target0 { return v.id + 1; }
