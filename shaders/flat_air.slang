// `[[air]]`: Nebel, Regen, Schnee, Staub, Sporen und Laub über das ganze Bild, ohne ein einziges Teilchen.
#include "flat_types.slang"

struct Air {
    float3 color;
    float amount;
    /// Bildmitte in der Welt, Wind in m/s
    float2 at, wind;
    /// Nur zwischen diesen Höhen
    float low, high;
    float size, lit;
    uint kind, sheets;
};
struct Push {
    Flat* f;
    Air* air;
};
[[vk::push_constant]] Push pc;

struct V { float4 pos: SV_Position; };
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    float2 q = float2(vi == 1 || vi == 4 || vi == 5 ? 1 : -1, vi == 2 || vi == 3 || vi == 5 ? 1 : -1);
    // Nur der Streifen, in dem etwas sein kann
    if (pc.air->high > pc.air->low)
        q.y = clamp(((q.y > 0 ? pc.air->high : pc.air->low) - pc.air->at.y) / pc.f->half_size.y, -1, 1);
    V o;
    o.pos = float4(q * float2(1, -1), 0, 1);
    return o;
}

float fog(float2 p, float t) {
    float2 q = p * float2(.22, .5), w = pc.air->wind * t * float2(.22, .5);
    float a = value2(q - w) * .55 + value2(q * 2.1 - w * 1.4 + 7) * .28 + value2(q * 4.3 - w * 2 + 3) * .17;
    float b = value2(q * .6 - w * .5 + 31);
    return smoothstep(.32, .85, a * .7 + b * .5);
}
/// Mehrere Lagen: Die hinteren ziehen langsamer am Bild vorbei als das Spiel, die vorderen schneller und größer
float fogs(float2 p, float t) {
    uint n = max(pc.air->sheets, 1);
    float clear = 1;
    for (uint i = 0; i < n; i++) {
        float k = n > 1 ? float(i) / (n - 1) - .5 : 0, s = pc.air->size * (1 + k * .6);
        float2 q = p + pc.air->at * k * .5 + i * float2(37.3, 11.9);
        clear *= 1 - fog(q / s, t / s * (1 + k * .5)) * pc.air->amount / sqrt(float(n));
    }
    return 1 - clear;
}
/// Zufall je Fach und Lage
float4 dice(float2 c, float k) {
    return float4(hash12(c + k * 17.1), hash12(c + 40.7 + k), hash12(c + 91.3 - k), hash12(c * 1.7 + 13.9 + k));
}
float rain(float2 p, float t) {
    float o = 0;
    for (int i = 0; i < 3; i++) {
        float k = 1 + i * .55, fast = 19 / k;
        float2 q = p;
        q.x -= pc.air->wind.x / fast * p.y;
        q.y += t * fast;
        float2 cell = float2(.34, 3.2) / k * lerp(1, pc.air->size, .5), c = floor(q / cell), r = q - c * cell;
        // Jede Spalte in ihrem eigenen Takt
        float s = hash12(float2(c.x, i * 9.7)) * cell.y;
        c.y = floor((q.y + s) / cell.y);
        r.y = q.y + s - c.y * cell.y;
        float4 d = dice(c, i);
        if (d.x > pc.air->amount) continue;
        float wide = max(.012 * pc.air->size, .5 / pc.f->texels), len = (.35 + .5 * d.z) / k * pc.air->size;
        float x = abs(r.x - (.15 + .7 * d.y) * cell.x), y = r.y - d.w * (cell.y - len);
        float a = pc.f->pixel ? step(x, wide) : smoothstep(wide * 2, wide * .5, x);
        o = max(o, a * step(0, y) * step(y, len) * smoothstep(0, len, y) * (.75 / k));
    }
    return o;
}
/// Runde Punkte in Fächern, die mit dem Wind ziehen. `cell`: Größe eines Fachs, `r`: Größe eines Punkts
float dots(float2 p, float t, float cell, float r, float fall, float swing, float k) {
    float2 off = float2(0, fall * t) - pc.air->wind * t * (1 + k * .15), q = (p + off) / cell, c = floor(q);
    float4 d = dice(c, k);
    if (d.x > pc.air->amount) return 0;
    float s = r * (.45 + d.w * d.w);
    // So weit darf sich der Punkt aus der Mitte entfernen, ohne am Rand des Fachs abgeschnitten zu werden
    float2 m = .5 + (d.yz - .5) * max(1 - 2 * swing - 3.4 * s / cell, 0);
    float ph = d.w * 6.3 + t * (.6 + d.y);
    m += float2(sin(ph), cos(ph * .73)) * swing;
    float2 at = (c + m) * cell - off;
    if (pc.f->pixel) {
        at = (floor(at * pc.f->texels) + .5) / pc.f->texels;
        return length(p - at) < max(s, .6 / pc.f->texels) ? 1 : 0;
    }
    // Kleiner als ein Bildpunkt flackerte es beim Ziehen: Dann bleibt es so groß und wird dafür schwächer
    float dist = length(p - at), w = max(s, .7 / pc.f->texels);
    return smoothstep(w * 1.6, w * .4, dist) * sq(s / w);
}
float leaf(float2 p, float t, float k) {
    float cell = 1.9 * pc.air->size;
    float2 q = (p - pc.air->wind * t * (1 + k * .2) + float2(0, 1.1 * t)) / cell, c = floor(q), f = q - c;
    float4 d = dice(c, k);
    if (d.x > pc.air->amount * .6) return 0;
    float ph = d.w * 6.3 + t * (1.4 + d.y);
    float2 r = (f - .5 - float2(sin(ph) * .22, cos(ph * 2) * .05) - (d.yz - .5) * .3) * cell;
    float a = sin(ph) * 1.1 + d.y * 6;
    r = float2(r.x * cos(a) - r.y * sin(a), r.x * sin(a) + r.y * cos(a));
    float2 axes = float2(.13, .035 + .05 * abs(cos(ph * 1.3))) * pc.air->size;
    float e = 1 - length(r / axes);
    float cover = pc.f->pixel ? (e > 0 ? 1 : 0) : saturate(e * min(axes.x, axes.y) * pc.f->texels + .5);
    return cover * (.65 + .35 * d.z);
}

[shader("fragment")]
float4 fs(V v): SV_Target {
    Air* a = pc.air;
    float2 uv = v.pos.xy / pc.f->size, p = flat_pos(pc.f, uv) + a->at;
    float t = pc.f->time;
    if (pc.f->pixel) p = (floor(p * pc.f->texels) + .5) / pc.f->texels;
    float o = 0, s = a->size;
    bool shines = a->kind == 4;
    if (a->kind == 0) o = fogs(p, t);
    else if (a->kind == 1) o = rain(p, t);
    else if (a->kind == 2) o = max(max(dots(p, t, .8 * s, .045 * s, 1.1, .16, 0),
                                 dots(p, t, .55 * s, .03 * s, .8, .18, 1) * .8),
                                   dots(p, t, 1.4 * s, .07 * s, 1.6, .12, 2));
    else if (a->kind == 3) o = max(dots(p, t, .9 * s, .022 * s, .02, .2, 0),
                                 dots(p, t, .6 * s, .015 * s, -.03, .2, 1) * .7);
    else if (a->kind == 4) o = dots(p, t, 2.1 * s, .05 * s, -.12, .22, 0)
                               * (.5 + .5 * sin(t * 1.7 + p.x))
        + dots(p, t, 1.5 * s, .03 * s, -.08, .22, 1) * .6;
    else o = max(leaf(p, t, 0), leaf(p, t, 1));
    if (a->high > a->low) {
        float h = saturate((p.y - a->low) / (a->high - a->low));
        o *= a->kind == 0 ? smoothstep(0, .25, h) * smoothstep(1, .3, h) : step(0, p.y - a->low) * step(p.y, a->high);
    }
    if (o < .004) discard;
    if (shines) return float4(a->color * o * 2.5, 0);
    float3 l = 1;
    if (pc.f->lit) {
        l = T2[pc.f->l0].SampleLevel(S_LINEAR, uv, 0).rgb * 1.2;
        if (a->kind != 3) l += pc.f->ambient;
        l = lerp(1, l, a->lit);
    }
    // Nebel im Pixelstil in wenigen Stufen, gegeneinander versetzt
    if (pc.f->pixel && a->kind == 0) {
        float d = odd_at(pc.f, v.pos.xy) ? .25 : -.25;
        o = max(floor(o * 9 + .5 + d), 0) / 9;
    }
    return float4(a->color * l * o, a->kind == 3 ? 0 : o);
}
