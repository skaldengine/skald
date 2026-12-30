#pragma once
#include "geometry_holes.slang"
#include "portrait_edge.slang"

struct Marked {
    uint id: SV_Target0;
#ifdef WEB
    float depth: SV_Depth;
#else
    float depth: SV_DepthLessEqual;
#endif
};

float4 portrait_corner(Scene f, InstanceView i, PortraitView p, uint t) {
    float3 mid = xform(i.m0, i.m1, i.m2, p.ball.xyz), to = f.cam - mid, x, y;
    float d = length(to), r = p.ball.w * i.scale * PORTRAIT_WIDE;
    bool sways = portrait_sways(f, i, d);
    if (sways) r += .3 * f.wind;
    to /= d;
    portrait_axes(i, to, x, y);
    Aim a = { to, x, y, d, r, sways };
    d = max(d, r * 1.1);
    float4 e, whole = float4(-1, -1, 1, 1) * (r / sqrt(d * d - r * r) * 1.01);
    bool tight = d == a.dist && portrait_edge(f, i, p, a, e);
    if (!tight || (e.z - e.x) * (e.w - e.y) >= 4 * whole.z * whole.z) {
        basis(to, x, y);
        e = whole;
    }
    float2 q = float2((t & 1) != 0 ? e.z : e.x, (t & 2) != 0 ? e.w : e.y) * (d - r);
    return mul(f.vp, float4(mid + to * r + x * q.x + y * q.y, 1));
}

Marked portrait_marked(Scene f, InstanceView i, PortraitView p, uint slot, float4 pos, out bool gone) {
    float2 px = pos.xy;
    uint pic = portrait_of(f, i, p, dither(f, px + float2(17, 5)));
    Shot s = portrait_shot(f, i, p, pic, px);
    float n = (f.tests & T_LEAVES) != 0 ? .5 : dither(f, px + float2(3, 29));
    gone = s.cover < lerp(.1, .75, n) || dither(f, px) >= -i.dissolve;
    float3 to = f.cam - s.world;
    float4 q = mul(f.vp, float4(s.world + to * pixel_size(f) * 1.5, 1));
    Marked o;
    o.id = (slot << 7 | pic) + 1;
    o.depth = min(q.z / max(q.w, f.near), pos.z);
    return o;
}
