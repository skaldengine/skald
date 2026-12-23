// Regen auf Glas: Tropfen, die hängen bleiben, und solche, die ruckweise ablaufen und eine Spur hinterlassen. Bei
// schneller Fahrt treibt sie der Wind nach hinten statt nach unten.
#pragma once
#include "math.slang"
#include "noise.slang"
#include "roof.slang"

/// Neigung einer Kuppel. d: Abstand zur Mitte in Radien. z: wie viel Tropfen dort ist
float3 bead(float2 d) {
    float r = dot(d, d);
    return r >= 1 ? 0 : float3(d * (.35 + .65 * r), smoothstep(1, .75, r));
}
/// Hängende Tropfen im Raster g Meter. t: Zeit, in der sie wachsen und verschwinden
float3 hanging(float2 q, float g, float amount, float t) {
    float2 c = floor(q / g);
    float h = hash31(float3(c, g * 971)), k = hash31(float3(c.yx, 7.7)), a = frac(t * .05 + k);
    if (h > amount) return 0;
    float2 m = float2(hash31(float3(c, 3.1)), hash31(float3(c, 5.9))) * .5 + .25;
    float r = g * (.10 + .20 * k * k) * smoothstep(0, .04, a) * smoothstep(1, .8, a);
    float2 d = (q - (c + m) * g) / max(r, 1e-5);
    d.x *= 1.1 + .3 * sin(d.y * 2 + h * 40); // keiner ist rund
    return bead(d);
}
/// Ablaufende Tropfen in Bahnen von b Metern. q.y zeigt dorthin, wohin sie laufen. v: Geschwindigkeit
float3 running(float2 q, float b, float amount, float t, float v) {
    float x = floor(q.x / b), h = hash1(x * 1.37 + b * 91), len = b * (6 + 5 * h);
    q.y -= t * v * (.35 + h) + h * 7;
    float y = floor(q.y / len), k = hash31(float3(x, y, 2.3));
    if (k > amount) return 0;
    // Ruckweise: Er hängt, sammelt Wasser und rutscht weiter
    float s = frac(t * (.12 + .2 * k) + k * 9);
    float at = len * (.62 + .30 * (smoothstep(0, .75, s) - smoothstep(.75, 1, s)));
    float2 p = float2(q.x - (x + .5) * b, q.y - y * len);
    float weg = (vnoise(float3(p.y * 60 + h * 90, x, 1)) - .5) * b * .55 + (k - .5) * b * .3;
    p.x -= weg;
    float r = b * (.11 + .09 * k);
    float3 o = bead(float2(p.x, (p.y - at) * (p.y < at ? .6 : 1.05)) / r);
    // Die Spur dahinter: ein nasser Streifen, der in Perlen zerfällt
    float back = (at - p.y) / len;
    if (o.z <= 0 && back > 0) {
        float w = r * lerp(.62, .15, saturate(back * 1.8)), e = p.x / w;
        float n = vnoise(float3(p.y * 420, x * 3, k * 50));
        float dry = smoothstep(back * 1.5 - .12, back * 1.5 + .05, n);
        if (abs(e) < 1) o = float3(e * .55, 0, 1) * dry * smoothstep(1, .7, abs(e));
    }
    return o;
}
/// Wie viel vom Regen dort liegt, wo Wischer gehen: 0 gleich hinter dem Blatt. Gegenstück: view/decal.rs, Wipe
float wiped(Frame* f, Instance* i, float3 lp) {
    float left = 1;
    uint n = i->flags >> 16 & 31;
    for (uint k = 0; k < n; k++) {
        Decal d = i->decals[k];
        if (d.material != WIPER || d.tint.y == 0) continue;
        float2 q = xform(d.m0, d.m1, d.m2, lp).xy;
        float r = length(q), w = atan2(q.y, q.x), lo = d.uv.z, hi = d.uv.w;
        // Der Rand des Felds bleibt nass
        float on = smoothstep(0, .006, min(min(r - d.uv.x, d.uv.y - r), min(w - lo, hi - w) * r + .004));
        if (on <= 0) continue;
        float a = d.tint.x, t = d.tint.y > 0 ? (w <= a ? a - w : a + w - 2 * lo + abs(d.tint.y) * d.alpha)
                                             : (w >= a ? w - a : 2 * hi - a - w + abs(d.tint.y) * d.alpha);
        t = t / abs(d.tint.y) + d.tint.z;
        left = min(left, lerp(1, smoothstep(.05, 5, t), on));
    }
    return left;
}
/// Wie Regen die Normale kippt (xyz) und wie viel der Fläche nass ist (w). p, lp: Ort in der Welt und im Modell,
/// n: nach außen, old: Ort im letzten Bild, px: Größe eines Bildpunkts dort in Metern. Runde Körper bekommen das
/// Muster von sechs Seiten aufgedrückt
float4 rain_on(Frame* f, Instance* i, float3 p, float3 lp, float3 n, float3 old, bool round_, float px) {
    Air* a = f->air;
    float wet = frac(i->wet.x);
    if ((a->on & AIR_WEATHER) != 0 && a->wet > .004) {
        float facing = smoothstep(-.35, .10, n.y - dot(n.xz, a->rain_dir.xz) * 1.4);
        wet = max(wet, a->wet * facing * open_sky(f, p + n * .06));
    }
    if (wet > .01 && (i->flags >> 16 & 31) != 0) wet *= wiped(f, i, lp);
    if (wet <= .01) return 0;
    // Zu fern für einzelne Tropfen: nur trüber
    float close = smoothstep(.0042, .0012, px);
    if (close <= 0) return float4(0, 0, 0, wet);
    if (round_) {
        // Spalten der Matrix sind die Achsen des Dings
        float3 ax = float3(i->m0.x, i->m1.x, i->m2.x), ay = float3(i->m0.y, i->m1.y, i->m2.y);
        float3 az = float3(i->m0.z, i->m1.z, i->m2.z), k = float3(dot(n, ax), dot(n, ay), dot(n, az)), l = abs(k);
        n = normalize(l.x > l.y && l.x > l.z ? ax * sign(k.x) : l.y > l.z ? ay * sign(k.y) : az * sign(k.z));
    }
    float3 way = (p - old) / max(f->dt, 1e-3), down = float3(0, -1, 0);
    float speed = length(way);
    if (speed > 80 || speed < .5) way = 0;
    way -= n * dot(way, n);
    float fast = smoothstep(4, 14, length(way));
    down = lerp(down, -way / max(length(way), 1e-3), fast);
    down -= n * dot(down, n);
    // Liegende Scheiben: Dort läuft nichts, aber irgendwohin muss das Raster zeigen
    float steep = length(down);
    if (steep < .05) down = float3(1, 0, 0) - n * n.x;
    float3 y = normalize(down), x = cross(n, y);
    float3 at = p - float3(i->m0.w, i->m1.w, i->m2.w);
    float2 q = float2(dot(at, x), dot(at, y));
    float t = f->time, go = saturate(steep * 1.6) * smoothstep(.15, .5, wet);
    float3 o = running(q, .034, wet * .75 * go, t, .05 + fast * .5);
    if (o.z <= 0) o = running(q + .37, .017, wet * .55 * go, t, .03 + fast * .4);
    if (o.z <= 0) o = hanging(q + 1.7, .019, wet * .6, t * .8);
    if (o.z <= 0) o = hanging(q, .010, wet * .8, t);
    if (o.z <= 0) o = hanging(q + 3.1, .0048, wet * .6, t * 1.3) * smoothstep(.0016, .0006, px);
    return float4((x * o.x + y * o.y) * close * .9, max(o.z * close, wet * (1 - close)));
}
