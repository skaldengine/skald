#pragma once
#include "geometry_corner.slang"
#include "geometry_triangle.slang"

VOut surface_seen(Scene f, uint2 seen, uint tri, uint2 px, out Spread o) {
    InstanceView i = instance(f, thing_of(seen));
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, seen);
    uint3 k = slab_tri(m, s, tri);
    Point e[3];
    float3 now[3], old[3];
    e[0] = drawn_point(m, s, k.x);
    e[1] = drawn_point(m, s, k.y);
    e[2] = drawn_point(m, s, k.z);
    corner(f, i, m, s, k.x, e[0].pos, e[0].color, now[0], old[0]);
    corner(f, i, m, s, k.y, e[1].pos, e[1].color, now[1], old[1]);
    corner(f, i, m, s, k.z, e[2].pos, e[2].color, now[2], old[2]);
    return surface_at(f, i, m, s, seen, k, px, e, now, old, o);
}

float2 motion_of(Scene f, float2 uv, float4 old) {
    if (old.w <= 1e-6) return 0;
    return (old.xy / old.w - (uv * 2 - 1 - f.jitter * 2 * f.res_inv)) * .5;
}
