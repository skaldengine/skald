// Relief: Aus der Höhe der Texturen wird nahe der Kamera echte Geometrie. Jedes Dreieck zerfällt in Teile zu höchstens
// 8×8 kleinen Dreiecken. Kanten teilen sich allein nach ihren eigenen Enden, deshalb schließen Nachbarn dicht an.
#pragma once
#include "geometry_corner.slang"
#include "geometry_lists.slang"
#include "levels.slang"
#include "material_layers.slang"

/// So groß sollen die kleinen Dreiecke im Bild werden, gemessen am erlaubten Fehler: gut sieben Bildpunkte
static const float DICE_PX = 4.5;
/// Feinste Teilung einer Kante: 2^7
static const int DICE_TOP = 7;

/// Höhe einer Lage. foot: Kantenlänge eines Bildpunkts an dieser Stelle
float layer_height(Layer l, float2 uv, float foot) {
    float level = log2(max(foot * l.tile * tex_size(l.base) * DICE_PX * .3, 1));
    return T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, uv, level).a;
}
/// Dasselbe ohne UV, wie `biplanar`
float layer_height(Layer l, float3 p, float3 n, float foot) {
    float3 a = abs(n);
    int3 ma = a.x > a.y && a.x > a.z ? int3(0, 1, 2) : a.y > a.z ? int3(1, 0, 2) : int3(2, 0, 1);
    int e = (ma.x + 1) % 3, g = (ma.x + 2) % 3;
    if (a[g] > a[e]) e = g;
    int3 me = e == 0 ? int3(0, 1, 2) : e == 1 ? int3(1, 0, 2) : int3(2, 0, 1);
    float s = layer_height(l, float2(p[ma.y], p[ma.z]) * l.tile, foot);
    float2 w = saturate((float2(a[ma.x], a[me.x]) - .5773) / (1 - .5773));
    if (w.y <= 0) return s;
    float t = layer_height(l, float2(p[me.y], p[me.z]) * l.tile + .37, foot);
    w = pow(w, 1.0 / 1.5) + 1e-4;
    w = max(float2(s + w.x * 2, t + w.y * 2) - max(s + w.x * 2, t + w.y * 2) + .25, 0);
    return (s * w.x + t * w.y) / (w.x + w.y);
}
/// Boden: dieselben Lagen und Übergänge wie in `ground`
float ground_height(Frame* f, Material* m, float3 place, float3 n, float4 color, float foot) {
    Layer a = m->a;
    float2 uv = place.xz * a.tile;
    float mv = smoothstep(.38, .62, fbm3(float3(place.xz * .23, 3), 3));
    float2x2 R = float2x2(.819, -.574, .574, .819);
    float h = mv < 1 ? layer_height(a, uv, foot) : 0;
    if (mv > 0) h = lerp(h, layer_height(a, mul(R, uv) * .73 + .31, foot), mv);
    float o = h * a.relief;
    if (color.g > .01) {
        float q = layer_height(m->b, place.xz * m->b.tile, foot), k = height_blend(h * .7 + .3, q, color.g, 4);
        o = lerp(o, q * m->b.relief, k);
        h = lerp(h, q, k);
    }
    // Von oben projiziert zieht sich die Höhe am Hang zu Streifen
    o *= smoothstep(.74, .93, n.y);
    float steep = m->c.tile > 0 ? smoothstep(.86, .60, n.y + (fbm3(place * .55, 3) - .5) * .22) : 0;
    if (steep > .01) {
        float q = layer_height(m->c, place, n, foot);
        o = lerp(o, q * m->c.relief, height_blend(lerp(.5, h, smoothstep(.74, .93, n.y)), q, steep, 3));
    }
    return o;
}
/// Gegenstände: wie `object_base` und `object_second`
float object_height(Material* m, Point p, float4 color, float foot) {
    float h = (m->flags & M_UV_A) != 0 ? layer_height(m->a, p.uv * m->a.tile, foot)
                                       : layer_height(m->a, p.pos, normalize(p.normal), foot);
    if ((m->flags & M_LAYER_B) == 0 || color.a <= .004) return h * m->a.relief;
    float q = (m->flags & M_UV_B) != 0 ? layer_height(m->b, p.uv * m->b.tile, foot)
                                       : layer_height(m->b, p.pos, normalize(p.normal), foot);
    return lerp(h * m->a.relief, q * m->b.relief, height_blend(h, q, color.a, m->blend_sharp));
}

/// Stelle im Dreiecksgitter: Reihe von der ersten Ecke weg, darin die Spalte zur dritten hin
int2 grid_corner(uint tri, uint k) {
    int r = int(sqrt(float(tri) + .5)), j = int(tri) - r * r, c = j >> 1;
    if ((j & 1) == 0) return k == 0 ? int2(r, c) : k == 1 ? int2(r + 1, c) : int2(r + 1, c + 1);
    return k == 0 ? int2(r, c) : k == 1 ? int2(r + 1, c + 1) : int2(r, c + 1);
}
/// Teilung und Nummer des Teils als eine Zahl mit neun Bit: Bis Stufe 3 gibt es nur einen Teil, danach je viermal so
/// viele
uint part_code(uint level, uint part) {
    return level < 4 ? level : 4 + ((1u << 2 * (level - 3)) - 4) / 3 + part;
}
/// Zurück: x Teilung, y Nummer
uint2 part_of(uint code) {
    if (code < 4) return uint2(code, 0);
    uint level = code < 8 ? 4 : code < 24 ? 5 : code < 88 ? 6 : 7;
    return uint2(level, code - part_code(level, 0));
}
/// Teil eines Dreiecks, wie er in der Liste steht: Ding und Cluster, dazu Dreieck, Teilung und Nummer des Teils. In den
/// zwei Bits über dem Ding, ob er gerade erscheint (1) oder sich auflöst (2)
uint2 pack_patch(uint2 v, uint tri, uint level, uint part) {
    uint fade = level_of(v) == 0 ? 0 : level_of(v) < LEAVING ? 1 : 2;
    return uint2(thing_of(v) | fade << 21 | part_code(level, part) << 23, v.y | tri << 24);
}
/// Zustand eines Teils beim Wechsel der Stufe, wie `level_of` bei ganzen Clustern
uint patch_state(Frame* f, uint2 v) {
    uint fade = v.x >> 21 & 3;
    return fade == 0 ? 0 : fade_state(f, fade == 1 ? AT_END : AT_START);
}
struct Shard {
    Frame* f;
    Instance* i;
    Mesh* m;
    Material* mt;
    uint thing;
    Slab s;
    Point p[3];
    float4 color[3];
    int level; // Das Dreieck hat 2^level Schritte je Kante,
    int n; // dieser Teil davon so viele
    int3 edge; // Stufen der Kanten 0–1, 1–2, 2–0
    int2 a, b, c; // Ecken des Teils im Gitter aller Teile
};
/// Höhere Teilung nach der Länge im Bild. Beide Enden zählen gleich, damit der Nachbar auf dieselbe Zahl kommt
int edge_level(Frame* f, float height, Point a, Point b, float3 wa, float3 wb) {
    precise float3 mid = (wa + wb) * .5, d = wa - wb;
    precise float far = min(length(wa - f->cam), length(wb - f->cam));
    if (far >= relief_end(f, height) || (a.fixed & b.fixed) != 0) return 0;
    precise float px = length(d) * f->lod_px / max(length(mid - f->cam), f->near);
    return clamp(int(ceil(log2(max(px / DICE_PX, 1)))), 0, DICE_TOP);
}
int3 edge_levels(Frame* f, Instance* i, float height, Point p[3], out float3 w[3]) {
    for (int k = 0; k < 3; k++) w[k] = xform(i->m0, i->m1, i->m2, p[k].pos);
    return int3(edge_level(f, height, p[0], p[1], w[0], w[1]), edge_level(f, height, p[1], p[2], w[1], w[2]),
        edge_level(f, height, p[2], p[0], w[2], w[0]));
}
Shard open_patch(Frame* f, uint2 v) {
    Shard q;
    q.f = f;
    q.thing = thing_of(v);
    q.i = f->instances + q.thing;
    q.m = f->meshes + q.i->mesh;
    q.s = slab(f, q.m, v.y & 0x80ffffff);
    q.mt = f->materials + q.i->materials[q.s.c.counts >> 16];
    uint3 t = slab_tri(q.m, q.s, v.y >> 24 & 127);
    float3 w[3];
    for (int k = 0; k < 3; k++) {
        q.p[k] = slab_point(q.m, q.s, t[k]);
        q.color[k] = unpack_u8(q.p[k].color);
    }
    q.edge = edge_levels(f, q.i, q.mt->relief, q.p, w);
    uint2 what = part_of(v.x >> 23);
    q.level = int(what.x);
    q.n = 1 << min(q.level, 3);
    uint part = what.y;
    q.a = grid_corner(part, 0);
    q.b = grid_corner(part, 1);
    q.c = grid_corner(part, 2);
    return q;
}
int snap(int x, int level, int edge) {
    int s = 1 << (level - min(edge, level));
    return (x + (s >> 1)) / s * s;
}
/// Gewichte der drei Ecken für eine Stelle im Gitter des Teils
float3 patch_weights(Shard q, int2 g) {
    int2 at = q.a * q.n + (q.b - q.a) * (g.x - g.y) + (q.c - q.a) * g.y;
    int all = 1 << q.level;
    // Kanten auf die gröbere Teilung ziehen, die auch der Nachbar kennt
    if (at.y == 0)
        at.x = snap(at.x, q.level, q.edge.x);
    else if (at.y == at.x)
        at = snap(at.x, q.level, q.edge.z);
    else if (at.x == all)
        at.y = snap(at.y, q.level, q.edge.y);
    return float3(all - at.x, at.x - at.y, at.y) / all;
}
/// Eine Ecke des Reliefs: ihre Ruhelage auf der Fläche, dazu der angehobene Ort in der Welt, jetzt und im letzten Bild
Point patch_corner(Shard q, int2 g, out float3 w, out float3 wp) {
    float3 k = patch_weights(q, g);
#define THREE(what) (q.p[0].what * k.x + q.p[1].what * k.y + q.p[2].what * k.z)
    Point o;
    precise float3 pos = THREE(pos), n = THREE(normal);
    precise float2 uv = THREE(uv);
    precise float4 color = q.color[0] * k.x + q.color[1] * k.y + q.color[2] * k.z;
    precise float loose = (1 - q.p[0].fixed) * k.x + (1 - q.p[1].fixed) * k.y + (1 - q.p[2].fixed) * k.z;
    o.pos = pos;
    o.normal = n;
    o.tangent = THREE(tangent);
    o.uv = uv;
    o.left = q.p[0].left;
    o.fixed = 0;
    uint4 c = uint4(color * 255 + .5);
    o.color = c.x | c.y << 8 | c.z << 16 | c.w << 24;
    place(q.f, q.i, pos, pos, o.color, w, wp);
    precise float dist = length(w - q.f->cam);
    float lift = relief_fade(q.f, q.mt->relief, dist) * loose;
    if (lift > 0) {
        float3 up = xform_n(q.i->m0, q.i->m1, q.i->m2, n);
        float foot = dist / q.f->lod_px;
        if ((q.mt->flags & M_TERRAIN) != 0)
            lift *= ground_height(q.f, q.mt, w - q.f->origin, up, color, foot);
        else
            lift *= object_height(q.mt, o, color, foot / q.i->scale) * q.i->scale;
        w += up * lift;
        wp += up * lift;
    }
    return o;
}
