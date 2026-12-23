// Entrauschen über die Zeit: Licht aus dem letzten Bild an derselben Stelle der Welt weiterverwenden.
#pragma once
#include "denoise_types.slang"
#include "math.slang"
#include "noise.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void temporal(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float z = tx(pc.depth).Load(int3(px, 0)).x;
    if (z <= 0) {
        RW[pc.out_diff][px] = 0;
        RW[pc.out_spec][px] = 0;
        RW[pc.out_sun][px] = float4(1, 0, 0, 0);
        RW[pc.out_len][px] = 0;
        return;
    }
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 p = world_of(f, uv, z);
    float3 ng = oct_dec(tx(pc.normal).Load(int3(px, 0)).zw * 2 - 1);
    float4 mt = tx(pc.material).Load(int3(px, 0));
    float3 d = tx(pc.in_diff).Load(int3(px, 0)).rgb, s = tx(pc.in_spec).Load(int3(px, 0)).rgb;
    float su = tx(pc.in_sun).Load(int3(px, 0)).x;

    // Nachbarschaft: räumliche Streuung und Grenzen gegen Nachziehen. Die 13 nächsten von 5 × 5 Punkten genügen, denn
    // was davon gemerkt wird, mittelt sich noch über die Zeit
    float3 dm = 0, sm = 0, s2 = 0;
    float d2 = 0, um = 0, u2 = 0, c = 0;
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            if (x * x + y * y > 4) continue;
            int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
            float3 a = tx(pc.in_diff).Load(int3(q, 0)).rgb, b = tx(pc.in_spec).Load(int3(q, 0)).rgb;
            float u = tx(pc.in_sun).Load(int3(q, 0)).x;
            dm += a;
            d2 += sq(lum(a));
            sm += b;
            s2 += b * b;
            um += u;
            u2 += u * u;
            c++;
        }
    dm /= c;
    sm /= c;
    um /= c;
    float dv = max(d2 / c - sq(lum(dm)), 0);
    float3 ss = sqrt(max(s2 / c - sm * sm, 0));
    float us = sqrt(max(u2 / c - um * um, 0));

    // Vorherige Position mit vier geprüften Nachbarn
    float2 way = tx(pc.motion).Load(int3(px, 0)).xy, pu = uv + way;
    // Bewegte Figuren: Tiefe vergleichen, nicht Weltposition
    float mv = length(way * f->res);
    float2 q = pu * f->res - .5;
    int2 b0 = int2(floor(q));
    float2 fr = q - float2(b0);
    float4 hd = 0, hs = 0;
    float2 hu = 0;
    float hl = 0;
    float2 hm = 0;
    float ws = 0;
    float dist = length(p - f->cam), mv = length((pu - uv) * f->res);
    float3 was = was_at(f, p, pu);
    if (f->reset == 0)
        for (int k = 0; k < 4; k++) {
            int2 o = b0 + int2(k & 1, k >> 1);
            if (any(o < 0) || any(float2(o) >= f->res)) continue;
            float pz = tx(pc.prev_depth).Load(int3(o, 0)).x;
            if (pz <= 0) continue;
            float4 pw = mul(f->inv_vp_prev, float4((float2(o) + .5) * f->res_inv * 2 - 1, pz, 1));
            pw /= pw.w;
            float3 pn = oct_dec(tx(pc.prev_normal).Load(int3(o, 0)).zw * 2 - 1);
            if (abs(dot(ng, pw.xyz - was)) > dist * .012 + mv * .004 + .006 || dot(pn, ng) < .6) continue;
            float w = ((k & 1) != 0 ? fr.x : 1 - fr.x) * ((k >> 1) != 0 ? fr.y : 1 - fr.y);
            w = max(w, 1e-3);
            hd += tx(pc.hist_diff).Load(int3(o, 0)) * w;
            hs += tx(pc.hist_spec).Load(int3(o, 0)) * w;
            hu += tx(pc.hist_sun).Load(int3(o, 0)).xy * w;
            float4 m = tx(pc.hist_len).Load(int3(o, 0));
            hl += m.x * w;
            hm += float2(exp2(brief_stops(m)), exp2(spread_stops(m))) * w;
            ws += w;
        }
    float n = 0;
    float2 mo = float2(lum(d), sq(lum(d)));
    float brief = lum(dm), spread = dv;
    if (ws > .01) {
        hd /= ws;
        hs /= ws;
        hu /= ws;
        hm /= ws;
        n = min(hl / ws * 255, 40);
        // Diffus: nur bei deutlichem Lichtwechsel schneller nachführen (Feuer flackert)
        // Ein Bild allein sagt wenig: Trifft gerade kein Strahl das Fenster, ist das Licht nicht fort. Deshalb zählt
        // das Mittel der letzten Bilder, gemessen an der Streuung. Sonst sänke das Licht schnell und stiege langsam
        float hist = lum(hd.rgb);
        brief = lerp(hm.x, brief, max(1 / (n + 1), .17));
        spread = lerp(hm.y, spread, max(1 / (n + 1), .04));
        float ch = saturate(abs(hist - brief) / max(sqrt(spread) * .25 + (hist + brief) * .25, 1e-5) - .55);
        n = lerp(n, min(n, 3), ch);
        float ad = max(1 / (n + 1), .035);
        d = lerp(hd.rgb, d, ad);
        mo = lerp(float2(hist, sq(hist) + hd.a), mo, ad);
        // Spiegelungen wandern anders als die Fläche: Verlauf auf Nachbarschaft begrenzen
        float tight = lerp(1.1, 3.2, smoothstep(.12, .6, mt.x));
        hs.rgb = clamp(hs.rgb, sm - ss * tight, sm + ss * tight);
        float nsp = min(n, lerp(9, 30, smoothstep(.1, .6, mt.x)));
        s = lerp(hs.rgb, s, 1 / (nsp + 1));
        hu.x = clamp(hu.x, um - us * 1.1 - .03, um + us * 1.1 + .03);
        su = lerp(hu.x, su, max(1 / (n + 1), .07));
    }
    float vr = max(mo.y - sq(mo.x), 0);
    if (n < 5) vr = max(vr, dv) * (6 - n);
    RW[pc.out_diff][px] = float4(d, min(vr, F16_MOST));
    RW[pc.out_spec][px] = float4(s, min(sq(lum(ss)) / (n + 1), F16_MOST));
    RW[pc.out_sun][px] = float4(su, us * us / (n * .3 + 1), 0, 0);
    uint r = seed_of(id.xy, f->number, 21);
    RW[pc.out_len][px] = pack_memory(n + 1, brief, spread, rnd(r));
}
