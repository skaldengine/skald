#pragma once
#include "composite_types.slang"
#include "surface_light.slang"

Pixel pixel_at(int2 px, float3 p, float3 d) {
    Pixel s;
    float4 al = T2[pc.albedo].Load(int3(px, 0));
    float4 m = T2[pc.material].Load(int3(px, 0));
    s.p = p;
    s.v = -d;
    float4 n = T2[pc.normal].Load(int3(px, 0)) * 2 - 1;
    s.n = oct_dec(n.xy);
    s.albedo = al.rgb;
    s.ao = al.a;
    s.rough = m.x;
    s.metal = m.y;
    s.sss = m.z;
    s.special = m.w;
    s.seen = far_side_of(m.w, s.n, oct_dec(n.zw));
    s.diff = T2[pc.diff].Load(int3(px, 0)).rgb;
    s.spec = T2[pc.spec].Load(int3(px, 0)).rgb;
    s.sun = T2[pc.sun].Load(int3(px, 0)).x;
    if (pc.f->glass_tint != NONE) {
        float3 t = T2[pc.f->glass_tint].Load(int3(px, 0)).rgb;
        s.sun *= t * t;
    }
    return s;
}
