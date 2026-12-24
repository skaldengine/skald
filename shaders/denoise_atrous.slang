// Entrauschen in der Fläche: Nachbarn mitteln, aber nicht über Kanten, Normalen und Schattengrenzen hinweg.
#pragma once
#include "denoise_types.slang"
#include "math.slang"
#include "noise.slang"
#include "view.slang"

// Mit POOLED (siehe denoise_near.slang) liest die Kachel ihre Umgebung einmal gemeinsam. Das geht nur in der ersten
// Runde, deren Nachbarn höchstens zwei Punkte entfernt sind
#ifdef POOLED
/// Tiefe, dann gestreutes und gespiegeltes Licht, Sonne, kurzes Mittel mit Rauheit. Sieben Worte: So bleibt die Kachel
/// unter 4 KB, und die Karte kann viele zugleich rechnen
struct Near {
    float z;
    uint2 diff, spec;
    uint sun, rest;
};
groupshared Near NEAR[TILE * TILE];
/// Platz des Bildpunkts in der Kachel
static uint2 SPOT;

Near near_of(int2 q) {
    Near n;
    float4 d = tx(pc.in_diff).Load(int3(q, 0)), s = tx(pc.in_spec).Load(int3(q, 0));
    float4 m = tx(pc.hist_len).Load(int3(q, 0));
    n.z = tx(pc.depth).Load(int3(q, 0)).x;
    n.diff = uint2(two(d.xy), two(d.zw));
    n.spec = uint2(two(s.xy), two(s.zw));
    n.sun = two(tx(pc.in_sun).Load(int3(q, 0)).xy);
    n.rest = uint(round(m.y * 255)) << 8 | uint(round(m.z * 255))
        | uint(round(tx(pc.material).Load(int3(q, 0)).x * 255)) << 16;
    return n;
}
#define AT NEAR[tile_slot(SPOT, o)]
float depth_at(int2 q, int2 o) { return AT.z; }
float4 diff_at(int2 q, int2 o) { return float4(both(AT.diff.x), both(AT.diff.y)); }
float4 spec_at(int2 q, int2 o) { return float4(both(AT.spec.x), both(AT.spec.y)); }
float2 sun_at(int2 q, int2 o) { return both(AT.sun); }
float brief_at(int2 q, int2 o) { return float(AT.rest & 0xffff) / 65535 * 32 - 16; }
float rough_at(int2 q, int2 o) { return float(AT.rest >> 16) / 255; }
#undef AT
#else
// q: Punkt im Bild, o: derselbe von der Mitte aus
float depth_at(int2 q, int2 o) { return tx(pc.depth).Load(int3(q, 0)).x; }
float4 diff_at(int2 q, int2 o) { return tx(pc.in_diff).Load(int3(q, 0)); }
float4 spec_at(int2 q, int2 o) { return tx(pc.in_spec).Load(int3(q, 0)); }
float2 sun_at(int2 q, int2 o) { return tx(pc.in_sun).Load(int3(q, 0)).xy; }
float brief_at(int2 q, int2 o) { return brief_stops(tx(pc.hist_len).Load(int3(q, 0))); }
float rough_at(int2 q, int2 o) { return tx(pc.material).Load(int3(q, 0)).x; }
#endif

/// Streuung der Sonne ringsum, in der Mitte zählt sie am meisten
float sun_noise(Frame* f, int2 px) {
    if (saves(f, T_DENOISE_SUN)) {
        // Vier Proben zwischen den Punkten mischen dieselben neun mit denselben Gewichten
        float4 v;
        for (int i = 0; i < 4; i++) {
            float2 q = float2(px) + float2(i & 1, i >> 1);
            v[i] = tx(pc.in_sun).SampleLevel(S_LINEAR, q * f->res_inv, 0).y;
        }
        return dot(v, float4(.25));
    }
    float v = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
            v += tx(pc.in_sun).Load(int3(q, 0)).y * (2 - abs(x)) * (2 - abs(y));
        }
    return v / 16;
}

#ifndef POOLED
[shader("compute")] [numthreads(8, 8, 1)]
void atrous(uint3 id: SV_DispatchThreadID) { even_out(int2(id.xy)); }
#endif

void even_out(int2 px) {
    Frame* f = pc.f;
    if (any(float2(px) >= f->res)) return;
    float z = depth_at(px, 0);
    // Himmel: dasselbe, was das Sammeln über die Zeit dort hinschreibt
    if (z <= 0) {
        RW[pc.out_diff][px] = 0;
        RW[pc.out_spec][px] = 0;
        RW[pc.out_sun][px] = float4(1, 0, 0, 0);
        return;
    }
    float4 d0 = diff_at(px, 0), s0 = spec_at(px, 0);
    float2 u0 = sun_at(px, 0);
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
    Plane face = plane_of(f->inv_vp, ng, p);
    // Streuung leicht vorglätten
    float vu = pc.step <= 4 ? sun_noise(f, px) : 0;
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
    float2 jit = pc.step > 1 ? (blue2(f, uint2(px), pc.step) - .5) * float(pc.step) * .7 : 0;
    // Alle Gewichte sind Potenzen: Addiert wird im Exponenten, jedes braucht dann nur eine. e hoch x ist 2 hoch E · x
    const float E = 1.442695;
    float tight = E / (ld * .0035 + .0015), by_light = E / sd, by_sun = E / su, by_shine = E / ss;
    float sharp = lerp(500, 40, saturate(r * 1.6)), l_shine = lum(s0.rgb);
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            // Weite Schritte kommen mit 12 statt 24 Nachbarn aus
            if ((x == 0 && y == 0) || (pc.step > 1 && abs(x) + abs(y) > 2)) continue;
            int2 o = int2(x, y), q = px + int2(round(float2(o) * float(pc.step) + jit));
            if (any(q < 0) || any(float2(q) >= f->res)) continue;
            float qz = depth_at(q, o);
            if (qz <= 0) continue;
            float b = -float(x * x + y * y) * (.28 * E) - off_plane(face, (float2(q) + .5) * f->res_inv, qz) * tight;
            // Weniger als ein Zehntausendstel
            if (b < -13.2877) continue;
            float4 qq = tx(pc.normal).Load(int3(q, 0)) * 2 - 1;
            float c = log2(clamp(dot(n, oct_dec(haut ? qq.zw : qq.xy)), 1e-6, 1));
            float4 qd = diff_at(q, o);
            float w = exp2(b + c * 28 - abs(log2(exp2(brief_at(q, o)) + grain) - l0) * by_light);
            d += qd.rgb * w;
            wd += w;
            ad += qd.a * w * w;
            if (reach > 0) {
                float4 qs = spec_at(q, o);
                w = reach * exp2(b + c * sharp - abs(rough_at(q, o) - r) * (14 * E)
                    - abs(lum(qs.rgb) - l_shine) * by_shine);
                s += qs.rgb * w;
                wsp += w;
                as += qs.a * w * w;
            }
            if (edge) {
                float2 qu = sun_at(q, o);
                w = exp2(b + c * 28 - abs(qu.x - u0.x) * by_sun);
                u += qu.x * w;
                wu += w;
                au += qu.y * w * w;
            }
        }
    RW[pc.out_diff][px] = float4(d / wd, ad / (wd * wd));
    RW[pc.out_spec][px] = float4(s / wsp, as / (wsp * wsp));
    RW[pc.out_sun][px] = float4(u / wu, au / (wu * wu), 0, 0);
}
