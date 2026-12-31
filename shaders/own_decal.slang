#pragma once
#include "material_pixel.slang"
#include "own_api.slang"

struct Under {
    float3 world, n, view;
    float3 x, y;
    float3 across, metres;
    float3 wx, wy;
    float dist;
    bool ray;
};
float3 across_of(Decal d) { return max(float3(length(d.m0.xyz), length(d.m1.xyz), length(d.m2.xyz)), 1e-6); }
float3 metres_of(Decal d, float3 across, bool local, float scale) { return local ? scale : across / across_of(d); }
void own_dab(Frame* f, Decal d, Under u, float3 q, float3 n, float3 dx, float3 dy, inout Surf s, inout float3 glow,
    inout float a) {
    float4 h = f->own[d.material];
    if (h.x == 0) return;
    float3 x = normalize(d.m0.xyz), y = normalize(d.m1.xyz), z = normalize(d.m2.xyz);
    float3 finer = across_of(d) / u.across;
    own::Point p = {};
    p.world = u.world;
    p.local = q / u.across;
    p.normal = u.n;
    p.view = u.view;
    p.eye = f->cam;
    p.uv = q.xy * float2(.5, -.5) + .5;
    p.color = float4(d.tint, d.alpha);
    p.distance = u.dist;
    p.time = f->time;
    p.age = f->time - d.born;
    p.seed = d.seed;
    p.size = 1;
    p.wide = 1;
    float3 back = p.local * u.metres;
    p.at = u.world - u.x * back.x - u.y * back.y - cross(u.x, u.y) * back.z;
    p.ray = u.ray;
    p.rest = float3(dot(x, n), dot(y, n), dot(z, n));
    p.tangent = u.x;
    p.across = -u.y;
    p.turn = transpose(float3x3(u.x, u.y, cross(u.x, u.y)));
    p.dwx = u.wx;
    p.dwy = u.wy;
    p.dlx = float3(dot(x, dx), dot(y, dx), dot(z, dx)) * finer;
    p.dly = float3(dot(x, dy), dot(y, dy), dot(z, dy)) * finer;
    p.dux = float2(dot(d.m0.xyz, dx), -dot(d.m1.xyz, dx)) * .5;
    p.duy = float2(dot(d.m0.xyz, dy), -dot(d.m1.xyz, dy)) * .5;
    own::Surface o;
    o.color = s.base;
    o.normal = normalize(u.n + u.x * s.n.x - u.y * s.n.y);
    o.rough = s.rough;
    o.metal = s.metal;
    o.glow = glow;
    o.ao = s.ao;
    o.opacity = a;
    own_decal_of(f, uint(h.x), uint(h.y), o, p);
    s.base = max(o.color, 0);
    s.rough = saturate(o.rough);
    s.metal = saturate(o.metal);
    s.ao = saturate(o.ao);
    float3 r = o.normal / max(dot(o.normal, u.n), .2) - u.n;
    float2 e = float2(dot(r, u.x), -dot(r, u.y));
    s.n.xy = dot(e, e) < 1e6 ? clamp(e, -4, 4) : float2(0);
    glow = max(o.glow, 0);
    a = o.opacity;
}
