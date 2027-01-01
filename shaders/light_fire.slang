#define RASTER
#include "composite_fire.slang"
#include "mask.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint depth;
};
[[vk::push_constant]] Push pc;

struct Box {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint k: FIRE;
};
static const uint3 WALL[6] = { uint3(0, 0, 0), uint3(0, 1, 0), uint3(0, 1, 1), uint3(0, 0, 0), uint3(0, 1, 1),
    uint3(0, 0, 1) };

[shader("vertex")]
Box fire_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    uint k = vi / 36, wall = vi % 36 / 6, axis = wall / 2, far = wall & 1;
    Box o = {};
    if (k >= f->fires_n) return o;
    Fire v = f->fires[k];
    uint3 c = WALL[vi % 6];
    float3 at = axis == 0 ? float3(c.x, c.yz) : axis == 1 ? float3(c.y, c.x, c.z) : float3(c.yz, c.x);
    at[axis] = float(far);
    float3 p = v.lo + v.size * at, eye = f->cam;
    eye.xz -= v.lean * (eye.y - v.foot);
    o.k = k;
    float side = eye[axis] - p[axis];
    if (far != 0 ? side > 0 : side < 0) return o;
    p.xz += v.lean * (p.y - v.foot);
    o.pos = mul(f->vp, float4(p, 1));
    return o;
}
[shader("fragment")]
Over fire_fs(Box b) {
    Frame* f = pc.f;
    float2 uv = b.pos.xy * f->res_inv;
    float3 d = ray_dir(f, uv), em, tr;
    float along = max(dot(d, -float3(f->view[2].xyz)), 1e-3), z = T2[pc.depth].Load(int3(b.pos.xy, 0)).x;
    float most = z > 0 ? f->near / z / along : SKY_FAR, j = blue2(f, uint2(b.pos.xy), f->number & 7).x;
    if (!fire_seen(f, b.k, f->cam, d, most, j, em, tr)) discard;
    Fire v = f->fires[b.k];
    float cover = 1 - dot(tr, float3(1. / 3)), w = dot(v.lo + v.size * .5 - f->cam, -float3(f->view[2].xyz));
    uint a, h, n;
    T3[f->fog_tex].GetDimensions(a, h, n);
    float4 air = T3[f->fog_tex].SampleLevel(S_LINEAR,
        float3(uv, pow(saturate(w / f->fog_far), 1 / 2.2) - .5 / n), 0);
    return over(f, float4(em * air.a + air.rgb * cover, cover));
}
