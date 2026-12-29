#pragma once
#include "ground_maps.slang"
#include "math.slang"
#include "water_types.slang"
#include "water_waves.slang"

struct WOut {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float4 flow: FLOW;
    [[vk::location(2)]] float4 uv: UV;
    [[vk::location(3)]] float3 n: NORMAL;
    [[vk::location(4)]] float half: HALF;
};
static const uint2 Q[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };
float3 displace(Frame* f, float3 p, float amount) {
    float d = length(p - f->cam);
    float3 amp = float3(.050, .075, .085) * amount, o = 0;
    [unroll] for (int c = 0; c < 2; c++) {
        float3 v = T2[NonUniformResourceIndex(pc.s->wave_a[c])]
                       .SampleLevel(S_REPEAT, p.xz / PATCH[c], max(0, log2(max(d * .03 / PATCH[c] * N, 1))))
                       .xyz;
        o += float3(v.x, v.z, v.y) * amp[c] * float3(.8, 1, .8);
    }
    return o * smoothstep(400, 60, d);
}
WVert vert_of(Water* w, uint row, uint col) {
    WRow r = w->line[row];
    float e = float(col) / (w->cols - 1) * 2 - 1;
    float hull = min(r.drop / 2.5, 1) * r.steep;
    float wide = e * (1 + hull * .4);
    float2 side = float2(-r.dir.y, r.dir.x) * wide * r.width * .5;
    float2 away = r.dir * (r.steep * (1 - e * e) * .3 + hull * .5);
    WVert v;
    v.pos = r.pos + float3(side.x + away.x, 0, side.y + away.y);
    v.steep = r.steep;
    v.flow = r.dir * r.speed * (r.drop > 0 ? 1 : 1 - abs(e * e * e));
    v.uv = float2(wide * r.width * .5, r.along);
    v.edge = wide;
    v.drop = r.drop;
    v.turb = r.turb;
    v.half = r.width * .5;
    return v;
}
[shader("vertex")]
WOut water_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Water* w = pc.w + pc.id;
    uint q = vi / 6;
    uint2 c = uint2(q % pc.count, q / pc.count) + Q[vi % 6];
    WOut o;
    if (w->line == nullptr) {
        float2 u = float2(c) / float2(w->cols - 1, w->rows - 1) * 2 - 1;
        float2 mid = clamp(floor(f->cam.xz - w->pos.xz), -w->size * .5, w->size * .5);
        float2 r = u * (.12 + .88 * u * u) * max(w->size.x, w->size.y);
        float2 p = clamp(mid + r, -w->size * .5, w->size * .5) + w->pos.xz;
        o.world = float3(p.x, w->pos.y, p.y);
        o.flow = 0;
        o.uv = float4(p, 0, 0);
        o.half = 1;
        o.n = float3(0, 1, 0);
    } else {
        c = uint2(c.x * pc.dir, min(pc.src + c.y * pc.dst, w->rows - 1));
        WVert v = vert_of(w, c.y, c.x);
        o.world = v.pos;
        o.flow = float4(v.flow, v.steep, v.edge);
        o.uv = float4(v.uv, v.drop, v.turb);
        o.half = v.half;
        WVert a = vert_of(w, max(c.y, 1u) - 1, c.x);
        WVert b = vert_of(w, min(c.y + 1, w->rows - 1), c.x);
        WVert l = vert_of(w, c.y, max(c.x, 1u) - 1);
        WVert r = vert_of(w, c.y, min(c.x + 1, w->cols - 1));
        o.n = normalize(cross(r.pos - l.pos, b.pos - a.pos));
        if (o.n.y < 0) o.n = -o.n;
    }
    float rk;
    o.world.y += river_at(o.world.xz, rk).w * (1 - saturate(o.flow.z * 3));
    o.world += displace(f, o.world, w->waves) * (1 - saturate(o.flow.z * 1.5));
    o.pos = mul(f->vp, float4(o.world, 1));
    return o;
}
struct FOut {
    float4 flow: SV_Target0;
    float4 n: SV_Target1;
    float4 uv: SV_Target2;
};
[shader("fragment")]
FOut water_fs(WOut v) {
    if (T2[pc.s->depth].Load(int3(v.pos.xy, 0)).x > v.pos.z) discard;
    Water* w = pc.w + pc.id;
    if (w->bound > 0 && water_at(pc.f, v.world.xz) < w->pos.y - .5) discard;
    FOut o;
    o.flow = v.flow;
    o.n = float4(oct_enc(normalize(v.n)), v.half, pc.id + 1);
    o.uv = v.uv;
    return o;
}
