// Schaum: Blasennetz, das bei mehr Schaum zu einer Decke zusammenwächst. Wo wie viel entsteht und wie er aussieht.
#pragma once
#include "noise.slang"
#include "water_relief.slang"

/// So viel bleibt von einem Muster mit so vielen Zellen je Meter, wenn ein Bildpunkt `px` Meter misst. Was kleiner ist
/// als ein Bildpunkt, wird zu seinem Mittel: Sonst wäre jeder Punkt in jedem Bild ein anderer Zufall
float4 kept(float px, float4 cells) {
    float4 k = saturate((.95 - px * cells) / .55);
    return k * k * (3 - 2 * k);
}
static const float4 BUBBLES = float4(2.1, 5.3, 13, 31);
float bubbles(float2 p, float t, float4 keep) {
    float a = vnoise(float3(p * BUBBLES.x, t * .5)) - .5;
    float b = keep.y > 0 ? vnoise(float3(p * BUBBLES.y + 9, t * .8)) - .5 : 0;
    float c = keep.z > 0 ? vnoise(float3(p * BUBBLES.z + 3, t * 1.3)) - .5 : 0;
    float e = keep.w > 0 ? vnoise(float3(p * BUBBLES.w, t * 2)) - .5 : 0;
    // Die festen Zahlen sind die Mittel der beiden Teile daneben
    float netz = 1 - lerp(.627, saturate(abs(a) * 5), keep.x) * lerp(.726, saturate(abs(b) * 5 + .15), keep.y);
    return saturate(netz * .62 + b * .25 * keep.y + c * .35 * keep.z + e * .30 * keep.w + .10);
}
/// So weit streute das Weggelassene: Um so viel weicher werden die Schwellen, dann bleibt gleich viel Schaum
float bubbles_lost(float4 keep) {
    return 1.2 * sqrt(dot(1 - keep * keep, float4(.0237, .0186, .0034, .0025)));
}
/// Netz, das mit der Strömung treibt
float foam_pattern(float2 p, float2 flow, float t, float4 keep) {
    float sp = length(flow);
    if (sp < .03) return bubbles(p, t, keep);
    float q = t * .45, a = frac(q), b = frac(q + .5);
    return lerp(bubbles(p - flow * (a - .5) / .45, t, keep), bubbles(p - flow * (b - .5) / .45 + 5.3, t, keep),
        abs(a - .5) * 2);
}

/// Schaum rund um den Aufschlag eines Wasserfalls
float foam_at_fall(Fall a, float2 xz, float t) {
    float2 r = xz - a.base.xz;
    float l = length(float2(max(abs(dot(r, float2(-a.dir.y, a.dir.x))) - a.width * .4, 0), dot(r, a.dir) - .5));
    float unruhe = (vnoise(float3(r * .8 - normalize(r + .01) * t * 1.3, t * .4)) - .5) * .7;
    return saturate(1.25 * exp(-l * .42) + unruhe * exp(-l * .16));
}
/// Wie viel Schaum: am Ufer, in Schnellen, auf brechenden Kämmen, unter Fällen
float foam_amount(Spot s, Relief r, float amount, float t) {
    float2 xz = s.p.xz;
    float ufer = (1 - s.sim_k * .85) * smoothstep(.16, .0, s.thick) * (.10 + min(s.speed, 2) * .34)
        * smoothstep(.36, .62, vnoise(float3(xz * .55, 3 + t * .05)));
    float unruhe = (vnoise(float3(xz * 1.1, 7 + t * .15)) - .5) * .5 * smoothstep(.02, .1, s.steep);
    float schnell = smoothstep(.06, .45, s.steep + unruhe) * 1.15 + smoothstep(1.2, 3.5, s.speed) * .35;
    float kamm = saturate(-r.wave.fold * 1.4 - .55);
    float ringe = saturate(r.ring * 1.5 - .25);
    float fm = saturate((ufer + schnell + kamm + ringe + s.place.w * 1.1 + s.sim.z * s.sim_k * .85) * amount)
        * smoothstep(.75, .42, s.steep);
    for (uint k = 0; k < pc.s->falls_n && s.steep < .4; k++) fm = max(fm, foam_at_fall(pc.s->falls[k], xz, t));
    return fm;
}

struct Foam {
    float amount;
    float cover; // wie weit er das Wasser verdeckt
    float3 n;
    float grain; // Helligkeit der Bläschen
    float cloud; // Luftblasen unter der Oberfläche
};
/// Dünner Schaum ist ein Netz aus Bläschen, dichter eine Decke mit Relief. n: Normale der Wellen
Foam foam_at(Spot s, float3 n, float fm, float t) {
    Foam o;
    o.amount = fm;
    o.cover = 0;
    o.n = n;
    o.grain = 1;
    o.cloud = 0;
    if (fm > .01) {
        float2 xz = s.p.xz;
        float4 keep = kept(s.pxm, BUBBLES);
        float b = foam_pattern(xz, s.flow, t, keep), w = bubbles_lost(keep);
        o.cover = pow(smoothstep(1.02 - fm - w, 1.50 - fm * .62 + w, b + .10), 1.25) * saturate(fm * 2.0);
        float2 zug = xz * 1.7 - s.flow * t * .8;
        float fine = kept(s.pxm, float4(4.6)).x;
        float flocken = vnoise(float3(zug, t * .3)) + (vnoise(float3(zug * 2.7 + 5, t * .5)) - .5) * .5 * fine - .5;
        o.cloud = saturate(fm * 1.25 + (b - .45) * .9 + flocken * 1.1 - .12);
        if (o.cover > .02) {
            float e = .012 + s.pxm;
            float2 g = float2(foam_pattern(xz + float2(e, 0), s.flow, t, keep),
                           foam_pattern(xz + float2(0, e), s.flow, t, keep))
                - b;
            o.n = normalize(n - float3(g.x, 0, g.y) * .05 / e);
            o.grain = lerp(.50, 1.08, smoothstep(.35 - w, .95 + w, b));
        }
    }
    return o;
}
