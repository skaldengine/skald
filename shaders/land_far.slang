// Was weit weg niemand mehr einzeln zeichnet, malt der Boden: die Kronen der Wälder und das Wasser.
#pragma once
#include "land_types.slang"
#include "material_pixel.slang"
#include "noise.slang"

/// Eine Krone im Wald von oben
struct Crown {
    float2 lean; // wohin sie sich hier wölbt, am Rand 1 lang
    float2 dice; // eigener Zufall
    float edge; // 0 in der Mitte, ab 1 Lücke
};
/// Die Krone über dieser Stelle. `p` in Kronenbreiten
Crown crown_at(float2 p) {
    int2 c = int2(floor(p));
    Crown best = {};
    best.edge = 9;
    [loop]
    for (int k = 0; k < 9; k++) {
        int2 q = c + int2(k % 3, k / 3) - 1;
        uint h = pcg(uint(q.x) + pcg(uint(q.y)));
        float2 r = float2(h & 0xFFFF, h >> 16) / 65535;
        float2 d = (p - float2(q) - .15 - r * .7) / lerp(.5, .85, frac(r.x * 7 + r.y * 13));
        float e = dot(d, d);
        if (e < best.edge) {
            best.edge = e;
            best.lean = d;
            best.dice = frac(r * 5.3 + r.yx * 3.1);
        }
    }
    return best;
}
/// Wald: Kronen, solange ein Bildpunkt sie trennt, danach nur noch ihr Mittel und die Farbe der Bestände
void far_wood(inout Work w, VOut v, View<LandLook> l, float wood) {
    float far = smoothstep(.75, 1.25, w.dist / l.wood_from) * smoothstep(.12, .5, wood);
    if (far <= .01) return;
    float3 p = v.place;
    // Quer zum Blick ist ein Bildpunkt am kleinsten: Der längs gestreckte verwischt sonst alles
    float px = min(length(v.dwx), length(v.dwy)) + .25 * max(length(v.dwx), length(v.dwy));
    float big = vnoise(float3(p.xz * .021, 3)), one = vnoise_seen(float3(p.xz * .19, 5), px * .19);
    far *= smoothstep(.25, .55, wood + (one - .5) * .7 * smoothstep(5000, 1200, w.dist));
    if (far <= .01) return;
    float sharp = smoothstep(4.5, 1.2, px);
    float light = .82, sky = .74;
    float2 hue = float2(big, .5), lean = 0;
    if (sharp > 0) {
        Crown c = crown_at(p.xz / 6.5);
        light = lerp(light, lerp(.6, 1.35, c.dice.x) * lerp(1, .55, saturate(c.edge)), sharp);
        sky = lerp(sky, lerp(1, .42, saturate(c.edge)), sharp);
        hue.y = lerp(.5, c.dice.y, sharp);
        lean = c.lean / max(1, length(c.lean)) * sharp;
    }
    // Bestände sind gelber oder blauer, darin jeder Baum noch einmal für sich
    float warm = (hue.x - .5) * .7 + (hue.y - .5) * .5;
    float3 tone = float3(1 + .55 * warm, 1 + .12 * warm, 1 - .5 * warm) * lerp(.8, 1.3, big);
    w.s.base = lerp(w.s.base, l.wood * tone * light, far);
    w.s.rough = lerp(w.s.rough, 1, far);
    w.s.ao = lerp(w.s.ao, sky, far);
    float3 up = normalize(w.n + float3(0, .4, 0));
    w.s.n = normalize(lerp(w.s.n, normalize(up + float3(lean.x, 0, lean.y) * 1.1), far * .85));
    w.sss = lerp(w.sss, .25, far);
    w.sparkle *= 1 - far;
}
void far_water(inout Work w, View<LandLook> l, float water) {
    float wet = smoothstep(.45, .55, water) * smoothstep(.9, 1.1, w.dist / l.water_from);
    if (wet <= .01) return;
    w.s.base = lerp(w.s.base, l.water, wet);
    w.s.rough = lerp(w.s.rough, .12, wet);
    w.s.n = normalize(lerp(w.s.n, float3(0, 1, 0), wet));
    w.s.ao = lerp(w.s.ao, 1, wet);
    w.sparkle *= 1 - wet;
    w.sss *= 1 - wet;
}
