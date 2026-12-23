// Durchsichtiges ins Bild setzen: Weg, Spiegelbilder und Nebel für jeden Bildpunkt der gefundenen Kacheln.
#pragma once
#include "glass_find.slang"
#include "glass_path.slang"

/// Nebel bis zur Tiefe z
float4 fog_to(Frame* f, float2 uv, uint2 px, float z) {
    float2 j = blue2(f, px, 6) - .5;
    float4 c = T3[pc.s->fog].SampleLevel(
        S_LINEAR, float3(uv + j / float2(160, 90) * .8, pow(saturate(z / f->fog_far), 1 / 2.2) - .5 / 72), 0);
    return float4(c.rgb, max(c.a, .03));
}
/// Ein Spiegelbild holen
float3 mirrored(Frame* f, Later m, float2 u, inout uint s) {
    float3 d = m.d;
    if (m.rough > .02) {
        float3 t, b;
        basis(d, t, b);
        float a = sq(m.rough) * sqrt(u.x), w = 6.2832 * u.y;
        d = normalize(d + (t * cos(w) + b * sin(w)) * a);
    }
    Hit h = trace(f, m.o, d, 160, .003 + sq(m.rough) * .3);
    float3 c = h.sky ? sky_full(f, d, false) : limit(shade(f, h, d, s), f, 40);
    return m.w * behind_glass(f, m.o, d, h.sky ? 160 : h.t, 1, c);
}
/// Wohin die Fläche seit dem letzten Bild gewandert ist
float2 motion_of(Frame* f, float2 uv, float3 prev) {
    float4 q = mul(f->vp_prev, float4(prev, 1));
    return (q.xy / q.w - (uv * 2 - 1 - f->jitter * 2 * f->res_inv)) * .5;
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_glass(uint3 g: SV_GroupID, uint3 l: SV_GroupThreadID) {
    Frame* f = pc.f;
    uint t = (&pc.s->tiles->list[0])[g.x];
    int2 px = int2(uint2(t & 0xffff, t >> 16) * 8 + l.xy);
    if (any(float2(px) >= f->res)) return;
    float z = T2[pc.s->near].Load(int3(px, 0)).x;
    if (z <= 0) return;
    PREV_HDR = pc.s->prev_hdr;
    PREV_DEPTH = pc.s->prev_depth;
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 d = ray_dir(f, uv);
    float lo, hi;
    if (!span(f, px, uv, d, lo, hi)) return;
    HAZE = fog_to(f, uv, px, z);
    uint s = seed_of(px, f->number, 11);
    float zap = blue2(f, px, 13).x;
    // Was Farben trennt, wird für Rot und Blau noch einmal verfolgt
    Sight r = {};
    [loop] for (uint k = 0; k < 3; k++) {
        Sight w = sight(f, uv, d, lo, hi, k == 0 ? 3 : k * 2 - 2, zap, s);
        if (k == 0) r = w;
        else if (k == 1) r.c.r = w.c.r;
        else r.c.b = w.c.b;
        if (!r.any || !r.bent || r.first.g.dispersion <= 0) break;
    }
    if (!r.any) return;
    if (lum(r.shine.w) > .001) r.c += glints(f, r.shine, s);
    float2 u = blue2(f, px, 14);
    [loop] for (uint k = 0; k < 2; k++)
        if (lum(r.mirror[k].w) > .0015) r.c += mirrored(f, r.mirror[k], u, s);
    float3 c = r.c * HAZE.a + HAZE.rgb;
    float far = max(min(z, 900) - f->fog_far, 0);
    c = lerp(c, sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, 1 - exp(-far * f->fog_density * .30));
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    // Wer mehr vom Glas sieht als vom Dahinter, folgt dem Glas
    float own = r.bent ? 1 : 1 - lum(r.keep);
    if (own > .5) RW[pc.s->motion_out][px] = float4(motion_of(f, uv, r.first.prev), 0, 0);
    float m = saturate(own * (r.first.g.kind == G_VEIL ? .8 : .5));
    RW[pc.s->mask_out][px] = m;
    float4 k = RW[pc.s->react_out][px];
    RW[pc.s->react_out][px] = float4(max(k.x, m), k.yzw);
}
