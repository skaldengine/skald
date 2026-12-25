// Feuer: aufgezeichnete Strömung als Volumen, durch das der Blick wandert.
#pragma once
#include "common.slang"
#include "noise.slang"

/// Hitze und Ruß an einer Stelle des Volumens der Engine, zwischen zwei Bildern gemischt
float2 flame(Frame* f, float3 q, float fr) {
    if (any(q <= 0) || any(q >= 1)) return 0;
    uint a = uint(fr) % f->fire_count, b = (a + 1) % f->fire_count;
    return lerp(T3[NonUniformResourceIndex(f->fire_first + a)].SampleLevel(S_LINEAR, q, 0).xy,
        T3[NonUniformResourceIndex(f->fire_first + b)].SampleLevel(S_LINEAR, q, 0).xy, frac(fr));
}
/// Rußflamme: dunkelrot außen, orange, hellgelber Kern
float3 fire_color(float t, float3 tint) {
    float3 c = lerp(float3(1, .10, .008), float3(1, .30, .035), smoothstep(.05, .40, t));
    c = lerp(c, float3(1, .55, .16), smoothstep(.40, .95, t));
    if (any(tint != 1)) c = lerp(tint * c.r, float3(1), smoothstep(.55, 1.1, t) * .6);
    return c * (t * t * 26 + t * 5);
}

/// Die beiden Bilder um den Zeitpunkt fr. Was heiß ist, steigt dazwischen weiter, statt nur zu überblenden
struct FirePair {
    uint a, b;
    float up_a, up_b, k;
};
FirePair fire_pair(Fire v, float fr) {
    FirePair p;
    uint n = uint(fr);
    p.k = frac(fr);
    p.a = v.first + n % v.count;
    p.b = v.first + (n + 1) % v.count;
    p.up_a = -v.rise * p.k;
    p.up_b = v.rise * (1 - p.k);
    return p;
}
float2 fire_read(FirePair p, float3 q) {
    return lerp(T3[NonUniformResourceIndex(p.a)].SampleLevel(S_LINEAR, q + float3(0, p.up_a, 0), 0).xy,
        T3[NonUniformResourceIndex(p.b)].SampleLevel(S_LINEAR, q + float3(0, p.up_b, 0), 0).xy, p.k);
}
/// Dasselbe weicher (kubisch aus acht Proben): In der dünnen Haut der Flamme sähe man sonst die Zellen
float2 fire_smooth(Fire v, FirePair p, float3 q) {
    uint w, h, d;
    T3[NonUniformResourceIndex(v.first)].GetDimensions(w, h, d);
    float3 n = float3(w, h, d), g = q * n - .5, i = floor(g), f = g - i, f2 = f * f;
    float3 w0 = (1 - f) * (1 - f) * (1 - f) / 6, w1 = (4 - 6 * f2 + 3 * f2 * f) / 6, w3 = f2 * f / 6;
    float3 a = w0 + w1, lo = (i - .5 + w1 / a) / n, hi = (i + 1.5 + w3 / (1 - a)) / n;
    float2 s = 0;
    for (uint k = 0; k < 8; k++) {
        bool3 up = (uint3(k, k >> 1, k >> 2) & 1) != 0;
        float3 u = select(up, 1 - a, a);
        s += fire_read(p, select(up, hi, lo)) * (u.x * u.y * u.z);
    }
    return s;
}
/// Feine Fäden, die das steigende Gas auszieht, −0,5 bis 0,5. Zwei Lagen, damit nicht ein Muster durchläuft
float fire_threads(float3 p, float t) {
    float a = vnoise(float3(p.x * 88, (p.y - 1.15 * t) * 20, p.z * 88));
    float b = vnoise(float3(p.z * 190 + 9 * a, (p.y - 1.75 * t) * 46, p.x * 190));
    return .66 * a + .34 * b - .5;
}
/// Leuchten und Schlucken je Meter, wo brennbares Gas (r.x, Wurzel davon) und Hitze (r.y) stehen. y: Höhe in Metern
void fire_gas(Fire v, float2 r, float threads, float y, out float3 glow, out float3 stop) {
    float torn = threads * lerp(1.6, 2.8, smoothstep(.05, .45, y));
    float raw = r.x * r.x, fuel = max(0, raw * (1 + torn)), heat = saturate(r.y * 1.2 * (1 + .25 * torn));
    // Am hellsten ist die dünne Haut, in der Gas auf Luft trifft: von der Seite gesehen hell, von vorn durchsichtig.
    // Innen ist das Gas noch zu fett zum Brennen
    float rim = smoothstep(.035, .085, fuel), rich = smoothstep(.16, .52, fuel), x = (fuel - .115) / .055;
    float skin = exp(-x * x) * smoothstep(.05, .095, raw);
    float soot = (.17 * rim * (1 - .8 * rich) + .95 * skin) * smoothstep(.16, .48, heat);
    float hot = saturate(1.15 * heat * smoothstep(-.05, .30, fuel));
    float3 c = lerp(float3(1.5, .20, .007), float3(3.6, .74, .034), smoothstep(.10, .50, hot));
    c = lerp(c, float3(9.6, 3.7, .55), smoothstep(.45, .95, hot));
    if (any(v.tint != 1)) c = lerp(v.tint, float3(1), smoothstep(.5, 1.1, hot) * .6) * c.r;
    stop = soot * 26 * float3(.50, .80, 1.35);
    glow = c * soot * 26;
}

/// Ein Feuer über die Farbe c legen. o, d: Strahl, tmax: Entfernung der Fläche dahinter, j: Zufall
void fire(Frame* f, uint k, float3 o, float3 d, float tmax, float j, inout float3 c) {
    Fire v = f->fires[k];
    // Schräg im Wind: Der Strahl geht dafür schräg durch das aufrechte Volumen
    o.xz -= v.lean * (o.y - v.foot);
    d.xz -= v.lean * d.y;
    float3 a = (v.lo - o) / d, b = (v.lo + v.size - o) / d;
    float t0 = max(max(min(a.x, b.x), min(a.y, b.y)), max(min(a.z, b.z), 0));
    float t1 = min(min(max(a.x, b.x), max(a.y, b.y)), min(max(a.z, b.z), tmax));
    if (t1 <= t0) return;
    // Weit weg reichen wenige Schritte
    float gone = saturate((t0 / v.scale - 6) / 30);
    int n = int(v.gas != 0 ? lerp(140, 24, gone) : lerp(44, 12, gone));
    float st = v.size.y * (v.gas != 0 ? 1.0 : 1.3) / n;
    float3 em = 0, tr = 1;
    FirePair at = fire_pair(v, frac(f->time * v.pace / v.count + k * .37) * v.count);
    for (float t = t0 + j * st; t < t1 && tr.r > .02; t += st) {
        float3 p = o + d * t, q = (p - v.lo) / v.size;
        // Oben spitz: Dort rückt das Volumen zusammen
        q.xz = (q.xz - .5) / max(1 - v.taper * q.y, .05) + .5;
        if (any(q <= 0) || any(q >= 1)) continue;
        float2 s = fire_read(at, q);
        if (v.gas != 0) {
            if (s.x < .15) continue;
            float2 calm = fire_smooth(v, at, q);
            float3 u = (p - v.lo) / v.scale, glow, stop;
            // Was die weiche Lesart an Kontrast nimmt, kommt zurück
            fire_gas(v, max(calm + .5 * (s - calm), 0), fire_threads(u, f->time), u.y, glow, stop);
            float3 gets = 1 - exp(-stop * st / v.scale);
            em += tr * glow * gets / max(stop, 1e-5) * v.heat;
            tr *= 1 - gets;
            continue;
        }
        if (s.x + s.y < .004) continue;
        // Feine Zungen, die das grobe Volumen nicht auflöst
        float nz = vnoise(p * 34 / v.scale - float3(0, f->time * 9, 0)) * .6
            + vnoise(p * 71 / v.scale - float3(0, f->time * 15, 0)) * .4;
        float g = saturate(s.x * (1.25 * nz + .42) * v.heat - .035);
        em += tr * fire_color(g, v.tint) * st / v.scale * 7.0;
        tr *= exp(-(s.y * .9 + g * .8) * st / v.scale * 3);
    }
    if (v.gas == 0 && all(v.tint == 1)) em *= float3(1, .95, .85);
    c = c * tr + em / max(f->exposure, .01) * .62;
}
