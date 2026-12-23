// Autolack: Grundlack mit Metallflocken unter einem glatten Klarlack, siehe docs/en/materials.md. Hier entsteht, was in
// die Bilder für das Licht kommt; beleuchtet wird er in composite_paint.slang und rt_parts.slang (Kennung K_PAINT).
#pragma once
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

/// Grundlage eines Materials, das keine Texturen nennt
void plain_base(inout Work w) {
    w.s.base = w.m.a.tint.rgb;
    w.s.height = .5;
    w.s.n = w.n;
    w.s.ao = 1;
    w.s.rough = w.m.a.rough;
    w.s.metal = w.m.a.metal;
    w.s.mask = 0;
}
/// Drei Zufallszahlen zu einem Fach im Raum (Jarzynski und Olano 2020, pcg3d)
float3 random3(int3 p) {
    uint3 v = uint3(p) * 1664525u + 1013904223u;
    v += v.yzx * v.zxy;
    v ^= v >> 16u;
    v += v.yzx * v.zxy;
    return float3(v >> 8u) / 16777216.0;
}
/// Neigung der Flocke an einer Stelle, je Achse -1 bis 1. Zwei versetzte Gitter mit verrückten Mitten: die nähere Mitte
/// gewinnt, das gibt unregelmäßige Vielecke statt Kästchen
float3 flake(float3 q) {
    float3 a = floor(q), b = floor(q + .5);
    float3 ra = random3(int3(a)), rb = random3(int3(b) + int3(911, 353, 157));
    float3 da = q - a - .5 - (ra - .5) * .6, db = q - b - (rb - .5) * .6;
    return frac((dot(da, da) < dot(db, db) ? ra : rb) * 61.7) * 2 - 1;
}

/// Farbe je Blickwinkel, dazu die feinen Wellen vom Spritzen, die der Klarlack im Spiegelbild zeigt
void paint(inout Work w, VOut v) {
    Paint p = w.m.paint;
    float nv = saturate(dot(w.n, w.view));
    w.s.base *= lerp(float3(1), p.flip, pow(1 - nv, 2.2));
    w.s.metal = p.metal;
    w.s.rough = p.coat_rough;
    w.special = K_PAINT * 4;
    float foot = max(length(w.lx), length(w.ly)) * w.i->scale, near = smoothstep(.004, .001, foot) * p.peel;
    if (near <= .01) return;
    float3 q = v.local * w.i->scale * 160;
    w.s.n = normalize(w.s.n + (float3(vnoise(q), vnoise(q + 17), vnoise(q + 43)) - .5) * .022 * near);
}
/// Zum Schluss, nach Nässe und Schnee: die Kanäle so belegen, wie das Licht sie liest
void paint_done(inout Work w, VOut v) {
    if ((w.m.flags & M_PAINT) == 0 || w.special == 0) return;
    // Unter Schnee ist er nur noch Untergrund
    if (w.snowed > .5) {
        w.special = 0;
        return;
    }
    // Ein leuchtender Aufkleber braucht den Kanal, in dem sonst die Flocken stehen
    if (any(w.emissive > .01)) {
        w.special = 0;
        return;
    }
    Paint p = w.m.paint;
    // Wo Dreck, Blut oder ein Aufkleber den Grundlack verdeckt, blitzt keine Flocke
    float bare = p.metal > .05 ? saturate(w.s.metal / p.metal) : 1;
    w.sparkle = 0;
    w.sss = p.rough;
    // Flocken sind kleiner als ein Bildpunkt: Weiter weg steht eine größere für viele, weich gemischt
    float foot = max(length(w.lx), length(w.ly)) * w.i->scale;
    float step = max(log2(foot * 1.5 / p.flake_size), 0), whole = floor(step);
    float3 q = v.local * w.i->scale / (p.flake_size * exp2(whole));
    float3 tilt = lerp(flake(q), flake(q * .5), smoothstep(.3, .7, step - whole));
    w.emissive = float3(oct_enc(normalize(w.s.n + tilt * .30)) * .5 + .5, p.flakes * bare * exp2(-step * .45));
}
