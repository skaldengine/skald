// Spuren des Gebrauchs: Knitterfalten im Stoff, Schmutz, Wasserläufe und blank geriebene Kanten.
#pragma once
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

/// Ein Grat des Faltenmusters, grob und fein
float crease(float3 q) { return abs(vnoise(q) - .5) * 1.4 + abs(vnoise(q * 2.3 + 9) - .5) * .55; }

/// Knitterfalten: flach verlaufende Grate, an Bund und Beugen dichter
void folds(inout Work w, VOut v) {
    float3 q = v.local * float3(1, .62, 1) * 7.5;
    q += (vnoise(q * .5) - .5) * 2.4;
    float e = .09;
    float k0 = crease(q);
    float3 g = float3(crease(q + float3(e, 0, 0)), crease(q + float3(0, e, 0)), crease(q + float3(0, 0, e))) - k0;
    g /= e;
    // Auch Flecken und Saum verblassen, bevor sie niemand mehr rechnet
    float seen = smoothstep(26, 20, w.dist), str = w.m.folds * .55 * smoothstep(26, 12, w.dist), dye = seen;
    float3 rn = normalize(v.rest);
    if (w.i->skinned == nullptr) {
        // Was auf einem Tisch liegt, wirft keine Falten. Und an Vorhang und Decke sind Falten Form, keine Flecken
        str *= smoothstep(.90, .50, abs(rn.y));
        dye *= .25;
    }
    g -= rn * dot(g, rn);
    if (w.i->skinned != nullptr) {
        float3 rt = normalize(v.rest_t - rn * dot(rn, v.rest_t)), rb = cross(rn, rt);
        g = w.t * dot(g, rt) + w.b * v.tangent.w * dot(g, rb);
    } else
        g = float3(dot(w.i->m0.xyz, g), dot(w.i->m1.xyz, g), dot(w.i->m2.xyz, g));
    // Knittern neigt Stoff höchstens um gut 30 Grad. Steiler stünden die Grate quer zum Blick, und ihr Rand leuchtete
    // wie nasses Plastik
    g *= str;
    w.s.n = normalize(w.s.n - g / sqrt(1 + dot(g, g) * 2.6));
    w.s.ao *= lerp(1, saturate(.45 + k0 * 1.5), str);
    w.s.base *= lerp(1, .62 + k0 * .95, str * dye);
    // Verblichen, geflickt, unten nass und schmutzig
    float fl = fbm_seen(v.local * 3.1 + 40, 4, foot_of(w.lx, w.ly) * 3.1);
    w.s.base *= lerp(float3(1), lerp(float3(.70, .68, .66), float3(1.16, 1.14, 1.10), fl), dye);
    if (w.i->skinned != nullptr) {
        float hem = smoothstep(.62, .12, v.local.y + (fl - .5) * .5) * seen;
        w.s.base = lerp(w.s.base, w.s.base * float3(.38, .34, .30), hem * .8);
        w.s.rough = lerp(w.s.rough, .55, hem * .5);
    }
}

/// Dreck in den Winkeln, Wasserläufe unter dem Schnee, blank geriebene Kanten, Flecken
void wear(inout Work w, VOut v) {
    float foot = foot_of(w.lx, w.ly);
    float w1 = fbm_seen(v.local * 1.9 + 11, 4, foot * 1.9), w2 = fbm_seen(v.local * 8.5 + 3, 3, foot * 8.5);
    float dirt = saturate((1 - v.color.r) * 1.7 + (w1 - .54) * 1.7) * w.m.wear;
    // Kanten nach der Krümmung des Netzes, mit Lücken: Gerieben wird, wo man hinkommt
    float bend = saturate(v.bend / w.i->scale * .016 - .25) * smoothstep(.40, .62, w1 + (w2 - .5) * .6);
    float edge = saturate(max((v.color.b - .66) * 2.6 + (w2 - .5) * .5, bend)) * w.m.wear;
    // Wasser läuft nur an Wänden
    float run = smoothstep(.5, .2, abs(w.n.y)) * w.m.wear;
    if (run > 0) run *= smoothstep(.50, .72, fbm_seen(v.local * float3(7, .55, 7), 3, foot * 7) + (w1 - .5) * .3);
    w.s.base *= lerp(float3(1), float3(.42, .37, .32), dirt * .85);
    w.s.base *= lerp(1, .58, run * .8);
    w.s.base = lerp(w.s.base, w.s.base * 1.45 + .012, edge * .7);
    w.s.rough = saturate(w.s.rough + dirt * .16 - run * .30 - edge * .08 + (w2 - .5) * .22 * w.m.wear);
}
