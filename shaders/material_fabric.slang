// Stoff mit `fabric`: Fäden aus der Nähe, lange Falten, die der Schwere folgen, und zum Schluss die Kanäle für das
// Licht. Beleuchtet wird er in composite_fabric.slang. Rechnet nur im größeren Durchgang, siehe RICH.
#pragma once
#include "fabric_types.slang"
#include "material_layers.slang"
#include "math.slang"
#include "noise.slang"

/// Steigung im Modell (Höhe je Meter) als Richtung in der Welt, längs der Fläche
float3 world_slope(Work w, VOut v, float3 g) {
    float3 n = normalize(v.rest);
    g -= n * dot(g, n);
    if (w.i->skinned == nullptr)
        return float3(dot(w.i->m0.xyz, g), dot(w.i->m1.xyz, g), dot(w.i->m2.xyz, g)) / max(w.i->scale, 1e-4);
    float3 t = normalize(v.rest_t - n * dot(n, v.rest_t));
    return w.t * dot(g, t) + w.b * dot(g, cross(n, t) * v.tangent.w);
}

/// Strickmaschen: je Spalte ein V aus zwei Strängen. xy: wohin sich der Faden neigt, z: Höhe 0 bis 1
float3 stitches(float2 q) {
    float x = frac(q.x) - .5, side = x < 0 ? -1 : 1;
    float across = (abs(x) - .25) * 4, along = frac(q.y + abs(x) * 1.6) * 2 - 1;
    return float3(across * side, along * .7, (1 - across * across) * (1 - .6 * along * along));
}
/// Gewebe: Kette längs y, Schuss längs x. q in Fäden, `one`: Zufall je Faden
float3 threads(float2 q, uint kind, out float one) {
    float2 i = floor(q), f = q - i - .5;
    one = hash31(float3(i.x, i.y, 3));
    if (kind == 4) return stitches(q);
    // Über wie viele Fäden sich das Muster wiederholt, über wie viele die Kette läuft, und der Versatz je Reihe
    float3 r = kind == 1 ? float3(2, 1, 1) : kind == 2 ? float3(4, 2, 1) : float3(5, 4, 2);
    float k = i.x + i.y * r.z, m = k - r.x * floor(k / r.x);
    bool up = m < r.y - .5;
    one = up ? hash31(float3(i.x, 1, 7)) : hash31(float3(i.y, 2, 9));
    float across = up ? f.x : f.y, along = up ? f.y : f.x;
    // Das wievielte Feld ist es, seit der Faden auftauchte? Im Atlas springt die Kette je Reihe um zwei
    float step = !up ? m - r.y : kind == 3 ? fmod(3 * m + 2, 5) : m;
    // -1 bis 1 über das ganze Stück, das oben liegt: An beiden Enden taucht der Faden ab
    float dive = (step + .5 + along) * 2 / (up ? r.y : r.x - r.y) - 1;
    dive *= abs(dive);
    float2 tilt = float2(across * 1.8, dive * .9);
    return float3(up ? tilt : tilt.yx, sqrt(saturate(1 - 3.4 * across * across)) * (1 - .4 * dive * dive));
}
/// Was von den Fäden bleibt, wenn sie kleiner sind als ein Bildpunkt: Garn ist ungleich, einzelne Stücke sind heller
/// und stehen schräger. size: Dicke eines Strangs in Fäden. xy: Neigung, z: Helligkeit, alles um 0
float3 yarn(float2 q, uint kind, float size) {
    q /= size;
    // Flor und Filz haben keine Richtung
    if (kind == 0) return float3(0, 0, (vnoise(float3(q * .8, size * 3.7)) - .5) * 1.7);
    float2 i = floor(q);
    float a = hash31(float3(i.x, floor(q.y / 6 + hash31(float3(i.x, size, 1)) * 6), size));
    float b = hash31(float3(floor(q.x / 6 + hash31(float3(i.y, size, 2)) * 6), i.y, size + 40));
    // Atlas liegt fast glatt. Hellere und dunklere Stränge machten aus Seide ein Brett, ihr Glanz kommt vom Licht
    if (kind == 3) return float3((a - .5) * .5, 0, (a - .5) * .16);
    return float3(a - .5, b - .5, a + b - 1);
}
/// Körnung des Gewebes aus jeder Entfernung: Ihre Stränge sind zwei bis vier Bildpunkte breit. Schmalere liefen mit
/// dem Raster des Bilds zu Wellen zusammen
float3 grain(float2 q, Fabric c, float foot) {
    float level = log2(max(foot * 3.6, 1)), l = floor(level), size = exp2(l);
    float3 g = lerp(yarn(q, c.weave, size), yarn(q, c.weave, size * 2), level - l);
    float seen = c.weave == 3 ? smoothstep(.008, .002, size * c.thread) : smoothstep(.045, .012, size * c.thread);
    return g * exp2(-.2 * level) * seen * (.35 + .65 * c.soft);
}
/// Nah einzelne Fäden, weiter weg ihre Körnung
void weave(inout Work w, VOut v, Fabric c) {
    float s = w.i->scale, foot = max(length(w.lx), length(w.ly)) * s / c.thread;
    float near = c.weave == 0 ? 0 : smoothstep(.42, .16, foot);
    // Eine Textur zeigt nah selbst, woraus sie ist
    float far = (w.m.flags & M_PLAIN) != 0 ? 1 - near : (1 - near) * smoothstep(.25, .9, foot) * .6;
    // Eine der drei Achsen. Am Übergang würfelt jeder Bildpunkt, das Glätten über die Zeit mischt
    float3 a = abs(normalize(v.rest)), p = v.local * s / c.thread;
    a *= a;
    a *= a;
    a /= a.x + a.y + a.z;
    int axis = DITHER < a.x ? 0 : DITHER < a.x + a.y ? 1 : 2;
    float2 q = axis == 0 ? p.zy : axis == 1 ? p.xz : p.xy, tilt = 0;
    if (near > .01) {
        float one;
        float3 o = threads(q, c.weave, one);
        tilt = o.xy * near * .6;
        w.s.base *= lerp(1, (.62 + .52 * o.z) * (.90 + .20 * one), near);
        w.s.ao *= lerp(1, .55 + .45 * o.z, near);
    }
    if (far > .01) {
        float3 o = grain(q, c, foot) * far;
        tilt += o.xy * .40;
        w.s.base *= max(1 + .36 * o.z, .3);
        w.s.ao *= 1 + .30 * min(o.z, 0);
    }
    float3 g = axis == 0 ? float3(0, tilt.y, tilt.x) : axis == 1 ? float3(tilt.x, 0, tilt.y) : float3(tilt, 0);
    w.s.n = normalize(w.s.n + world_slope(w, v, g));
}

/// Höhe der langen Falten: runde Rücken, scharfe Täler. Sie laufen fast gerade hinab, nur hier und da etwas schräg
float hang(float3 p) {
    p.xz += (vnoise(p * float3(1.7, 1.1, 1.7) + 3) - .5) * .10;
    return abs(vnoise(p * float3(9, .32, 9)) - .5) * 1.5 + abs(vnoise(p * float3(21, .7, 21) + 7) - .5) * .45;
}
void drape(inout Work w, VOut v, Fabric c) {
    float s = w.i->scale, foot = max(length(w.lx), length(w.ly)) * s;
    // Auf Schultern und Tischen liegt er glatt
    float k = c.drape * smoothstep(.04, .014, foot) * smoothstep(.80, .40, abs(normalize(v.rest).y));
    if (k <= .01) return;
    float3 p = v.local * s;
    float e = .012, h = hang(p);
    float3 g = float3(hang(p + float3(e, 0, 0)), hang(p + float3(0, e, 0)), hang(p + float3(0, 0, e))) - h;
    w.s.n = normalize(w.s.n - world_slope(w, v, g) * (k * .024 / e));
    // Falten sind Form, keine Farbe: Nur die Täler liegen im Dunkeln
    w.s.ao *= lerp(1, saturate(.45 + h * 2.4), k * .8);
}
/// Gleich nach der Grundlage, unter allen weiteren Lagen
void fabric_base(inout Work w, VOut v) {
    Fabric c = fabric_of(w.m.paint);
    if ((w.m.flags & M_PLAIN) != 0) w.s.rough = lerp(.34, 1, c.soft);
    weave(w, v, c);
    if (c.drape > 0) drape(w, v, c);
}
/// Wohin die langen Fäden des Atlas laufen, als Zahl für thread_dir(): am Modell hinab, auf dem Tisch längs z
float satin_way(Work w, VOut v) {
    float3 a = abs(normalize(v.rest));
    a *= a;
    a *= a;
    float3 t = world_slope(w, v, DITHER < a.y / (a.x + a.y + a.z) ? float3(0, 0, 1) : float3(0, 1, 0)), x, y;
    thread_frame(w.s.n, x, y);
    // Hin und zurück ist dieselbe Richtung: ein halber Kreis genügt
    float way = atan2(dot(t, y), dot(t, x)) / PI;
    return (1 + 253 * frac(way + 1)) / 255;
}
/// Zum Schluss: Die Emission trägt den Flaum, die Kennung, wie weich er ist, die Streuung den Lauf der Fäden, NEUTRAL
/// oder 0. Alles drei liest composite_fabric.slang
void fabric_done(inout Work w, VOut v) {
    // Was etwas anderes verdeckt, nass ist oder leuchtet, ist kein trockener Stoff mehr
    if ((w.m.flags & M_FABRIC) == 0 || w.special != 1 || any(w.emissive > .001)) return;
    if (w.snowed > .5) {
        w.special = 0;
        return;
    }
    Fabric c = fabric_of(w.m.paint);
    float3 sheen = c.sheen.x < 0 ? lerp(w.s.base, float3(1), .22) : c.sheen;
    // Nasser Flaum liegt an
    w.emissive = sheen * c.fuzz * smoothstep(.15, .40, w.s.rough);
    w.special = lerp(K_FABRIC, K_FABRIC_SOFT, c.soft) * 4;
    w.sss = c.weave == 3 ? satin_way(w, v) : c.neutral ? NEUTRAL : 0;
}
