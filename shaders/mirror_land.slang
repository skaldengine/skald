#pragma once
#include "cluster.slang"
#include "common.slang"
#include "land_far.slang"
#include "land_ground.slang"

struct Ground {
    float3 color, n;
    float rough, metal, light;
};
float hem_top(Instance* i, Mesh* m, uint3 ix, float3 w, float3 lp) {
    float down = m->verts[ix.x].pos.y - m->verts[ix.y].pos.y;
    lp.y += down * (w.y + (ix.z >= LAND_SIDE * LAND_SIDE ? w.z : 0));
    return dot(i->m1, float4(lp, 1));
}
Ground ground_seen(Frame* f, Instance* i, Mesh* m, uint3 ix, float3 w, float3 at, float3 n, float3 d, float way,
    float foot) {
    float part[8] = { 0, 0, 0, 0, 0, 0, 0, 0 };
    float4 facts = 0;
    for (uint k = 0; k < 3; k++) {
        Vertex v = m->verts[ix[k]];
        facts += unpack_u8(v.tangent) * w[k];
        for (uint j = 0; j < 8; j++) part[j] += land_part(v.color, j) * w[k];
    }
    View<LandLook> look = view_as<LandLook, uint>(i->materials);
    VOut v = {};
    v.world = at;
    v.place = at - f->origin;
    v.normal = n;
    v.geo = n;
    float lean = clamp(-dot(n, d), .02, 1);
    float3 side = cross(n, d);
    side = dot(side, side) > 1e-8 ? normalize(side) : float3(1, 0, 0);
    v.dwx = side * foot;
    v.dwy = cross(side, n) * (foot / lean);
    Work g = {};
    g.f = view(f);
    g.i = view(i);
    g.n = n;
    g.geo = n;
    g.view = -d;
    g.dist = way;
    g.bias = 1;
    g.wx = v.dwx;
    g.wy = v.dwy;
    AWAY = way;
    land_ground(g, v, look, part, facts.y);
    far_wood(g, v, look, facts.z);
    far_water(g, look, facts.w);
    return { saturate(g.s.base), g.s.n, g.s.rough, saturate(g.s.metal), lerp(.4, 1, facts.x) };
}
