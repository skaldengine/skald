#pragma once
#include "common.slang"
#include "math.slang"

float3 stretch(float4 a, float4 b, float4 c) {
    return max(float3(length(float3(a.x, b.x, c.x)), length(float3(a.y, b.y, c.y)), length(float3(a.z, b.z, c.z))),
        1e-4);
}
float3 carried(float4 a, float4 b, float4 c, float3 v) { return float3(dot(a.xyz, v), dot(b.xyz, v), dot(c.xyz, v)); }
float3 along(float3 n, float3 v) { return v - n * dot(n, v); }
float3 slope_of(float3 row, float3 k) { return normalize(row / k / k); }
Decal in_world(Decal d, float4 a, float4 b, float4 c) {
    float3 r0 = cross(b.xyz, c.xyz), r1 = cross(c.xyz, a.xyz), r2 = cross(a.xyz, b.xyz), at = float3(a.w, b.w, c.w);
    float det = dot(a.xyz, r0);
    det = 1 / (abs(det) < 1e-20 ? 1e-20 : det);
    float3 x = float3(dot(r0, d.m0.xyz), dot(r1, d.m0.xyz), dot(r2, d.m0.xyz)) * det;
    float3 y = float3(dot(r0, d.m1.xyz), dot(r1, d.m1.xyz), dot(r2, d.m1.xyz)) * det;
    float3 z = float3(dot(r0, d.m2.xyz), dot(r1, d.m2.xyz), dot(r2, d.m2.xyz)) * det;
    d.m0 = float4(x, d.m0.w - dot(x, at));
    d.m1 = float4(y, d.m1.w - dot(y, at));
    d.m2 = float4(z, d.m2.w - dot(z, at));
    return d;
}
