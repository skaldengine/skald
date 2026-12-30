#pragma once
#include "geometry_corner.slang"
#include "portrait_types.slang"

typealias PortraitView = View<Portrait>;

struct Shot {
    float3 world, shift;
    float2 uv;
    float mip;
    float cover;
};
float portrait_tall(Scene f, InstanceView i) { return mesh(f, i.mesh).sphere.w * 2 * i.scale; }
bool portrait_sways(Scene f, InstanceView i, float dist) {
    float tall = portrait_tall(f, i);
    return tall > 2.5 && f.wind * f.lod_px / max(dist, f.near) * tall * .012 > .5;
}
float3 to_model(InstanceView i, float3 v) {
    float3 x = float3(i.m0.x, i.m1.x, i.m2.x), y = float3(i.m0.y, i.m1.y, i.m2.y);
    float3 z = float3(i.m0.z, i.m1.z, i.m2.z);
    return float3(dot(x, v) / dot(x, x), dot(y, v) / dot(y, y), dot(z, v) / dot(z, z));
}
float portrait_mip(Scene f, InstanceView i, PortraitView p, float dist) {
    float wide = p.ball.w * PORTRAIT_WIDE * i.scale;
    return clamp(log2(dist * pixel_size(f) * float(PORTRAIT_EDGE) / (2 * wide)) - .3, 0, float(PORTRAIT_MIPS - 1));
}
#ifndef MADE_UP_TREE
float portrait_cover(PortraitView p, float2 uv, float mip) {
    return image(p.color).SampleLevel(S_LINEAR, uv, mip).a;
}
float portrait_deep(PortraitView p, float2 uv, float mip) {
    return image(p.shape).SampleLevel(S_LINEAR, uv, mip).a;
}
float3 portrait_bent(Scene f, InstanceView i, float3 w, float3 foot, float tall, float t) {
    return sway(f, w, foot, tall, i.variation, t);
}
#endif
uint portrait_of(Scene f, InstanceView i, PortraitView p, float dice) {
    return portrait_pick(to_model(i, f.cam - xform(i.m0, i.m1, i.m2, p.ball.xyz)), dice);
}
Shot portrait_shot(Scene f, InstanceView i, PortraitView p, uint pic, float2 pixel) {
    Shot s = {};
    float4 h0 = mul(f.inv_vp, float4(pixel * f.res_inv * 2 - 1, 1e-3, 1));
    float3 dir = normalize(h0.xyz / h0.w - f.cam);
    float3 foot = float3(i.m0.w, i.m1.w, i.m2.w), mid = xform(i.m0, i.m1, i.m2, p.ball.xyz);
    float dist = length(mid - f.cam), wide = p.ball.w * PORTRAIT_WIDE;
    s.mip = portrait_mip(f, i, p, dist);
    float3 z = portrait_dir(pic), x, y;
    basis(z, x, y);
    float3 o = to_model(i, f.cam - mid) / wide, d = to_model(i, dir) / wide;
    float3 a = float3(dot(o, x), dot(o, y), dot(o, z)), b = float3(dot(d, x), dot(d, y), dot(d, z));
    b.z = min(b.z, -.15 * length(b));
    float deep = PORTRAIT_FIRST, t = (deep - a.z) / b.z;
    if (portrait_sways(f, i, dist)) {
        float3 w = f.cam + dir * t;
        float tall = portrait_tall(f, i);
        float3 now = portrait_bent(f, i, w, foot, tall, f.time);
        s.shift = portrait_bent(f, i, w, foot, tall, f.time - f.dt) - now;
        float3 by = to_model(i, now) / wide;
        a -= float3(dot(by, x), dot(by, y), dot(by, z));
        t = (deep - a.z) / b.z;
    }
    float2 uv = portrait_uv(pic, a.xy + b.xy * t, s.mip);
    float there = portrait_cover(p, uv, s.mip);
    if (there <= PORTRAIT_THERE) return s;
    deep = portrait_deep(p, uv, s.mip) / there * 2 - 1;
    t = (clamp(deep, -1, 1) - a.z) / b.z;
    float2 q = a.xy + b.xy * t;
    s.uv = portrait_uv(pic, q, s.mip);
    s.world = f.cam + dir * t;
    if (all(abs(q) < 1)) s.cover = portrait_cover(p, s.uv, s.mip);
    return s;
}
