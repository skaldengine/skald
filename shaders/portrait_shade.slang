#pragma once
#include "leaf_light.slang"
#include "material_crown.slang"
#include "material_foliage.slang"
#include "material_weather.slang"
#include "portrait_look.slang"

float under_trees(InstanceView i, PortraitView p, float3 world, float dist, float lit) {
    float r = p.ball.w * i.scale;
    float far = smoothstep(.7, 1.05, dist / min(lit, r / .004 + 4));
    if (far <= 0) return 1;
    float low = i.m1.w, high = xform(i.m0, i.m1, i.m2, p.ball.xyz).y + r;
    return lerp(1, lerp(.35, 1, smoothstep(.15, .85, (world.y - low) / max(high - low, .1))), far);
}

void portrait_snow(inout Work w, float2 laid) {
    float cover = w.i.snow * w.m.snow_scale;
    if (cover <= 0 || (w.m.flags & M_NO_SNOW) != 0) return;
    float mid = 1.02 - cover * .85, k = smoothstep(mid - .4, mid + .4, laid.y) * saturate(cover * 5);
    snow_mean(w, lerp(.06, .94, 1 - (1 - k) * (1 - saturate(laid.x))));
}

GOut portrait_shade(Scene f, InstanceView i, PortraitView p, uint pic, uint2 px, float lit, out float3 world) {
    VOut v = {};
    v.pixel = float2(px) + .5;
    Shot s = portrait_shot(f, i, p, pic, v.pixel);
    float4 color = image(p.color).SampleLevel(S_LINEAR, s.uv, s.mip);
    float3 shape = image(p.shape).SampleLevel(S_LINEAR, s.uv, s.mip).rgb;
    float4 inner = image(p.inner).SampleLevel(S_LINEAR, s.uv, s.mip);
    float all = max(color.a, .02);
    Work w = {};
    w.f = f;
    w.i = i;
    w.m = f.materials[p.material];
    w.sizes = sizes(w);
    v.world = s.world;
    v.shift = s.shift;
    v.place = v.world - f.origin;
    w.view = f.cam - v.world;
    w.dist = length(w.view);
    w.view /= w.dist;
    float3 ln = shape / all * 2 - 1;
    w.n = dot(ln, ln) > 1e-4 ? xform_n(i.m0, i.m1, i.m2, ln) : w.view;
    w.geo = dot(w.n, w.view) < 0 ? -w.n : w.n;
    w.bias = exp2(f.mip_bias);
    float foot = w.dist * pixel_size(f);
    float3 x, y;
    basis(w.view, x, y);
    v.dwx = x * foot;
    v.dwy = y * foot;
    w.wx = v.dwx * w.bias;
    w.wy = v.dwy * w.bias;
    v.color = float4(saturate(inner.r / all), 0, .5, 0);
    w.s.base = color.rgb / all * lerp(float3(1), i.tint.rgb, i.tint.a);
    w.s.base *= (w.m.flags & M_UV_A) != 0 ? varied(w) : float3(lerp(.92, 1.08, i.variation));
    w.s.height = .5;
    w.s.n = w.n;
    w.s.ao = v.color.r;
    w.s.rough = w.m.a.rough * .85;
    w.sss = saturate(inner.g / all);
    if ((w.m.flags & M_CUT) != 0 && w.sss > w.m.sss * .5) w.special = LEAF * 4;
    if (keeps_normal(w.m.pane) && w.sss >= w.m.sss * .5) {
        w.special = LEAF_KEPT * 4;
        w.geo = w.view;
    }
    portrait_snow(w, inner.ba / all);
    crown(w, v);
    w.s.base *= under_trees(i, p, v.world, w.dist, lit);
    weathered(w, v);
    float nv = dot(w.s.n, w.view);
    if (nv < .02) w.s.n = normalize(w.s.n + w.view * (.02 - nv));
    float3 al = saturate(w.s.base);
    if (f.debug == 7) al = float3(1, .35, .05);
    world = v.world;
    GOut o;
    o.albedo = float4(al, saturate(w.s.ao));
    o.normal = float4(oct_enc(w.s.n) * .5 + .5, oct_enc(w.geo) * .5 + .5);
    o.material = float4(clamp(w.s.rough, .035, 1), 0, saturate(w.sss), w.special * .25);
    o.motion = motion_of(f, v);
    o.emissive = 0;
    return o;
}
