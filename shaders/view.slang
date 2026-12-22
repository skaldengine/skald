// Vom Bildpunkt zurück in die Welt.
#pragma once
#include "common.slang"

/// Ort in der Welt. z: Wert aus dem Tiefenbild, größer = näher
float3 world_of(Frame* f, float2 uv, float z) {
    float4 p = mul(f->inv_vp, float4(uv * 2 - 1, max(z, 1e-7), 1));
    return p.xyz / p.w;
}
/// Blickrichtung durch einen Bildpunkt
float3 ray_dir(Frame* f, float2 uv) {
    float4 p = mul(f->inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    return normalize(p.xyz / p.w - f->cam);
}
