// Letzter Schritt: Schärfe, Lichthof, Belichtung, Randabdunklung, Farbtabelle und Korn.
#pragma once
#include "expose_apply.slang"
#include "grade_table.slang"
#include "lens.slang"
#include "math.slang"
#include "noise.slang"
#include "post_types.slang"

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
    float2 rain = lens(f, uv, pc.size.x / pc.size.y);
    if (any(rain != 0)) px = clamp(int2((uv + rain) * pc.size), int2(0), int2(pc.size) - 1);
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
        c.r = T2[pc.src].SampleLevel(S_LINEAR, uv + rain + off, 0).r;
        c.b = T2[pc.src].SampleLevel(S_LINEAR, uv + rain - off, 0).b;
    }
    Develop* d = pc.dev;
    float3 glow = T2[pc.aux].SampleLevel(S_LINEAR, uv, 0).rgb;
    c = lerp(c, glow, saturate(d->bloom * look->bloom));
    // Staub leuchtet nur, wo viel Licht auf die Linse fällt
    if (d->dirt_map != NONE) c += glow * T2[d->dirt_map].SampleLevel(S_LINEAR, uv, 0).x * d->dirt * .35;
    // Hinter Menüs: das Bild aus einer groben Stufe des Lichthofs
    if (look->backdrop > 0) c = lerp(c, frosted(uv), look->backdrop);
    c *= ex;
    if (d->glare_map != NONE) c += T2[d->glare_map].SampleLevel(S_LINEAR, uv, 0).rgb;
    c *= local_gain(d, uv, c) * look->brightness;
    float2 q = uv - .5;
    q.x *= pc.size.x / pc.size.y * .75;
    c *= 1 - f->vignette * look->vignette * smoothstep(.15, 1.0, dot(q, q) * 2.2);
    float3 scene = c;
    c = graded(d->table, c, TABLE);
    float l = lum(c);
    float g = (blue2(f, id.xy, 8).x - .5);
    if (f->reference == 0) c += g * lerp(.022, .006, saturate(l)) * look->grain;
    c = saturate(c);
    // HDR: Was die Tonkurve an die Decke drückt, darf heller werden als Papier
    float top = headroom(look);
    if (top > 1) c *= 1 + (top - 1) * sq(smoothstep(.55, 1.6, log2(1 + lum(scene)) * .5)) * smoothstep(.5, .95, lum(c));
    c *= f->fade;
    RW[pc.dst][id.xy] = float4(c, 1);
}
