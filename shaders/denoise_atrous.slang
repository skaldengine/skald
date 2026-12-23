// Entrauschen in der Fläche: Nachbarn mitteln, aber nicht über Kanten, Normalen und Schattengrenzen hinweg.
#pragma once
#include "denoise_types.slang"
#include "math.slang"
#include "noise.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void atrous(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float z = tx(pc.depth).Load(int3(px, 0)).x;
    float4 d0 = tx(pc.in_diff).Load(int3(px, 0)), s0 = tx(pc.in_spec).Load(int3(px, 0));
    float2 u0 = tx(pc.in_sun).Load(int3(px, 0)).xy;
    if (z <= 0) {
        RW[pc.out_diff][px] = d0;
        RW[pc.out_spec][px] = s0;
        RW[pc.out_sun][px] = float4(u0, 0, 0);
        return;
    }
    float4 nn = tx(pc.normal).Load(int3(px, 0));
    float3 n = oct_dec(nn.xy * 2 - 1);
    float4 mt = tx(pc.material).Load(int3(px, 0));
    float r = mt.x;
    // Haut: Poren stehen nur in der feinen Normale, ihr Licht ist glatt. Haar: hinten steht die Richtung der Strähne
    bool haut = is_kind(mt.w, K_SKIN), haar = is_kind(mt.w, K_HAIR);
    if (haut) n = oct_dec(nn.zw * 2 - 1);
    float ld = f->near / z;
    float3 p = world_of(f, (float2(px) + .5) * f->res_inv, z);
    float3 ng = haar ? n : oct_dec(nn.zw * 2 - 1);
    // Streuung leicht vorglätten
    float vu = 0;
    if (pc.step <= 4) {
        float w = 0;
        for (int y = -1; y <= 1; y++)
            for (int x = -1; x <= 1; x++) {
                int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
                float k = (2 - abs(x)) * (2 - abs(y));
                vu += tx(pc.in_sun).Load(int3(q, 0)).y * k;
                w += k;
            }
        vu /= w;
    }
    // Ob ein Nachbar im selben Licht liegt, sagt das kurze Mittel, nicht der einzelne Strahl: Sonst wiesen die vielen
    // dunklen Punkte die wenigen hellen ab, und ein Raum mit kleinem Fenster würde zu dunkel. Verglichen wird in
    // Blendenstufen über dem, was das Mittel noch rauscht. Wie sehr, sagt auch die Umgebung: Nach einem Schnitt hat
    // mancher Punkt noch keinen hellen Strahl gesehen und hielte sich für dunkel
    float4 m0 = tx(pc.hist_len).Load(int3(px, 0));
    float b0 = exp2(brief_stops(m0)), v0 = exp2(spread_stops(m0));
    int far = 4 + 2 * int(pc.step);
    for (int i = 0; i < 4; i++) {
        int2 q = clamp(px + int2((i & 1) != 0 ? far : -far, i > 1 ? far : -far), int2(0), int2(f->res) - 1);
        v0 += exp2(spread_stops(tx(pc.hist_len).Load(int3(q, 0))));
    }
    float grain = 1.2 * sqrt(v0 * .2 / clamp(m0.x * 255, 1, 12)) + 1e-5;
    float l0 = log2(b0 + grain), sd = lerp(.12, .5, grain / (b0 + grain));
    float ss = 2.6 * sqrt(s0.a) + 1e-4 + lum(s0.rgb) * .04;
    float su = 2.2 * sqrt(vu) + .012;
    // Ganz im Licht oder ganz im Schatten gibt es nichts zu glätten: nachts, drinnen und auf freier Fläche
    bool edge = vu > 1e-6;
    float3 d = d0.rgb, s = s0.rgb;
    float u = u0.x, wd = 1, wsp = 1, wu = 1, ad = d0.a, as = s0.a, au = u0.y;
    // Glatte Flächen behalten scharfe Spiegelbilder
    float reach = saturate(r * 4.5 - .12) * (pc.step <= 1 ? 1 : saturate(r * 3 - .3 * log2(float(pc.step)) * .5));
    float2 jit = pc.step > 1 ? (blue2(f, id.xy, pc.step) - .5) * float(pc.step) * .7 : 0;
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            // Weite Schritte kommen mit 12 statt 24 Nachbarn aus
            if ((x == 0 && y == 0) || (pc.step > 1 && abs(x) + abs(y) > 2)) continue;
            int2 q = px + int2(round(float2(x, y) * float(pc.step) + jit));
            if (any(q < 0) || any(float2(q) >= f->res)) continue;
            float qz = tx(pc.depth).Load(int3(q, 0)).x;
            if (qz <= 0) continue;
            float3 qp = world_of(f, (float2(q) + .5) * f->res_inv, qz);
            float k = exp(-(x * x + y * y) * .28);
            float wz = exp(-abs(dot(ng, qp - p)) / (ld * .0035 + .0015));
            float b = k * wz;
            if (b < 1e-4) continue;
            float4 qq = tx(pc.normal).Load(int3(q, 0)) * 2 - 1;
            float3 qn = oct_dec(haut ? qq.zw : qq.xy);
            float c = saturate(dot(n, qn));
            float wn = pow(c, 28);
            float4 qd = tx(pc.in_diff).Load(int3(q, 0));
            float w = b * wn * exp(-abs(log2(exp2(brief_stops(tx(pc.hist_len).Load(int3(q, 0)))) + grain) - l0) / sd);
            d += qd.rgb * w;
            wd += w;
            ad += qd.a * w * w;
            if (reach > 0) {
                float4 qs = tx(pc.in_spec).Load(int3(q, 0));
                float qr = tx(pc.material).Load(int3(q, 0)).x;
                w = b * reach * pow(c, lerp(500, 40, saturate(r * 1.6))) * exp(-abs(qr - r) * 14)
                    * exp(-abs(lum(qs.rgb) - lum(s0.rgb)) / ss);
                s += qs.rgb * w;
                wsp += w;
                as += qs.a * w * w;
            }
            if (edge) {
                float2 qu = tx(pc.in_sun).Load(int3(q, 0)).xy;
                w = b * wn * exp(-abs(qu.x - u0.x) / su);
                u += qu.x * w;
                wu += w;
                au += qu.y * w * w;
            }
        }
    RW[pc.out_diff][px] = float4(d / wd, ad / (wd * wd));
    RW[pc.out_spec][px] = float4(s / wsp, as / (wsp * wsp));
    RW[pc.out_sun][px] = float4(u / wu, au / (wu * wu), 0, 0);
}
