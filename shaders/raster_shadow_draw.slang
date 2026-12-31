#define RASTER
#define SHADOW_DRAWS
#include "raster_shadow_lists.slang"
#include "land_types.slang"
#include "noise.slang"

struct Solid {
    float4 pos: SV_Position;
};
struct Cut {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float2 uv: UV;
    [[vk::location(2)]] float3 local: LOCAL;
};

float3 stands_at(Scene f, InstanceView i, MeshView m, Slab s, uint k, View<Sight> eye, float3 p) {
    if (given(i.skinned)) p = i.skinned[figure_vertex(m, s.c, k)].pos;
    if ((i.flags & I_LAND) != 0) {
        float3 old = p;
        land_corner(f, i, m.verts[figure_vertex(m, s.c, k)].uv.x, p, old);
        p = xform(i.m0, i.m1, i.m2, p);
        return eye.to_light.w > 0 ? p + (p - eye.to_light.xyz) * eye.spread : p - eye.to_light.xyz * eye.texel;
    }
    return xform(i.m0, i.m1, i.m2, p);
}

Cut placed(uint slot, uint at) {
    Scene f = here();
    uint2 v = visible_at(slot);
    InstanceView i = instance(f, v.x & THINGS);
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, v);
    s.c.grow &= ~FRAYED;
    uint t = at / 3;
    Cut o;
    o.pos = float4(0, 0, 0, 1);
    o.id = slot;
    o.uv = 0;
    o.local = 0;
    if (t >= (s.c.counts >> 8 & 0xff)) return o;
    uint3 tri = slab_tri(m, s, t);
    uint k = at % 3 == 0 ? tri.x : at % 3 == 1 ? tri.y : tri.z, color;
    View<Sight> eye = sight(pc.level);
    o.local = drawn_pos(m, s, k, color);
    o.pos = mul(eye.vp, float4(stands_at(f, i, m, s, k, eye, o.local), 1));
    if (eye.to_light.w == 0) o.pos.z = min(o.pos.z, 1);
    o.uv = slab_uv(m, s, k);
    return o;
}

[shader("vertex")]
Solid shadow_solid_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) {
    Solid o;
    o.pos = placed(room_at(pc.level, false, nr), at).pos;
    return o;
}
[shader("fragment")]
void shadow_solid_fs(Solid v) {}

[shader("vertex")]
Cut shadow_cut_vs(uint at: SV_VertexID, uint nr: SV_InstanceID) { return placed(room_at(pc.level, true, nr), at); }

[shader("fragment")]
void shadow_cut_fs(Cut v) {
    float2 dx = ddx(v.uv), dy = ddy(v.uv);
    Scene f = here();
    uint2 c = visible_at(v.id);
    InstanceView i = instance(f, c.x & THINGS);
    Cluster cl = slab(f, mesh(f, i.mesh), c.y).c;
    float2 spot = float2(uint2(v.pos.xy) + sight(pc.level).corner & 1023);
    float n = frac(52.9829189 * frac(dot(spot, float2(.06711056, .00583715))));
    float less = (i.flags & I_SHEER) != 0 ? 0 : i.dissolve;
    bool gone = less < 0 ? n < -less : less > 0 && fbm3(v.local * 26, 4) * 1.15 < less;
    if ((i.flags & I_LAND) == 0) {
        MaterialView m = material(f, i.materials[cl.counts >> 16]);
        if ((m.flags & M_CUT) != 0) {
            float tile = m.a.tile, wide = max(length(dx), length(dy)) * tile * tex_size(m.a.base);
            float a = image(m.a.base).SampleGrad(S_REPEAT, v.uv * tile, dx * tile, dy * tile).a;
            if (a < lerp(.5, lerp(.08, .92, n), saturate(log2(max(wide, 1)) * .5 - .5))) gone = true;
        }
    }
    if (gone) discard;
}
