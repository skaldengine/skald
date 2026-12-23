// Strahlennetze, deren Ecken ein Shader des Spiels verschiebt: Schatten und Spiegelbilder zeigen das Ding dann so, wie
// es im Bild steht. Jedes Dreieck bekommt eigene Ecken, seine Nummer bleibt dieselbe. Nur in den Fassungen mit OWN.
#pragma once
#include "own_rays.slang"

/// Gegenstück: `Push` in crates/skald-render/src/frame/bend.rs
struct Push {
    Frame* f;
    float* places; // je Dreieck neun Zahlen, vom Anker aus
    uint* corners;
    float3 anchor;
    uint row; // Ding in der Tabelle
    uint tris;
    uint pad;
};
[[vk::push_constant]] Push pc;

void bend(uint3 g, uint t) {
    uint prim = g.x * 64 + t;
    if (prim >= pc.tris) return;
    Instance* i = pc.f->instances + pc.row;
    Mesh* m = pc.f->meshes + i->mesh;
    uint4 ix = ray_tri(i, m, prim);
    Mine o = own_of(pc.f, i, ix.w);
    for (uint k = 0; k < 3; k++) {
        own::Point p = own_hit(pc.f, i, m, ix.xyz, float2(k == 1 ? 1 : 0, k == 2 ? 1 : 0), .01);
        float3 w = p.world - pc.anchor;
        if (o.nr != 0 && o.reach > 0) w += own_push(pc.f, o.nr, o.now, o.reach, p);
        uint at = prim * 3 + k;
        pc.corners[at] = at;
        pc.places[at * 3] = w.x;
        pc.places[at * 3 + 1] = w.y;
        pc.places[at * 3 + 2] = w.z;
    }
}
