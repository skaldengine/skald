// Was ein Rennen am Lack hinterlässt: Schrammen auf der Seite, die etwas abbekam, und Dreck von unten und hinter den
// Rädern. Beides steht am Ding (Instance.scars), nicht am Material, und gilt in den Achsen seines Modells.
#pragma once
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

/// Feine Striche längs `q.x`, unterschiedlich lang und tief. Weit weg werden sie zu einem matten Fleck
float strokes(float2 q, float seed, float much, float px) {
    // Verschieden breite Bündel: grobe Riefen und viele feine
    float rough = vnoise(float3(q.x * 1.7, q.y * 46, seed)), fine = vnoise(float3(q.x * 4.3, q.y * 260, seed + 9));
    float a = smoothstep(.80 - .34 * much, .86 - .28 * much, rough);
    float b = smoothstep(.74 - .30 * much, .80 - .24 * much, fine);
    float far = saturate(px * 160);
    return lerp(max(a, b * .8), .28 * much, far);
}
void scars(inout Work w, VOut v) {
    uint s = w.i->scars;
    float4 side = float4(s & 63, (s >> 6) & 63, (s >> 12) & 63, (s >> 18) & 63) / 63;
    float dirt = float(s >> 24) / 255;
    float3 p = v.local, n = normalize(v.rest);
    float px = length(w.lx) + length(w.ly);
    // Vorn, hinten, links, rechts: Wohin die Fläche zeigt
    float4 face = saturate(float4(-n.z, n.z, -n.x, n.x) * 1.7 - .35);
    float long_ = max(face.x * side.x, face.y * side.y), flank = max(face.z * side.z, face.w * side.w);
    float much = max(long_, flank);
    if (much > .01) {
        float2 q = flank > long_ ? p.zy : p.xy;
        // Getroffen wird, was am weitesten vorsteht, und nie alles gleich
        float where = fbm3(p * float3(2.1, 3.4, 2.1) + 31, 3) * 1.7 + .22 - abs(p.y - .52) * .9;
        float spot = smoothstep(1.05 - much, 1.35 - much, where + .12);
        float cut = strokes(q + (vnoise(p * 1.3) - .5) * .06, 3, much, px) * spot;
        // Wo es ganz hart war, blankes Blech, sonst Grundierung
        float bare = cut * smoothstep(.45, .95, much * where);
        w.s.base = lerp(w.s.base, lerp(float3(.34, .33, .32), float3(.52, .52, .53), bare), cut * .85);
        w.s.rough = lerp(w.s.rough, lerp(.62, .38, bare), max(cut, spot * .45 * much));
        w.s.metal = lerp(w.s.metal, bare, cut);
        // Beulen: Die Fläche ist nicht mehr glatt, die Spiegelung verrät es
        float e = .03;
        float3 b = p * 6.5;
        float d0 = vnoise(b);
        float3 g = float3(vnoise(b + float3(e, 0, 0)), vnoise(b + float3(0, e, 0)), vnoise(b + float3(0, 0, e))) - d0;
        g = g / e * .20 * spot * much;
        g -= n * dot(g, n);
        g = float3(dot(w.i->m0.xyz, g), dot(w.i->m1.xyz, g), dot(w.i->m2.xyz, g));
        w.s.n = normalize(w.s.n - g / max(w.i->scale, 1e-3));
    }
    if (dirt > .004) {
        // Unten am meisten, hinter den Rädern in Fahnen, oben nur Staub
        float low = smoothstep(.95, .12, p.y + (fbm3(p * float3(5, 9, 2.4), 3) - .45) * .5);
        float fan = max(smoothstep(.62, .0, abs(p.z + .72) + p.y * .35), smoothstep(.62, .0, abs(p.z - 1.95) + p.y * .3));
        float speck = smoothstep(.66, .80, vnoise(p * 95)) * saturate(1 - px * 40);
        float top = saturate(n.y) * .30;
        float k = saturate((max(low, fan * .9) * 1.15 + top + speck * .5 * low) * dirt * 1.35 - .12 * (1 - dirt));
        k *= .82 + .30 * vnoise(p * float3(31, 12, 9));
        w.s.base = lerp(w.s.base, float3(.235, .190, .135) * (.8 + .4 * vnoise(p * 7)), saturate(k) * .92);
        w.s.rough = lerp(w.s.rough, .93, saturate(k * 1.4));
        w.s.metal *= 1 - saturate(k * 1.2);
    }
}
