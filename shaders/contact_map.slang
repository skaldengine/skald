#pragma once
#include "common.slang"

static const float NO_GROUND = -1e4;

struct Foot {
    float y;
    float near;
    float3 n;
    float4 color;
    uint mat;
};
bool contact_covers(Scene f, float2 xz, float size) {
    float2 d = abs(xz - f.cam.xz);
    return max(d.x, d.y) < size * .47;
}
float contact_share(Scene f, float2 xz, float size) {
    float2 d = abs(xz - f.cam.xz);
    return smoothstep(size * .47, size * .40, max(d.x, d.y));
}
float2 contact_height(Scene f, float2 xz) {
    View<Contact> c = view(f.contact);
    float k = contact_share(f, xz, c.size.x);
    float2 h = float2(NO_GROUND, 0);
    if (k < 1) {
        if (!contact_covers(f, xz, c.size.y)) return h;
        h = map(c.far_height).SampleLevel(S_REPEAT, xz / c.size.y, 0).xy;
        if (k <= 0) return h;
    }
    float2 n = map(c.height).SampleLevel(S_REPEAT, xz / c.size.x, 0).xy;
    if (k < 1 && min(h.x, n.x) <= NO_GROUND * .5) return k > .5 ? n : h;
    return lerp(h, n, k);
}
Foot contact_foot(Scene f, float2 xz, float2 h) {
    View<Contact> c = view(f.contact);
    bool near = contact_covers(f, xz, c.size.x);
    float2 u = xz / (near ? c.size.x : c.size.y);
    uint tilt = near ? c.tilt : c.far_tilt;
    Foot o;
    o.y = h.x;
    o.near = h.y;
    float2 e = image(tilt).SampleLevel(S_REPEAT, u, 0).xy * 2 - 1;
    o.n = normalize(float3(e.x, sqrt(saturate(1 - dot(e, e))), e.y));
    o.color = image(near ? c.color : c.far_color).SampleLevel(S_REPEAT, u, 0);
    float2 id = image(tilt).SampleLevel(S_POINT, frac(u), 0).zw * 255 + .5;
    o.mat = uint(id.x) | uint(id.y) << 8;
    return o;
}
