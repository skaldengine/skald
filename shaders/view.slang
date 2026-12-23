// Vom Bildpunkt zurück in die Welt.
#pragma once
#include "common.slang"

/// Ort in der Welt. z: Wert aus dem Tiefenbild, größer = näher
float3 world_of(Frame* f, float2 uv, float z) {
    float4 p = mul(f->inv_vp, float4(uv * 2 - 1, max(z, 1e-7), 1));
    return p.xyz / p.w;
}
/// Wo ein Punkt im letzten Bild war, falls er seine Tiefe behielt. pu: Stelle, an der er damals stand. Was steht, war
/// dort, wo es ist. Bei Figuren im Flug zeigt erst dieser Vergleich, ob das Alte zu ihnen gehört
float3 was_at(Frame* f, float3 p, float2 pu) {
    float w = max(mul(f->vp_prev, float4(p, 1)).w, f->near);
    float4 o = mul(f->inv_vp_prev, float4(pu * 2 - 1, f->near / w, 1));
    return o.xyz / o.w;
}
/// Blickrichtung durch einen Bildpunkt
float3 ray_dir(Frame* f, float2 uv) {
    float4 p = mul(f->inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    return normalize(p.xyz / p.w - f->cam);
}
