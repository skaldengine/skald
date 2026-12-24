// Entrauschen über die Zeit: Licht aus dem letzten Bild an derselben Stelle der Welt weiterverwenden.
#pragma once
#include "denoise_types.slang"
#include "math.slang"
#include "noise.slang"
#include "view.slang"

/// Licht der Kachel und zwei Punkte ringsum: Farbe des gestreuten und des gespiegelten Lichts, Sonne
groupshared uint4 LIGHT[TILE * TILE];
void light_in(uint n, out float3 a, out float3 b, out float u) {
    uint4 v = LIGHT[n];
    float2 m = both(v.y), l = both(v.w);
    a = float3(both(v.x), m.x);
    b = float3(m.y, both(v.z));
    u = l.x;
}
uint4 light_of(int2 q) {
    float3 a = tx(pc.in_diff).Load(int3(q, 0)).rgb, b = tx(pc.in_spec).Load(int3(q, 0)).rgb;
    return uint4(two(a.xy), two(float2(a.z, b.x)), two(b.yz), two(float2(tx(pc.in_sun).Load(int3(q, 0)).x, 0)));
}

/// Was von diesem Punkt gemerkt ist
struct Past {
    float4 diff, spec;
    float2 sun;
    float len;
    float2 brief; // kurzes Mittel und Streuung der Strahlen
    float sum; // Gewicht, 0 = hier war etwas anderes
};
void recall(inout Past o, int2 q, float w, bool light) {
    if (light) {
        o.diff += tx(pc.hist_diff).Load(int3(q, 0)) * w;
        o.spec += tx(pc.hist_spec).Load(int3(q, 0)) * w;
        o.sun += tx(pc.hist_sun).Load(int3(q, 0)).xy * w;
    }
    float4 m = tx(pc.hist_len).Load(int3(q, 0));
    o.len += m.x * w;
    o.brief += float2(exp2(brief_stops(m)), exp2(spread_stops(m))) * w;
    o.sum += w;
}
/// Die vier Nachbarn der Stelle q (in Bildpunkten) im letzten Bild, jeder geprüft
/// e: Ebene der Fläche im letzten Bild, far: so weit darf einer daneben liegen
Past past_at(Frame* f, float2 q, Plane e, float3 ng, float far) {
    Past o = {};
    int2 b0 = int2(floor(q));
    float2 fr = q - float2(b0);
    // Mitten im Bild kommen Tiefe und Normale der vier auf einmal, hier umsortiert in die Reihenfolge der Schleife
    bool quick = saves(f, T_DENOISE_PAST) && all(b0 >= 0) && all(float2(b0) + 1 < f->res);
    float2 mid = (float2(b0) + 1) * f->res_inv;
    float4 z4 = 0, nx = 0, ny = 0;
    if (quick) {
        z4 = tx(pc.prev_depth).GatherRed(S_POINT, mid).wzxy;
        nx = tx(pc.prev_normal).GatherBlue(S_POINT, mid).wzxy;
        ny = tx(pc.prev_normal).GatherAlpha(S_POINT, mid).wzxy;
    }
    float4 w4 = 0;
    for (int k = 0; k < 4; k++) {
        int2 c = b0 + int2(k & 1, k >> 1);
        if (any(c < 0) || any(float2(c) >= f->res)) continue;
        float z = quick ? z4[k] : tx(pc.prev_depth).Load(int3(c, 0)).x;
        if (z <= 0) continue;
        float2 pn = quick ? float2(nx[k], ny[k]) : tx(pc.prev_normal).Load(int3(c, 0)).zw;
        if (off_plane(e, (float2(c) + .5) * f->res_inv, z) > far || dot(oct_dec(pn * 2 - 1), ng) < .6) continue;
        float w = ((k & 1) != 0 ? fr.x : 1 - fr.x) * ((k >> 1) != 0 ? fr.y : 1 - fr.y);
        w4[k] = max(w, 1e-3);
    }
    // Gehören alle vier dazu, mischt die Karte selbst. Die Länge des Verlaufs geht nur einzeln, sie steckt in Stücken
    bool whole = quick && all(w4 > 0);
    for (int k = 0; k < 4; k++)
        if (w4[k] > 0) recall(o, b0 + int2(k & 1, k >> 1), w4[k], !whole);
    if (whole) {
        float2 uv = (q + .5) * f->res_inv;
        o.diff = tx(pc.hist_diff).SampleLevel(S_LINEAR, uv, 0) * o.sum;
        o.spec = tx(pc.hist_spec).SampleLevel(S_LINEAR, uv, 0) * o.sum;
        o.sun = tx(pc.hist_sun).SampleLevel(S_LINEAR, uv, 0).xy * o.sum;
    }
    return o;
}

[shader("compute")] [numthreads(8, 8, 1)]
void temporal(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint3 at: SV_GroupThreadID,
    uint index: SV_GroupIndex) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    bool pooled = saves(f, T_DENOISE_GROUP);
    if (pooled)
        for (uint i = index; i < TILE * TILE; i += 64) LIGHT[i] = light_of(tile_at(f, tile.xy, i));
    GroupMemoryBarrierWithGroupSync();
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
    float3 d = 0, s = 0;
    float su = 0;

    // Nachbarschaft: räumliche Streuung und Grenzen gegen Nachziehen. Die 13 nächsten von 5 × 5 Punkten genügen, denn
    // was davon gemerkt wird, mittelt sich noch über die Zeit
    float3 dm = 0, sm = 0, s2 = 0;
    float d2 = 0, um = 0, u2 = 0, c = 0;
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            if (x * x + y * y > 4) continue;
            float3 a, b;
            float u;
            if (pooled) light_in(tile_slot(at.xy, int2(x, y)), a, b, u);
            else {
                int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
                a = tx(pc.in_diff).Load(int3(q, 0)).rgb;
                b = tx(pc.in_spec).Load(int3(q, 0)).rgb;
                u = tx(pc.in_sun).Load(int3(q, 0)).x;
            }
            if (x == 0 && y == 0) {
                d = a;
                s = b;
                su = u;
            }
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
    float mv = length(way * f->res), dist = length(p - f->cam);
    Past o = {};
    if (f->reset == 0) {
        Plane e = plane_of(f->inv_vp_prev, ng, was_at(f, p, pu));
        o = past_at(f, pu * f->res - .5, e, ng, dist * .012 + mv * .004 + .006);
    }
    float n = 0;
    float2 mo = float2(lum(d), sq(lum(d)));
    float brief = lum(dm), spread = dv;
    if (o.sum > .01) {
        float4 hd = o.diff / o.sum, hs = o.spec / o.sum;
        float2 hu = o.sun / o.sum, hm = o.brief / o.sum;
        n = min(o.len / o.sum * 255, 40);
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
