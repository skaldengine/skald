#pragma once
#include "own_rays.slang"

struct Push {
    Frame* f;
    float* places;
    uint* corners;
    float3 anchor;
    uint row;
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
