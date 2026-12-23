// Letzter Schritt: Schärfe, Lichthof, Randabdunklung, Tonkurve, Farbstimmung und Korn.
#pragma once
#include "lens.slang"
#include "math.slang"
#include "noise.slang"
#include "post_types.slang"

/// Tonkurve AgX (Troy Sobotka), Näherung von Benjamin Wrensch, mit kräftigerem Look
float3 agx(float3 c) {
    c = float3(dot(c, float3(.842479062253094, .0784335999999992, .0792237451477643)),
        dot(c, float3(.0423282422610123, .878468636469772, .0791661274605434)),
        dot(c, float3(.0423756549057051, .0784336, .879142973793104)));
    c = saturate((log2(max(c, 1e-10)) + 12.47393) / 16.5);
    float3 x2 = c * c, x4 = x2 * x2;
    c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + .4298 * x2 + .1191 * c - .00232;
    c = pow(max(c, 0), 1.16);
    float l = lum(c);
    c = l + (c - l) * 1.22;
    return max(float3(dot(c, float3(1.19687900512017, -.0980208811401368, -.0990297440797205)),
                   dot(c, float3(-.0528968517574562, 1.15190312990417, -.0989611768448433)),
                   dot(c, float3(-.0529716355144438, -.0980434501171241, 1.15107367264116))),
        0);
}
/// Mattglas: weiches Bild aus der Stufe near_ des Lichthofs, mit neun Proben ohne Kanten
float3 frosted(float2 uv) {
    float3 c = 0;
    float w = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            float k = (2 - abs(x)) * (2 - abs(y));
            c += T2[pc.near_].SampleLevel(S_LINEAR, uv + float2(x, y) * 8 / pc.size, 0).rgb * k;
            w += k;
        }
    return c / w;
}
[shader("compute")] [numthreads(8, 8, 1)]
void final(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    float2 uv = (float2(px) + .5) / pc.size;
    float2 off = lens(f, uv, pc.size.x / pc.size.y);
    if (any(off != 0)) px = clamp(int2((uv + off) * pc.size), int2(0), int2(pc.size) - 1);
    float ex = f->exposure * pc.expo[0];
    if (f->debug > 0) {
        RW[pc.dst][id.xy] = float4(sqrt(saturate(T2[pc.src].Load(int3(px, 0)).rgb)), 1);
        return;
    }
    Look* look = pc.look;
    // Schärfen ohne Säume: Stärke richtet sich nach dem örtlichen Kontrast
    float3 c = T2[pc.src].Load(int3(px, 0)).rgb;
    float3 n = 0;
    float lo = 1e9, hi = 0;
    for (int i = 0; i < 4; i++) {
        int2 o = i == 0 ? int2(1, 0) : i == 1 ? int2(-1, 0) : i == 2 ? int2(0, 1) : int2(0, -1);
        float3 q = T2[pc.src].Load(int3(clamp(px + o, int2(0), int2(pc.size) - 1), 0)).rgb;
        n += q;
        float l = lum(q);
        lo = min(lo, l);
        hi = max(hi, l);
    }
    float l0 = lum(c);
    lo = min(lo, l0);
    hi = max(hi, l0);
    float k = pc.amount * saturate(min(lo, 1.5 / ex - min(hi, 1.5 / ex)) / max(hi, 1e-5) + .25);
    c = max(c * (1 + k) - n * k * .25, 0);
    if (look->aberration > 0) {
        // Rot und Blau werden zum Rand hin verschieden stark gebrochen
        float2 off = (uv - .5) * dot(uv - .5, uv - .5) * look->aberration * .012;
        c.r = T2[pc.src].SampleLevel(S_LINEAR, uv + off, 0).r;
        c.b = T2[pc.src].SampleLevel(S_LINEAR, uv - off, 0).b;
    }
    c = lerp(c, T2[pc.aux].SampleLevel(S_LINEAR, uv, 0).rgb, .075 * look->bloom);
    // Hinter Menüs: das Bild aus einer groben Stufe des Lichthofs
    if (look->backdrop > 0) c = lerp(c, frosted(uv), look->backdrop);
    c *= ex * look->brightness;
    float2 q = uv - .5;
    q.x *= pc.size.x / pc.size.y * .75;
    c *= 1 - f->vignette * look->vignette * smoothstep(.15, 1.0, dot(q, q) * 2.2);
    float3 scene = c;
    c = agx(c);
    if (f->contrast != 1) c = min(pow(max(c / .42, 1e-5), f->contrast) * .42, lerp(c, 1, .35));
    float l = lum(c);
    c = l + (c - l) * f->saturation;
    c = c + f->grade_lift * (1 - c) * (1 - c) * .5;
    float g = (blue2(f, id.xy, 8).x - .5);
    if (f->reference == 0) c += g * lerp(.022, .006, saturate(l)) * look->grain;
    c = saturate(c);
    // HDR: Was die Tonkurve an die Decke drückt, darf heller werden als Papier
    float top = headroom(look);
    if (top > 1) c *= 1 + (top - 1) * sq(smoothstep(.55, 1.6, log2(1 + lum(scene)) * .5)) * smoothstep(.5, .95, lum(c));
    c *= f->fade;
    RW[pc.dst][id.xy] = float4(c, 1);
}
