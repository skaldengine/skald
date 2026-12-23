// Höhe eines Reliefs an einer Stelle: dieselben Lagen, Drehungen und Übergänge wie in der Farbe, sonst säße der Buckel
// neben dem Stein. Rechnet je Ecke, nicht je Bildpunkt.
#pragma once
#include "cluster.slang"
#include "material_hex.slang"
#include "material_layers.slang"
#include "noise.slang"

/// So groß sollen die kleinen Dreiecke im Bild werden, gemessen am erlaubten Fehler: gut sieben Bildpunkte
static const float DICE_PX = 4.5;

/// Höhe einer Lage. foot: Kantenlänge eines Bildpunkts an dieser Stelle. how: P_FREE achtet auf `hex`
float layer_height(Layer l, float2 uv, float foot, uint how = 0) {
    float level = log2(max(foot * l.tile * tex_size(l.base) * DICE_PX * .3, 1));
    if ((how & P_FREE) == 0 || l.hex < 0)
        return T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, uv, level).a;
    // Wie hex_surf. Ein Würfel je Bildpunkt wie in hex_pick hieße hier Zacken, deshalb mischen auch Gegenstände
    Hex a, b;
    hex_cells(uv, l.hex, a, b);
    float wa = a.w * a.w, wb = b.w * b.w, t = smoothstep(.02, .98, wb / max(wa + wb, 1e-5));
    float p = T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, mul(a.r, uv) + a.at, level).a;
    if (t <= 0) return p;
    float q = T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, mul(b.r, uv) + b.at, level).a;
    return lerp(p, q, height_blend(p, q, t, 4));
}
/// Dasselbe ohne UV, wie `biplanar`
float layer_height(Layer l, float3 p, float3 n, float foot, uint how) {
    float3 a = abs(n);
    int3 ma = a.x > a.y && a.x > a.z ? int3(0, 1, 2) : a.y > a.z ? int3(1, 0, 2) : int3(2, 0, 1);
    int e = (ma.x + 1) % 3, g = (ma.x + 2) % 3;
    if (a[g] > a[e]) e = g;
    int3 me = e == 0 ? int3(0, 1, 2) : e == 1 ? int3(1, 0, 2) : int3(2, 0, 1);
    float up = 1, ue = 1;
    if ((how & P_UPRIGHT) != 0) {
        if (ma.x == 0) ma = int3(0, 2, 1);
        if (me.x == 0) me = int3(0, 2, 1);
        up = ma.z == 1 ? -1 : 1;
        ue = me.z == 1 ? -1 : 1;
    }
    float s = layer_height(l, float2(p[ma.y], p[ma.z] * up) * l.tile, foot, how);
    float2 w = saturate((float2(a[ma.x], a[me.x]) - .5773) / (1 - .5773));
    if (w.y <= 0) return s;
    float t = layer_height(l, float2(p[me.y], p[me.z] * ue) * l.tile + .37, foot, how);
    w = pow(w, 1.0 / 1.5) + 1e-4;
    w = max(float2(s + w.x * 2, t + w.y * 2) - max(s + w.x * 2, t + w.y * 2) + .25, 0);
    return (s * w.x + t * w.y) / (w.x + w.y);
}
/// Boden: dieselben Lagen und Übergänge wie in `ground`
float ground_height(Frame* f, Material* m, float3 place, float3 n, float4 color, float foot) {
    float h = layer_height(m->a, place.xz * m->a.tile, foot, P_FREE), o = h * m->a.relief;
    if (color.g > .01) {
        float q = layer_height(m->b, place.xz * m->b.tile, foot, P_FREE);
        float k = height_blend(h * .7 + .3, q, color.g, 4);
        o = lerp(o, q * m->b.relief, k);
        h = lerp(h, q, k);
    }
    // Von oben projiziert zieht sich die Höhe am Hang zu Streifen
    o *= smoothstep(.74, .93, n.y);
    float steep = m->c.tile > 0 ? smoothstep(.86, .60, n.y + (fbm3(place * .55, 3) - .5) * .22) : 0;
    if (steep > .01) {
        float q = layer_height(m->c, place, n, foot, 0);
        o = lerp(o, q * m->c.relief, height_blend(lerp(.5, h, smoothstep(.74, .93, n.y)), q, steep, 3));
    }
    return o;
}
/// Gegenstände: wie `object_base` und `object_second`
float object_height(Material* m, Point p, float4 color, float foot) {
    // Ohne UV steht das Bild auf jeder Wand aufrecht, siehe `project`
    uint how = P_FREE | P_UPRIGHT;
    float h = (m->flags & M_UV_A) != 0 ? layer_height(m->a, p.uv * m->a.tile, foot)
                                       : layer_height(m->a, p.pos, normalize(p.normal), foot, how);
    if ((m->flags & M_LAYER_B) == 0 || color.a <= .004) return h * m->a.relief;
    float q = (m->flags & M_UV_B) != 0 ? layer_height(m->b, p.uv * m->b.tile, foot)
                                       : layer_height(m->b, p.pos, normalize(p.normal), foot, how);
    return lerp(h * m->a.relief, q * m->b.relief, height_blend(h, q, color.a, m->blend_sharp));
}
