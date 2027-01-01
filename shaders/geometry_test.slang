#pragma once
#ifdef RASTER
#include "raster_lists.slang"
#else
#include "geometry_lists.slang"
#endif

float slack(InstanceView i, MeshView m) {
#ifdef OWN_ROOM
    float more = i.reach;
#else
    const float more = 0;
#endif
    if (given(i.skinned)) return m.sphere.w * i.scale * 1.2 + more;
    return ((i.flags & (I_TERRAIN | I_WIND)) != 0 ? .25 : (i.flags & I_STICKER) != 0 ? STICKER_MOST : 0) + more;
}
float err_px(InstanceView i, float4 sphere, float err) {
    precise float3 c = obj_center(i, sphere);
    precise float d = max(length(c - here().cam) - sphere.w * i.scale, here().near);
    precise float e = err * i.scale * here().lod_px * i.lod_bias / d;
    return e;
}
bool in_frustum(float3 c, float r) {
    for (int k = 0; k < 5; k++)
        if (dot(here().frustum[k].xyz, c) + here().frustum[k].w < -r) return false;
    return true;
}
bool occluded(float3 c, float r, bool prev) {
    float4x4 vp = prev ? here().vp_prev : here().vp_clean;
    float3 cam = prev ? here().cam_prev : here().cam;
    float3 d = c - cam;
    float dist = length(d);
    if (dist <= r * 1.05 + here().near) return false;
    float4 q = mul(vp, float4(c, 1));
    if (q.w <= r) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    float2 ext =
        r / sqrt(max(q.w * q.w - r * r, 1e-6)) * float2(length(float3(vp[0].xyz)), length(float3(vp[1].xyz))) * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(pyramid_size());
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    if (mip >= pyramid_mips()) return false;
    float z = farthest(lo, hi, mip);
    return here().near / max(q.w - r, here().near) < z;
}
bool was_hidden(InstanceView i, float4 s, float r) {
    return here().reset == 0 && !given(i.skinned) && occluded(xform(i.p0, i.p1, i.p2, s.xyz), r, true);
}
bool cluster_hidden(float3 c, float r, bool prev) {
#ifndef RASTER
    if (saves(pc.f, T_GEOMETRY_HIDDEN)) {
        float4x4 vp = prev ? here().vp_prev : here().vp_clean;
        if (length(c - (prev ? here().cam_prev : here().cam)) <= r * 1.05 + here().near) return false;
        float2 scale = float2(length(float3(vp[0].xyz)), length(float3(vp[1].xyz)));
        Pyramid p;
        return ball_behind(p, mul(vp, float4(c, 1)), r, scale, here().near, pyramid_size(), pyramid_mips());
    }
#endif
    return occluded(c, r, prev);
}
bool cluster_was_hidden(InstanceView i, float4 s, float r) {
    return here().reset == 0 && !given(i.skinned) && cluster_hidden(xform(i.p0, i.p1, i.p2, s.xyz), r, true);
}
