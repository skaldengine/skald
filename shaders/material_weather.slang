// Was das Wetter mit Oberflächen macht: Nässe, Pfützen, Rinnsale, Schnee auf Wiesen, Laub im Herbst.
#pragma once
#include "ground_maps.slang"
#include "material_drops.slang"
#include "material_snow.slang"
#include "material_wet.slang"
#include "rings.slang"
#include "road_dry.slang"
#include "roof.slang"

/// Boden aus der Höhenkarte: x Höhe, y wie sehr sich dort Wasser sammelt (0 bis 1)
float2 soil_at(Scene f, float2 xz) {
    AirView a = view(f.air);
    float2 u = (xz - a.soil_corner) * a.soil_scale;
    if ((a.on & AIR_SOIL) == 0 || any(u < .002) || any(u > .998)) return float2(-1e4, .35);
    return map(a.soil).SampleLevel(S_LINEAR, u, 0).xy;
}

/// Nass wird, was nach oben zeigt oder dem Regen entgegen. Unterseiten bleiben trocken
float facing_rain(AirView a, float3 n) { return smoothstep(-.45, .20, n.y - dot(n.xz, a.rain_dir.xz) * 1.4); }

/// Wasser füllt Poren: dunkler, satter, glatter (nach Lagarde)
void soak(inout Work w, float nass) {
    float poren = saturate((w.s.rough - .38) / .42) * (1 - w.s.metal);
    // Stoff, Moos und Laub saugen: Zwischen den Fasern steht kein glatter Film, sie werden dunkel und satt statt blank
    float faser = smoothstep(.70, .90, w.s.rough) * (1 - w.s.metal);
    float3 satt = w.s.base * lerp(float3(1), w.s.base / max(lum(w.s.base), .02), lerp(.22, .34, faser));
    w.s.base = lerp(w.s.base, satt * lerp(lerp(.86, .44, poren), .66, faser), nass);
    // Ferne Hänge haben Unebenheiten, die hier niemand mehr rechnet: Sie glänzen matt
    float fern = smoothstep(40, 400, w.dist);
    float blank = w.s.rough * lerp(lerp(.46, .84, faser), .84, fern);
    w.s.rough = lerp(w.s.rough, min(w.s.rough, max(blank, lerp(.09, .5, fern))), nass * .92);
    w.sparkle *= 1 - nass;
}
/// Rinnsale an Wänden und Felsen, sie folgen dem Relief der Textur
void trickles(inout Work w, VOut v, float nass) {
    float3 n = w.n;
    float steil = smoothstep(.86, .55, abs(n.y));
    float k = nass * steil * view(w.f.air).rain * smoothstep(22, 9, w.dist);
    if (k <= .02) return;
    float3 seite = normalize(cross(n, float3(0, 1, 0)));
    float x = dot(v.place, seite), y = v.place.y;
    x += (w.s.height - .5) * .10 + (vnoise(v.place * 2.3) - .5) * .35;
    float t = w.f.time;
    float bahn = smoothstep(.56, .74, vnoise(float3(x * 7.5, y * .55, 3)));
    float welle = vnoise(float3(x * 24, y * 5.5 + t * 4.2, t * .6)) - .5;
    float f = bahn * (.55 + .45 * smoothstep(-.2, .2, welle));
    w.s.n = normalize(w.s.n + (seite * welle * .55 + float3(0, welle * .3, 0)) * f * k);
    w.s.rough = lerp(w.s.rough, .06, f * k * .9);
    w.s.base *= 1 - .22 * f * k;
}
/// Pfützen sammeln sich in Mulden des Geländes und in den Tiefen der Textur
float puddle(inout Work w, VOut v, float open) {
    AirView a = view(w.f.air);
    if (a.pool <= .01 || w.n.y < .90) return 0;
    float2 s = soil_at(w.f, v.world.xz);
    float mulde = abs(v.world.y - s.x) < .6 ? s.y : .28;
    // Im Gras versickert das meiste
    if ((w.m.flags & M_TERRAIN) != 0) mulde *= lerp(.55, 1, v.color.g);
    float px = foot_of(w.wx, w.wy), fleck = fbm_seen(float3(v.place.xz * .42, 4), 4, px * .42);
    float tief = mulde * .75 + (fleck - .5) * .95 + (.5 - w.s.height) * .30 + smoothstep(.96, 1, w.n.y) * .18;
    float voll = tief - (1.02 - a.pool * .72);
    // Unter einem Dach bleibt der Boden trocken
    float k = smoothstep(0, .07, voll) * smoothstep(.05, .5, open);
    if (k <= .003) return 0;
    float3 trueb = float3(.060, .052, .040);
    w.s.base = lerp(w.s.base, lerp(w.s.base * .55, trueb, smoothstep(.02, .34, voll)), k);
    w.s.rough = lerp(w.s.rough, .035, k);
    w.s.metal *= 1 - k;
    w.s.ao = lerp(w.s.ao, 1, k);
    w.sss *= 1 - k;
    float2 ring = a.rain > .01 ? rain_rings(v.place.xz, w.f.time, saturate(a.rain * 1.3), w.dist) * open * .16 : 0;
    // Wind kräuselt die Fläche
    float2 q = v.place.xz * 7 - a.drift * .35;
    float2 ripple = float2(vnoise_seen(float3(q, 1), px * 7), vnoise_seen(float3(q, 9), px * 7)) - .5;
    ring += ripple * .018 * length(a.wind);
    w.s.n = normalize(lerp(w.s.n, normalize(float3(ring.x, 1, ring.y)), k));
    w.special = 0;
    return k;
}

/// Schnee auf Wiese und Erde. Nach dem ersten Hauch sind nur die Mulden der Textur weiß, dann alles
void snowed_ground(inout Work w, VOut v, float open) {
    AirView a = view(w.f.air);
    float tiefe = a.snow_depth * open * lerp(1, 0, smoothstep(.80, .58, w.n.y));
    if (tiefe <= .0008 || w.m.sparkle > 0) return;
    float weh = fbm_seen(float3(v.place.xz * float2(.35, .9), 2), 4, foot_of(w.wx, w.wy) * .9) - .5;
    float k = saturate(tiefe * 26 + weh * 1.3 * smoothstep(.10, .02, tiefe) - (w.s.height - .4) * .9 - .12);
    float2 tr = trail(w.f, v.world.xz);
    k *= 1 - saturate(tr.x * 14 - tiefe * 40);
    if (k <= .003 || !peeks(w.s.height, k, 3.5)) return;
    float2 p = v.place.xz;
    Layer sl = snow_layer(w.f.snow_base, w.f.snow_norm, w.f.snow_orm, .8);
    Surf q = fetch(sl, p * sl.tile, w.wx.xz * sl.tile, w.wy.xz * sl.tile);
    float2 wd = normalize(a.wind + 1e-3);
    float ph = dot(p, wd) * 17 + fbm3(float3(p * 1.1, 4), 3) * 12;
    q.n.xy += wd * sin(ph + .7 * sin(ph)) * .16 * smoothstep(30, 8, w.dist) * smoothstep(.05, .15, tiefe);
    q.n = normalize(w.n + float3(q.n.x, 0, q.n.y) * .8);
    k = height_blend(w.s.height, q.height, k, 3.5);
    w.s = mix_surf(w.s, q, k);
    w.s.base = lerp(w.s.base, w.s.base * float3(.80, .86, .92), tr.y * k);
    w.sparkle = max(w.sparkle * (1 - k), q.mask * k * .9);
    w.sss = max(w.sss * (1 - k), .55 * k);
    if (k > .5) w.special = 0;
}

/// Laub färbt sich: erst Gelb, dann Rot und Braun, jeder Baum zu seiner Zeit
void autumn_leaves(inout Work w, VOut v) {
    float h = view(w.f.air).autumn;
    if (h <= 0 || (w.i.flags & I_WIND) == 0 || (w.m.flags & M_EVERGREEN) != 0) return;
    float gruen = saturate((w.s.base.g - max(w.s.base.r * .92, w.s.base.b)) / max(w.s.base.g, .01) * 3.5);
    float eigen = frac(w.i.variation * 7.3 + vnoise(v.place * .11) * .6);
    float t = saturate(h * 1.9 - eigen * .8 + (vnoise(v.place * 1.7) - .5) * .3) * gruen;
    float3 ton = lerp(float3(1.45, .98, .16), eigen > .55 ? float3(1.5, .42, .10) : float3(1.15, .66, .24),
        saturate(h * 1.5 - .4 + (eigen - .5) * .5));
    w.s.base = lerp(w.s.base, max(lum(w.s.base), .015) * 1.12 * ton, t);
}

void weathered(inout Work w, VOut v) {
    Scene f = w.f;
    AirView a = view(f.air);
    if ((a.on & AIR_WEATHER) == 0) return;
    autumn_leaves(w, v);
    bool terrain = (w.m.flags & M_TERRAIN) != 0;
    if (a.wet <= .004 && rained(w.i) <= .004 && a.pool <= .01 && !(terrain && a.snow_depth > .0008)) return;
    bool figur = given(w.i.skinned);
    float px = foot_of(w.wx, w.wy), hit = figur ? 0 : a.wet * facing_rain(a, w.n), open = 1;
    // Ob etwas darüber liegt, ändert nur dort etwas, wo Regen hinkommt, Schnee oder eine Pfütze liegen kann
    if (!SPARE_DRY || terrain || hit > 0 || (!figur && a.pool > .01 && w.n.y >= .90)) {
        float3 q = v.place * 3.1, rand;
        rand.x = vnoise_seen(q, px * 3.1) - .5;
        rand.y = vnoise_seen(q + 9, px * 3.1) - .5;
        rand.z = vnoise_seen(q + 21, px * 3.1) - .5;
        open = open_sky(f, v.world + w.n * .04 + rand * .45);
    }
    if (terrain) snowed_ground(w, v, open);
    float nass = figur ? rained(w.i) : hit * open;
    // Auf einer Rennstrecke trocknet zuerst die Spur, die alle fahren
    if ((w.m.flags & M_ROAD) != 0) {
        float dry = driven_dry(f, v.uv);
        nass *= 1 - dry;
        open *= 1 - dry;
    }
    // Fleckig trocknen: Was tief liegt, bleibt länger nass
    if (SPARE_DRY && nass <= 0 && w.s.height >= .5) {
        if (!figur) puddle(w, v, open);
        return;
    }
    float fleck = vnoise_seen(v.place * 1.9, px * 1.9) * .6 + vnoise_seen(v.place * 7, px * 7) * .4;
    nass = saturate(nass * 1.55 - (1 - nass) * (fleck * .8 + (w.s.height - .5) * .5)) * (w.sss > .3 ? .35 : 1);
    if (nass > .01) {
        soak(w, nass);
        if (RICH && (w.m.flags & M_PAINT) != 0)
            drops(w, v, nass);
        else if (w.dist < 22)
            trickles(w, v, nass);
    }
    if (!figur) puddle(w, v, open);
}
