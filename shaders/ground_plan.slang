// Straßen, Höfe und Farbkarten auf dem Boden, siehe plan_types.slang.
#pragma once
#include "material_pixel.slang"

/// Die vier Punkte des Gitters um diese Stelle
uint4 plan_quad(Ref<uint> g, uint w, uint2 c) {
    uint i = c.y * w + c.x;
    return uint4(g[i], g[i + 1], g[i + w], g[i + w + 1]);
}
/// Abstand zum Rand in Metern, innen negativ, und welche Straße. Weit weg: 8
float plan_edge(View<Plan> q, float2 xz, out uint strip) {
    strip = 0;
    float2 g = (xz - q.from) * q.per_m;
    if (any(g < 0) || g.x >= float(q.w - 1) || g.y >= float(q.h - 1)) return 8;
    uint2 c = uint2(g);
    float2 t = g - float2(c);
    uint4 v = plan_quad(q.grid, q.w, c);
    float4 d = float4(v & 4095) / 256 - 8;
    uint2 a = d.x < d.y ? uint2(v.x, 0) : uint2(v.y, 1), b = d.z < d.w ? uint2(v.z, 2) : uint2(v.w, 3);
    strip = (d[a.y] < d[b.y] ? a.x : b.x) >> 12;
    return lerp(lerp(d.x, d.y, t.x), lerp(d.z, d.w, t.x), t.y);
}
/// Straße oder Hof statt der zweiten Lage. Ändert die Lage und ihre Menge, malen tut sie `ground_second`
void ground_plan(inout Work w, inout VOut v) {
    if (!given(w.f.plan)) return;
    uint id;
    float2 p = v.world.xz;
    float d = plan_edge(view(w.f.plan), p, id);
    if (d > .8) return;
    Strip s = view(w.f.plan).strips[id];
    if (s.material == NONE) return;
    // Kein Rand ist gerade
    float rag = fbm3(float3(p * .55, 3), 3) - .5;
    float k = smoothstep(.55, -.45, d + rag * 1.5);
    if (k < .01) return;
    if (s.rut > 0 && w.dist < 160) {
        float x = max(s.half_width + min(d, 0), 0) + rag * .35;
        float seen = smoothstep(160, 110, w.dist);
        float rut = exp(-sq((x - s.rut) / .2)) * seen, mid = exp(-sq(x / (s.rut * .5))) * seen;
        w.s.base *= 1 - .1 * rut;
        k *= 1 - mid * saturate(.35 + rag * 1.6);
        v.color.r *= 1 - .22 * rut * k;
    }
    w.m.b = w.f.materials[s.material].a;
    v.color.g = max(v.color.g * (1 - k), k);
    v.color.b *= 1 - k;
    v.color.a *= 1 - k;
}
/// Farbkarte der Übersicht, Farben der Straßen darin, dann Linien
void ground_colors(inout Work w, VOut v) {
    View<Plan> q = view(w.f.plan);
    if (!given(w.f.plan)) return;
    float2 p = v.world.xz;
    float4 c = 0;
    if (given(q.colors)) {
        float2 g = clamp((p - q.color_from) * q.color_per_m, 0, float2(q.cw - 1.001, q.ch - 1.001));
        float2 t = frac(g);
        uint4 n = plan_quad(q.colors, q.cw, uint2(g));
        c = lerp(lerp(unpack_u8(n.x), unpack_u8(n.y), t.x), lerp(unpack_u8(n.z), unpack_u8(n.w), t.x), t.y);
        uint id;
        float d = plan_edge(q, p, id);
        float4 road = d < 1 ? unpack_u8(q.strips[id].color) : float4(0);
        c = lerp(c, road, road.a * smoothstep(.3, -.3, d));
    }
    if (q.lines_n > 0 && all(p > q.lines_box.xy) && all(p < q.lines_box.zw)) {
        // So breit, dass man sie auch von oben sieht
        float thin = max(.12, w.dist * .0022);
        for (uint i = 0; i < q.lines_n; i++) {
            PlanLine l = q.lines[i];
            float2 a = p - l.a, b = l.b - l.a;
            bool ring = dot(b, b) < 1e-4;
            float e = length(a - b * saturate(dot(a, b) / max(dot(b, b), 1e-4))) - l.width;
            float inner = ring ? 0 : smoothstep(thin, -thin, e) * .45;
            float4 o = unpack_u8(l.color);
            o.a *= max(inner, smoothstep(thin * 1.6, thin * .8, abs(e)));
            c = float4(lerp(c.rgb, o.rgb, o.a), max(c.a, o.a));
        }
    }
    if (c.a < .004) return;
    float grey = dot(w.s.base, float3(.3, .6, .1));
    w.s.base = lerp(w.s.base, c.rgb * (.55 + grey), c.a * .8);
    w.s.rough = lerp(w.s.rough, .9, c.a);
    // Auch bei Nacht zu erkennen
    w.emissive += c.rgb * c.a * dot(w.f.ambient, float3(.12));
    w.sparkle *= 1 - c.a;
}
