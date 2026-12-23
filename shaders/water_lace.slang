// Schaum, der liegen bleibt: ein Netz aus Bläschen, das mit dem Wasser treibt und beim Vergehen Löcher bekommt. Das
// Muster entsteht einmal und liegt dann als Bild bereit.
#pragma once
#include "water_foam.slang"

/// Meter je Kachel
static const float LACE = 5.3;

float2 lace_tex(float2 p, float lod) { return T2[pc.s->lace].SampleLevel(S_REPEAT, p / LACE, lod).xy; }
/// Zwei Lagen in verschiedener Größe und Richtung, damit sich nichts sichtbar wiederholt
float2 lace(float2 p, float px) {
    float lod = max(log2(px / LACE * 1024), 0);
    float2 r = float2(p.x * .82 - p.y * .57, p.x * .57 + p.y * .82) * .53 + 1.7;
    float k = smoothstep(.3, .7, vnoise(float3(p * .23, 4)));
    return lerp(lace_tex(p, lod), lace_tex(r, max(lod - .9, 0)), k);
}
float2 lace_flow(float2 p, float2 flow, float t, float px) {
    if (length(flow) < .02) return lace(p, px);
    float q = t * .30, a = frac(q), b = frac(q + .5);
    return lerp(lace(p - flow * (a - .5) / .30, px), lace(p - flow * (b - .5) / .30 + 2.9, px), abs(a - .5) * 2);
}
/// Wie weit das Netz bei dieser Menge zugewachsen ist
float grown(float2 l, float2 wash) {
    float a = saturate(wash.y * .95 + wash.x * .35);
    float netz = smoothstep(1.02 - a, 1.20 - a * .72, l.x) * smoothstep(.02, .20, a);
    float decke = smoothstep(.30, 1.15, wash.x + (l.y - .4) * .75 + (l.x - .45) * .55);
    return saturate(max(netz * (.45 + .5 * a), decke));
}
/// wash: frischer und alter Schaum. n: Normale der Wellen
Foam lace_foam(Spot s, float3 n, float2 wash, float amount, float t) {
    Foam o;
    wash = saturate(wash * amount * float2(1.1, 1));
    o.amount = saturate(wash.x + wash.y * .5);
    o.n = n;
    o.cover = 0;
    o.grain = 1;
    o.cloud = saturate(wash.x * 1.3 + wash.y * .25);
    if (o.amount < .012) return o;
    float2 p = s.p.xz, l = lace_flow(p, s.flow, t, s.pxm);
    o.cover = grown(l, wash);
    if (o.cover > .01) {
        float e = .006 + s.pxm;
        float2 a = lace_flow(p + float2(e, 0), s.flow, t, s.pxm), b = lace_flow(p + float2(0, e), s.flow, t, s.pxm);
        float2 g = (float2(a.y, b.y) - l.y) * .35 + float2(grown(a, wash), grown(b, wash)) - o.cover;
        o.n = normalize(n - float3(g.x, 0, g.y) * (.014 + .045 * wash.x) / e);
        o.grain = lerp(.55, 1.15, saturate(l.y * 1.5)) * lerp(.85, 1, saturate(wash.x * 1.5));
    }
    return o;
}
