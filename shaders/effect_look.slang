// Aussehen der Teilchen: Rauch vom Bogen, Funken, Brocken, Blätter, Tropfen, Flammen.
#pragma once
#include "composite_fire.slang"
#include "effect_types.slang"
#include "math.slang"
#include "noise.slang"

struct Look {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] float w: W;
    [[vk::location(2)]] nointerpolation float4 color: COLOR;
    [[vk::location(3)]] nointerpolation float4 k: KIND; // Aussehen, Zufall, Anteil des Lebens, Weichheit
    [[vk::location(4)]] nointerpolation float3 sun: SUN;
    [[vk::location(5)]] nointerpolation float3 key_dir: KEY; // Richtung zur Sonne auf dem Viereck, z zum Auge
    [[vk::location(6)]] nointerpolation float3 lamp: LAMP;
    [[vk::location(7)]] nointerpolation float3 lamp_dir: LAMPDIR;
    [[vk::location(8)]] nointerpolation float3 sky: SKY;
    [[vk::location(9)]] nointerpolation float4 fog: FOG;
    [[vk::location(10)]] nointerpolation float size: SIZE;
    [[vk::location(11)]] nointerpolation float back: BACK; // Blick gegen die Sonne
    [[vk::location(12)]] nointerpolation float lit: LIT;
};

/// Weg von hier bis zur Fläche dahinter, in Metern
float room(Look v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    return (z <= 0 ? 1e4 : pc.f->near / z) - v.w;
}
/// Licht aus Richtung d auf dem Ballen: rechts, links, oben / unten, vorn, hinten
float six(float3 a, float3 b, float3 d) {
    float3 w = d * d;
    return (d.x > 0 ? a.x : a.y) * w.x + (d.y > 0 ? a.z : b.x) * w.y + (d.z > 0 ? b.y : b.z) * w.z;
}
float4 smoke(Look v) {
    // Der Ballen ist eine Kugel: Vor einer Fläche verschwindet er nach und nach, nicht an einer Kante
    float front = v.size * .7 * sqrt(saturate(1 - dot(v.uv, v.uv))), gap = room(v) + front;
    if (gap <= 0) discard;
    // Acht Ballen, jeder in acht Stufen der Auflösung
    float row = floor(v.k.y * 8), ph = min(v.k.z * 7.0, 6.999), fr = frac(ph);
    float2 u = clamp(v.uv * .5 + .5, .01, .99);
    float2 dx = ddx(v.uv) / 16, dy = ddy(v.uv) / 16;
    Texture2D<float4> ta = T2[pc.sheet_a], tb = T2[pc.sheet_b];
    // Verzerrt, damit keiner dem anderen gleicht und er im Alter wallt
    float3 g = float3(v.uv * 1.5, v.k.y * 91 + v.k.z * 1.8);
    float2 warp = float2(vnoise(g), vnoise(g + 31)) - .5;
    float fine = vnoise(float3(v.uv * 4.3 + warp * 2, g.z * 1.7)) * .65;
    fine += vnoise(float3(v.uv * 9.1 - warp * 3, g.z * 2.3)) * .35;
    u = clamp(u + warp * lerp(.12, .26, v.k.z), .01, .99);
    float2 at = (u + float2(floor(ph), row)) / 8, to = at + float2(1.0 / 8, 0);
    float4 a = lerp(ta.SampleGrad(S_LINEAR, at, dx, dy), ta.SampleGrad(S_LINEAR, to, dx, dy), fr);
    float4 b = lerp(tb.SampleGrad(S_LINEAR, at, dx, dy), tb.SampleGrad(S_LINEAR, to, dx, dy), fr);
    // Die Deckkraft folgt der Dicke: Dünner Rauch läuft weich aus, nur dichter hat einen Umriss
    float deep = -log(1 - min(a.a, .985));
    deep = max(deep - fine * lerp(.35, .9, v.k.z), 0) * lerp(.75, 1.35, fine);
    // Ein einzelner dünner Ballen hat gar keinen Rand, sonst schweben Scheiben in der Luft. Der Bogen hat immer einen
    float round = sq(saturate(1 - dot(v.uv, v.uv) * 1.15));
    float thick = smoothstep(.12, .7, v.color.a);
    deep = lerp(round * lerp(.8, 5, fine), deep, thick);
    float o = 1 - exp(deep * log(1 - min(saturate(v.color.a), .985)) * .55);
    if (o < .002) discard;
    a.rgb /= max(a.a, .004);
    b.rgb /= max(a.a, .004);
    // Durch dünnen Rauch geht das Licht hindurch, er hat kaum eine dunkle Seite
    float form = lerp(.35, 1, thick) * smoothstep(0, lerp(.6, .01, thick), a.a);
    a.rgb = lerp(float3(.42), a.rgb, form);
    b.rgb = lerp(float3(.42), b.rgb, form);
    o *= smoothstep(0, max(max(v.k.w, .01), front * 1.6), gap);
    // Dicht vor dem Auge ist er kein Ballen mehr, sondern Luft
    o *= smoothstep(.1, .9, v.w / max(v.size, .05));
    // Dünner Rauch vor der Sonne leuchtet auf
    float shine = 1 + 3.2 * pow(v.back, 7) * (1 - o);
    float3 c = v.sun * six(a.rgb, b.rgb, v.key_dir) * .24 * shine;
    c += v.lamp * (six(a.rgb, b.rgb, v.lamp_dir) * .20 + .05);
    c += v.sky * (a.z * .42 + (a.x + a.y + b.y) * .14 + b.x * .10 + .08);
    // Was selbst glüht, ist in den Falten heiß und zum Rand hin dunkler und satter
    float most = max(v.color.r, max(v.color.g, v.color.b));
    float3 own = v.color.rgb;
    if (most > 1 && v.lit < .5) {
        float hot = saturate(a.a * (.15 + fine * 1.4));
        own = most * pow(own / most, lerp(1.7, .8, hot)) * lerp(.10, 1.25, hot * hot);
    }
    c = own * lerp(float3(1), c, saturate(v.lit));
    return float4(c * o, o);
}
/// Kleines festes Stück mit Kanten
float4 chunk(Look v) {
    if (room(v) < 0) discard;
    float s = v.k.y * 61, an = atan2(v.uv.y, v.uv.x);
    float rim = .72 + .16 * sin(an * 3 + s) + .10 * sin(an * 5 + s * 1.7), r = length(v.uv);
    float a = smoothstep(rim, rim - .16, r) * saturate(v.color.a);
    if (a < .01) discard;
    // Drei bis fünf Flächen statt einer Kugel
    float2 g = v.uv * 1.3 + s;
    float3 n = normalize(float3(v.uv + (float2(hash1(floor(g.x + g.y)), hash1(floor(g.x - g.y) + 9)) - .5) * 1.1, .8));
    float3 c = v.sun * saturate(dot(n, v.key_dir)) * .32 + v.lamp * saturate(dot(n, v.lamp_dir) * .8 + .2) * .32
        + v.sky * (.55 + .35 * n.y);
    return float4(v.color.rgb * c * a, a);
}
float4 leaf(Look v) {
    if (room(v) < -.01) discard;
    float x = v.uv.x, y = v.uv.y * .5 + .5;
    float wide = pow(saturate(y), .55) * pow(saturate(1 - y), .75) * 1.25;
    float a = smoothstep(wide, wide - .08, abs(x));
    if (a < .05) discard;
    float vein = smoothstep(.05, .0, abs(x)) + .35 * smoothstep(.25, 0, abs(frac(y * 7 - abs(x) * 1.8) - .5));
    float3 n = normalize(v.key_dir);
    float s = dot(n, pc.f->sun_dir), l = dot(n, v.lamp_dir);
    // Beide Seiten leuchten, durchscheinend etwas wärmer
    float3 c = v.sun * (abs(s) * .17 + .06) + v.lamp * (abs(l) * .17 + .06) + v.sky * .8;
    float3 k = v.color.rgb * lerp(.75, 1.25, v.k.y) * (1 - vein * .25);
    a *= saturate(v.color.a);
    return float4(k * c * a, a);
}
/// Flamme aus der aufgezeichneten Strömung, die auch das `fire` der Dinge zeichnet. Jede ist anders gedreht und
/// an einer anderen Stelle der Aufnahme
float4 recorded(Look v) {
    Frame* f = pc.f;
    float s = v.k.y * 61, y = ((v.uv.y * .5 + .5) - .2) / .8, x = v.uv.x * .66;
    if (y <= 0) discard;
    float gap = saturate(room(v) / max(v.size * .3, .02) + .6);
    float2 r = float2(cos(s), sin(s));
    float fr = frac(f->time * 24 / f->fire_count + v.k.y * 7.3) * f->fire_count, em = 0, soot = 0, st = 1.0 / 12;
    float thin = lerp(.25, 1.15, saturate(v.color.a)), top = 0;
    for (float z = -.5 + blue2(f, uint2(v.pos.xy), f->number & 7).x * st; z < .5; z += st) {
        float2 g = float2(x * r.x - z * r.y, x * r.y + z * r.x);
        float2 m = flame(f, float3(g.x + .5, y, g.y + .5), floor(fr));
        if (m.x + m.y < .004) continue;
        float nz = vnoise(float3(g.x, y * 2 - f->time * 1.7, g.y) * 9 + s);
        float hot = saturate(m.x * (1.2 * nz + .5) * thin - .03);
        em += hot * hot * st;
        top = max(top, hot);
        soot += m.y * st;
    }
    float3 c = v.color.rgb;
    float most = max(c.r, max(c.g, c.b));
    // Was nicht wie Feuer gefärbt ist, brennt in seiner Farbe
    c /= max(most, 1e-3);
    float3 tint = c.r > .99 && c.b < .35 ? float3(1) : c;
    c = fire_color(top, tint) * saturate(em * 5 / max(top * top, .01)) * most / 9;
    float k = gap * smoothstep(.3, 1.2, v.w);
    return float4(c * .62 / max(f->exposure, .01) * k, saturate(em * 1.6 + soot * .6) * k * .6);
}
/// Flamme: Zungen, die nach oben schmaler werden und von oben her aufreißen
float4 flame(Look v) {
    if (pc.f->fire_count > 0) return recorded(v);
    float t = pc.f->time, h = v.uv.y * .5 + .5, s0 = v.k.y * 40;
    float2 u = v.uv;
    u.x += (vnoise(float3(s0, h * 1.8 - t * 2.6, 3)) - .5) * .9 * h;
    float n = fbm3(float3(u.x * 1.9 + s0, h * 1.7 - t * 2.4, t * .7 + s0), 4);
    float form = abs(u.x) * lerp(1.25, 3.2, h) + sq(max(h - .1, 0)) * .85 + smoothstep(.16, 0, h) * .8;
    float heat = saturate(n * 1.55 + .42 - form - (1 - v.color.a) * .7);
    float a = smoothstep(.02, .42, heat) * saturate(room(v) * 4 + .15) * smoothstep(.8, 2.8, v.w);
    float3 c = v.color.rgb * (.10 + 1.25 * heat * heat);
    c = lerp(c, lum(c) * .9 + c * .6, smoothstep(.55, .95, heat) * .6);
    return float4(c * a, a * .25);
}
/// Glut und Funken: heller Kern, weicher Schein
float4 glow(Look v, bool spark) {
    float r = length(v.uv);
    if (r > 1 || room(v) < 0) discard;
    float a = spark ? smoothstep(1, .1, abs(v.uv.x)) * smoothstep(1, .55, abs(v.uv.y)) * lerp(.35, 1, v.uv.y * .5 + .5)
                    : pow(smoothstep(1, .25, r), 1.5);
    float hot = smoothstep(.6, 0, r);
    float3 c = v.color.rgb * lerp(.75, 1.35, hot);
    a *= saturate(v.color.a);
    return float4(c * a, 0);
}
/// Tropfen und Schwebeteilchen: klein, vor der Sonne funkelnd
float4 speck(Look v, bool wet) {
    float r = length(v.uv);
    if (r > 1 || room(v) < 0) discard;
    float a = smoothstep(1, wet ? .3 : .1, r) * saturate(v.color.a);
    float p = pow(v.back, 6);
    float3 c = v.sun * (.12 + (wet ? .30 : .55) * p) + v.lamp * .16 + v.sky * 1.0;
    return float4(v.color.rgb * lerp(float3(1), c, saturate(v.lit)) * a, a);
}
/// Farbe mit Deckkraft malgenommen, a = 0 leuchtet nur
float4 seen_as(Look v) {
    switch (uint(v.k.x + .5)) {
    case L_SMOKE: return smoke(v);
    case L_GLOW: return glow(v, false);
    case L_CHUNK: return chunk(v);
    case L_SPARK: return glow(v, true);
    case L_FLAME: return flame(v);
    case L_DROP: return speck(v, true);
    case L_LEAF: return leaf(v);
    default: return speck(v, false);
    }
}
