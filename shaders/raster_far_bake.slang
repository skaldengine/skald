#define RASTER
#define SHADOW_DRAWS
#include "raster_shadow_lists.slang"
#include "leaf_light.slang"
#include "portrait_types.slang"

struct Leaf {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint material: MATERIAL;
    [[vk::location(1)]] float2 uv: UV;
    [[vk::location(2)]] float3 local: LOCAL;
    [[vk::location(3)]] float3 normal: NORMAL;
    [[vk::location(4)]] float4 color: COLOR;
};
struct Kept {
    float4 color: SV_Target0;
    float4 shape: SV_Target1;
    float4 inner: SV_Target2;
};

Leaf leaf(uint slot, uint at) {
    Scene f = here();
    uint2 v = visible_at(slot);
    InstanceView i = instance(f, v.x & THINGS);
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, v);
    s.c.grow &= ~FRAYED;
    uint t = at / 3;
    Leaf o;
    o.pos = float4(0, 0, 0, 1);
    o.material = i.materials[s.c.counts >> 16];
    o.uv = 0;
    o.local = 0;
    o.normal = 0;
    o.color = 0;
    if (t >= (s.c.counts >> 8 & 0xff)) return o;
    uint3 tri = slab_tri(m, s, t);
    Point p = drawn_point(m, s, at % 3 == 0 ? tri.x : at % 3 == 1 ? tri.y : tri.z);
    uint2 way = sight(pc.level).corner;
    float3 z = portrait_dir(way.x), x, y, q = (p.pos - m.sphere.xyz) / (m.sphere.w * PORTRAIT_WIDE);
    basis(z, x, y);
    float2 cell = float2(way.y & 1, way.y >> 1);
    o.pos = PLACED(float4(float2(dot(q, x), dot(q, y)) * .5 + cell - .5, saturate(dot(q, z) * .5 + .5), 1));
    o.uv = p.uv;
    o.local = p.pos;
    o.normal = p.normal;
    o.color = unpack_u8(p.color);
    return o;
}
[shader("vertex")]
Leaf bake_solid_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return leaf(room_at(pc.level, false, nr), at); }
[shader("vertex")]
Leaf bake_cut_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return leaf(room_at(pc.level, true, nr), at); }

Kept kept(Leaf v) {
    MaterialView m = material(here(), v.material);
    float3 n = normalize(v.normal), an = abs(n), color = m.a.tint.rgb;
    if ((m.flags & M_PLAIN) == 0) {
        float2 uv = (m.flags & M_UV_A) != 0 ? v.uv
            : an.x > an.y && an.x > an.z    ? float2(v.local.z, -v.local.y)
            : an.y > an.z                   ? v.local.xz
                                            : float2(v.local.x, -v.local.y);
        float foot = sight(pc.level).texel * .5;
        float level = clamp(log2(max(foot * m.a.tile * tex_size(m.a.base), 1)), 0, 9);
        color *= image(m.a.base).SampleLevel(S_REPEAT, uv * m.a.tile, level).rgb;
    }
    if ((m.flags & M_TWO_SIDED) != 0)
        n = to_seen_side(n, portrait_dir(sight(pc.level).corner.x), keeps_normal(m.pane));
    Kept o;
    o.color = float4(sqrt(saturate(color * lerp(.82, 1.18, v.color.b))), 1);
    o.shape = float4(n * .5 + .5, v.pos.z);
    o.inner = float4(v.color.r, saturate(m.sss), v.color.g, saturate(n.y + (v.color.r - 1) * .4));
    return o;
}
[shader("fragment")]
Kept bake_solid_fs(Leaf v) { return kept(v); }
[shader("fragment")]
Kept bake_cut_fs(Leaf v) {
    MaterialView m = material(here(), v.material);
    Kept o = kept(v);
    float a = 1;
    if ((m.flags & M_CUT) != 0)
        a = image(m.a.base).SampleLevel(S_REPEAT, v.uv * m.a.tile, tex_level(m.a.base, 512)).a;
    if (a <= .5) discard;
    return o;
}
