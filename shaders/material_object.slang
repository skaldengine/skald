// Gegenstände, Figuren und Berge: Grundlage, feine Struktur aus der Nähe und die zweite Lage.
#pragma once
#include "material_moss.slang"

/// Grundlage: über UV oder als Projektion
void object_base(inout Work w, VOut v) {
    if ((w.m.flags & M_UV_A) != 0) {
        float3 vt = float3(dot(w.view, w.t), dot(w.view, w.b), dot(w.view, w.n));
        float2 uv = w.m.a.pom > 0 ? parallax(w.m.a, v.uv * w.m.a.tile, w.ux * w.m.a.tile, w.uy * w.m.a.tile, vt, w.dist)
                                  : v.uv * w.m.a.tile;
        w.s = fetch(w.m.a, uv, w.ux * w.m.a.tile, w.uy * w.m.a.tile);
        if ((w.m.flags & M_CUT) != 0) {
            w.s.height = .5;
            w.special = LEAF * 4;
        }
        w.s.n = normalize(w.t * w.s.n.x + w.b * w.s.n.y + w.n * w.s.n.z);
    } else {
        w.s = project(w.m.a, w.m.flags, v, w);
    }
    if (w.m.c.tile > 0 && w.dist < 38) {
        // Gescannte Flächen werden aus der Nähe unscharf: darüber liegt dann eine zweite, feine Struktur
        if (w.i->skinned != nullptr)
            detail(w.s, w.m.c, v.local, normalize(v.rest), w.lx, w.ly, w.dist, 0);
        else
            detail(w.s, w.m.c, v.place, w.n, w.wx, w.wy, w.dist, 1);
    }
}
/// Berge aus der Nähe: derselbe Fels noch einmal kleiner, Rippen und Blöcke stechen durch den Schnee.
/// Liefert, wie schroff die Stelle ist
float mountain(inout Work w, VOut v) {
    Layer l = w.m.a;
    float nah = smoothstep(900, 260, w.dist);
    l.tile = w.m.a.tile * 4.6;
    Surf q = biplanar(l, v.local + 11, w.n, w.lx, w.ly);
    w.s.n = normalize(w.s.n + (q.n - w.n) * 1.5 * nah);
    w.s.base *= lerp(1, .60 + .8 * q.height, nah);
    w.s.ao *= lerp(1, q.ao, nah);
    w.s.height = lerp(w.s.height, saturate(w.s.height * .45 + q.height * .55), nah);
    float z = fbm3(v.local * .045 + 7, 4), y = fbm3(v.local * float3(.21, .09, .21), 3);
    float schroff = nah * (smoothstep(.50, .68, z) * .55 + smoothstep(.55, .70, y) * .35 + (q.height - .5) * .55);
    if (w.dist < 420) grow(w.f, w.s, v.place, w.n, w.wx, w.wy, .8, w.m.moss > 0 ? .35 : 0, w.dist, .75);
    return schroff;
}
/// Gummi an einer Stelle der Strecke, `uv` in Metern: quer, längs. `along`: so viel davon sieht ein Bildpunkt
float rubber(Frame* f, float2 uv, float along) {
    if (f->rubber == 0 || abs(uv.x) > f->rubber_half) return 0;
    Texture2D map = T2[NonUniformResourceIndex(f->rubber - 1)];
    float y = clamp((uv.x + f->rubber_half) / .05, .5, f->rubber_band - .5), sum = 0;
    uint wide, high;
    map.GetDimensions(wide, high);
    for (int k = 0; k < 4; k++) {
        float x = max(uv.y + (k - 1.5) * .25 * along, 0) / .10;
        float row = floor(x / 8192);
        sum += map.SampleLevel(S_LINEAR, float2(x - row * 8192, row * f->rubber_band + y) / float2(wide, high), 0).x;
    }
    return sum * .25;
}
/// Zweite Lage, nach der Höhe verzahnt
void object_second(inout Work w, VOut v) {
    Surf q;
    if ((w.m.flags & M_UV_B) != 0) {
        q = fetch(w.m.b, v.uv * w.m.b.tile, w.ux * w.m.b.tile, w.uy * w.m.b.tile);
        q.n = normalize(w.t * q.n.x + w.b * q.n.y + w.n * q.n.z);
    } else
        q = project(w.m.b, 0, v, w);
    w.s = mix_surf(w.s, q, height_blend(w.s.height, q.height, v.color.a, w.m.blend_sharp));
}
