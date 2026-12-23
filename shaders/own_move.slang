// Ecken, die ein Shader des Spiels verschiebt. Nur in den Fassungen mit OWN, siehe crates/skald-render/src/own.
#pragma once
#include "cluster.slang"
#include "own_api.slang"

/// Wo die zuletzt berechnete Ecke ohne Verschiebung läge
static float3 OWN_FLAT;

/// Nach `corner`: w und wp sind schon in der Welt, mit Wind und Haltung
void own_corner(Frame* f, Instance* i, Mesh* m, Slab s, uint k, inout float3 w, inout float3 wp) {
    OWN_FLAT = w;
    if ((i->flags & I_MOVED) == 0) return;
    Mine o = own_of(f, i, s.c.counts >> 16);
    if (o.nr == 0 || o.reach <= 0) return;
    Point q = slab_point(m, s, k);
    own::Point p = own_begin(f, i, w);
    float3 n = i->skinned != nullptr ? unpack_n(i->skinned[figure_vertex(m, s.c, k)].normal) : q.normal;
    p.normal = xform_n(i->m0, i->m1, i->m2, n);
    p.local = q.pos;
    p.rest = q.normal;
    p.uv = q.uv;
    p.color = unpack_u8(q.color);
    w += own_push(f, o.nr, o.now, o.reach, p);
    // Dasselbe im letzten Bild: Auch das Ding und das Auge standen woanders
    p.world = wp;
    p.time = f->time - f->dt;
    p.eye = f->cam_prev;
    p.view = normalize(p.eye - wp);
    p.distance = length(p.eye - wp);
    if (i->skinned == nullptr) p.at = float3(i->p0.w, i->p1.w, i->p2.w);
    wp += own_push(f, o.nr, o.before, o.reach, p);
}
