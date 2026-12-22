// Strömung bewegen: Mitwandern, Antrieb durch das Gefälle, Reibung am Grund, Wirbel und Aufschlag der Wasserfälle.
#pragma once
#include "noise.slang"
#include "river_types.slang"

/// Catmull-Rom: Wirbel überleben das Mitwandern länger als mit einfachem Mitteln
float4 cubic(uint t, float2 q) {
    float2 p = q + .5;
    float2 c = floor(p - .5) + .5;
    float2 f = p - c;
    float2 w0 = f * (-.5 + f * (1 - .5 * f));
    float2 w1 = 1 + f * f * (-2.5 + 1.5 * f);
    float2 w2 = f * (.5 + f * (2 - 1.5 * f));
    float2 w3 = f * f * (-.5 + .5 * f);
    float2 w = w1 + w2;
    float2 o = w2 / w;
    float2 a = (c - 1) / R, b = (c + o) / R, d = (c + 2) / R;
#define S(u, v) T2[t].SampleLevel(S_LINEAR, float2(u, v), 0)
    float4 r = S(b.x, a.y) * w.x * w0.y + S(a.x, b.y) * w0.x * w.y + S(b.x, b.y) * w.x * w.y + S(d.x, b.y) * w3.x * w.y
        + S(b.x, d.y) * w.x * w3.y;
#undef S
    return r / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y);
}

/// Drehung der Strömung in einer Zelle
float curl(int2 k) {
    return (LOADT(pc.b, k + int2(1, 0)).y - LOADT(pc.b, k - int2(1, 0)).y - LOADT(pc.b, k + int2(0, 1)).x
               + LOADT(pc.b, k - int2(0, 1)).x)
        * .5 / pc.cell;
}

/// Wirbel, die das Raster verschluckt, zurückgeben
float2 swirl(int2 c) {
    float w = curl(c);
    float2 gr = float2(
        abs(curl(c + int2(1, 0))) - abs(curl(c - int2(1, 0))), abs(curl(c + int2(0, 1))) - abs(curl(c - int2(0, 1))));
    gr /= length(gr) + 1e-3;
    return float2(gr.y, -gr.x) * w * .35 * pc.cell * pc.dt * 8;
}

/// Aufschlag eines Wasserfalls: drückt das Becken nach allen Seiten weg
void splash(uint k, float2 at, inout float2 v, inout float foam) {
    Fall a = pc.falls[k];
    float2 r = at - a.base.xz - a.dir * .6;
    float2 e = float2(dot(r, float2(-a.dir.y, a.dir.x)) / (a.width * .5 + .8), dot(r, a.dir) / 1.5);
    float h = exp(-dot(e, e) * 1.4);
    float puls = vnoise(float3(r * 1.3, pc.f->time * 2.3 + float(k) * 9));
    float2 weg = normalize(r + a.dir * 1.2 + 1e-3) * a.speed * .30 * (.4 + 1.2 * puls);
    v += (weg - v) * saturate(h * pc.dt * 6);
    foam += h * pc.dt * 9 * puls;
}

/// a: Untergrund, b: Strömung alt, c: Druck alt, d: neu
[shader("compute")] [numthreads(8, 8, 1)]
void advect(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    float2 sh = round(pc.shift);
    float4 g = LOADT(pc.a, p);
    float2 ziel = g.yz;
    float dt = pc.dt;
    if (g.x <= 0) {
        RW[pc.d][p] = 0;
        return;
    }
    float2 o = float2(p) + sh;
    if (pc.fresh != 0 || any(o < 2) || any(o > R - 3)) {
        RW[pc.d][p] = float4(ziel, 0, 0);
        return;
    }
    float2 v0 = lin(pc.b, o).xy;
    float2 q = o - v0 * dt / pc.cell;
    q = o - lin(pc.b, (o + q) * .5).xy * dt / pc.cell;
    float2 v = cubic(pc.b, q).xy;
    float4 l = lin(pc.b, q);
    float foam = max(l.z, 0);
    v += swirl(int2(o));
    v += (ziel - v) * (1 - exp(-dt / 2.4));
    v *= 1 - saturate(dt * .10 / (g.x + .03));
    foam *= exp(-dt * .6);
    for (uint k = 0; k < pc.falls_n; k++) splash(k, at_cell(float2(p)), v, foam);
    float2 rand = min(o, R - 1 - o);
    v = lerp(v, ziel, saturate(1 - min(rand.x, rand.y) / 14));
    v = clamp(v, -6, 6);
    RW[pc.d][p] = float4(select(isfinite(v), v, ziel), min(foam, 2), l.w);
}
