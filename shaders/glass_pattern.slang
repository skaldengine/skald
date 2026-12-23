// Muster von Schleiern, Schmutz auf Glas und Rissen darin.
#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

/// Waben: Abstand zur Kante, 0 = auf der Kante
float hexagons(float2 p) {
    static const float2 s = float2(1, 1.7320508);
    float2 a = frac(p / s) - .5, b = frac((p - s * .5) / s) - .5;
    a *= s;
    b *= s;
    float2 g = dot(a, a) < dot(b, b) ? abs(a) : abs(b);
    return .5 - max(dot(g, s * .5), g.x);
}
/// Schleier. a: Deckkraft, x: Muster für Verzerrung, y: Helligkeit des Leuchtens. c: Kosinus zum Blick
struct Veil {
    float a, x, y;
};
Veil veil(Frame* f, Glass g, float3 lp, float2 uv, float3 n, float c, float seed) {
    Veil v;
    float3 p = (lp - g.flow * f->time) / g.scale + seed * 17;
    float w = vnoise(p * 1.7) - .5;
    v.x = fbm3(p + w, 4) / .94;
    v.y = 1;
    float body = g.opacity + g.rim * pow(saturate(1 - c), g.rim_power);
    if (g.pattern == 1) {
        // Waben auf der Hauptebene, einzelne Felder flackern
        float3 q = lp / g.scale, a = abs(n);
        float2 u = a.y > a.x && a.y > a.z ? q.xz : a.x > a.z ? q.zy : q.xy;
        float k = smoothstep(.10, .0, hexagons(u * 4));
        v.y = .25 + 2.2 * k + 1.2 * sq(v.x);
        body *= .35 + .9 * k + .4 * v.x;
    } else if (g.pattern == 2) {
        float k = .5 + .5 * sin((lp.y - g.flow.y * f->time) / g.scale * 6.2832 + w * 2);
        v.y = .4 + 1.6 * k * k;
        body *= .35 + .65 * k;
    }
    v.a = saturate(body * lerp(1, smoothstep(g.ragged * .62, g.ragged * .62 + .30, v.x) * 1.15, saturate(g.ragged)));
    // Zum Rand der Textur hin auslaufen, sonst sieht man das Blatt, auf dem der Rauch liegt
    if (g.thick > 0) v.a *= smoothstep(0, g.thick, 1 - length(uv * 2 - 1) + (v.x - .47) * min(g.thick, .5));
    return v;
}

/// Schmutz auf Glas: x Staub, der Licht streut, y Schlieren und Fingerabdrücke, die es trüben.
/// Was feiner ist als ein Bildpunkt (px in Metern), wird sein Mittel
float2 grime(Glass g, float3 lp, float3 n, float px) {
    if (g.dirt <= 0) return 0;
    float big = fbm3(lp * 5.3 + 3.7, 3) / .88, fine = .5;
    if (px < .005)
        fine = lerp(.5, vnoise(lp * 190), smoothstep(.0024, .001, px)) * .5
            + lerp(.5, vnoise(lp * 83), smoothstep(.005, .0022, px)) * .5;
    float dust = smoothstep(.95 - g.dirt * .75, 1.15 - g.dirt * .35, big * .62 + fine * .42 + saturate(n.y) * .30);
    // Abdruck: Oval mit Rillen, je Feld von 6 cm höchstens einer
    float3 q = lp / .06, c = floor(q);
    float r = hash31(c + 5.3);
    float mark = 0;
    if (r < g.dirt * .55 && px < .004) {
        float3 m = float3(hash31(c + 1.1), hash31(c + 2.2), hash31(c + 3.3)) * .5 + .25, e = (q - c - m) * .06;
        float l = length(e * float3(1, .75, 1));
        float ridge = .55 + .45 * sin(length(e + float3(.002, .003, 0)) * 7400 + vnoise(lp * 260) * 5);
        mark = smoothstep(.0085, .0055, l) * ridge * (.5 + r);
    }
    float smear = smoothstep(.45, .8, fbm3(lp * float3(9, 2.2, 9) + 11, 3) / .88) * .5;
    return float2(dust * saturate(g.dirt * 1.4), saturate(mark + smear * g.dirt));
}
/// Dreck des Dings (`dirt`), wie in material_dirt.slang: Spritzer von unten, Staub auf dem, was nach oben zeigt.
/// Dünner Dreck lässt auf Glas noch hindurchsehen. a: wie viel er deckt
float4 mud(Instance* i, float3 p, float3 lp, float3 n, float px) {
    float4 d = unpack_u8(i->dirt);
    float3 q = lp * i->scale;
    float high = p.y - (i->skinned != nullptr ? i->origin.y : i->m1.w);
    float cloud = vnoise(q * float3(1.9, 1.4, 1.9) + 5), blob = vnoise(q * 14 + 3);
    float grit = lerp(.5, vnoise(q * 95), smoothstep(.01, .003, px));
    float where = max(saturate(1.2 - high / (.25 + 1.1 * d.a)) * .8, smoothstep(.35, .95, n.y) * .40 + .12);
    float film = saturate(d.a * 1.3) * (.22 + .55 * where) * (.55 + .5 * cloud + .4 * blob);
    float uneven = cloud * .45 + blob * .33 + grit * .22;
    float crust = smoothstep(-.05, .40, where * (.35 + 1.15 * d.a) + d.a * .25 - uneven * 1.15) * saturate(d.a * 5);
    float k = saturate(max(film * (.8 + .4 * grit), crust));
    return float4(d.rgb * d.rgb * (.72 + .55 * grit), k * lerp(.35, .96, smoothstep(.45, .95, k)));
}
/// Kratzer: feine Rillen in mehreren Richtungen. Liefert, wie weit sie die Normale kippen
float3 scratch(Glass g, float3 lp) {
    if (g.scratches <= 0) return 0;
    float3 s = 0;
    [unroll] for (int k = 0; k < 3; k++) {
        float a = k * 1.9 + 1.2 * floor(vnoise(lp * 7 + k * 9) * 4);
        float3 t = float3(cos(a), sin(a), sin(a * 1.7)), b = float3(-sin(a), cos(a), cos(a * 1.7));
        float line = smoothstep(.80, .93, vnoise(float3(dot(lp, b) * 900, dot(lp, t) * 14, k * 5.5)));
        s += b * line * smoothstep(.45, .7, vnoise(lp * 22 + k * 3));
    }
    return s * g.scratches * .35;
}
