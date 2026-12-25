// Zeichnen mit Mesh-Shadern: nur Tiefe und die Nummer von Cluster und Dreieck.
#pragma once
#include "geometry_corner.slang"
#include "geometry_holes.slang"
#include "geometry_lists.slang"
#include "levels.slang"

struct Solid {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
};
struct Cut {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float2 uv: UV;
    [[vk::location(2)]] float3 world: WORLD;
    [[vk::location(3)]] float3 local: LOCAL;
#ifdef OWN
    [[vk::location(4)]] float3 normal: NORMAL;
    [[vk::location(5)]] float3 rest: REST;
    [[vk::location(6)]] float4 color: COLOR;
#endif
    // Zählt hier nur der Rand der Blätter: ihre Textur und deren Kacheln. NONE = alles prüfen
    [[vk::location(7)]] nointerpolation uint2 leaf: LEAF;
};
struct Prim {
    uint tri: SV_PrimitiveID;
};
/// Platz des Clusters in der Liste oder NONE
uint slot(uint3 g, uint q) {
    uint n = g.y * WIDE + g.x, first = pc.w->l->q[q].n;
    bool second = (pc.phase & 1) != 0;
    if (n >= (second ? pc.w->l->q[q + 1].n : first)) return NONE;
    if (second) n += first;
    uint last = pc.w->max_clusters - 1;
    if (q == Q_SOLID) return n < pc.w->max_solid ? n : NONE;
    return n <= last - pc.w->max_solid ? last - n : NONE;
}
/// Anfang beider Mesh-Shader: Cluster holen und seine Größe melden
#define HEAD(q) \
    uint k = slot(g, q); \
    if (k == NONE) { \
        SetMeshOutputCounts(0, 0); \
        return; \
    } \
    uint2 v = pc.w->visible[k]; \
    Frame* f = pc.f; \
    Instance* i = f->instances + thing_of(v); \
    Mesh* m = f->meshes + i->mesh; \
    Slab s = slab_drawn(f, m, v); \
    uint nv = s.c.counts & 0xff, nt = s.c.counts >> 8 & 0xff; \
    SetMeshOutputCounts(nv, nt);
/// Ende beider Mesh-Shader: 124 Dreiecke auf 64 Aufrufe verteilt
#define TRIANGLES \
    for (uint q = t; q < nt; q += 64) { \
        tris[q] = slab_tri(m, s, q); \
        prims[q].tri = q; \
    }

[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Solid, 64> verts,
    out OutputIndices<uint3, 124> tris, out OutputPrimitives<Prim, 124> prims) {
    HEAD(Q_SOLID)
    if (t < nv) {
        uint color;
        float3 p = drawn_pos(m, s, t, color), w, wp;
        corner(f, i, m, s, t, p, color, w, wp);
        verts[t].pos = mul(f->vp, float4(w, 1));
        verts[t].id = k;
    }
    TRIANGLES
}

/// Dasselbe für Blätter und Aufgelöstes: Der Fragment-Shader braucht mehr
[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_cut(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Cut, 64> verts,
    out OutputIndices<uint3, 124> tris, out OutputPrimitives<Prim, 124> prims) {
    HEAD(Q_CUT)
    if (t < nv) {
        uint color;
        float3 p = drawn_pos(m, s, t, color), w, wp;
        corner(f, i, m, s, t, p, color, w, wp);
        verts[t].pos = mul(f->vp, float4(w, 1));
        verts[t].id = k;
        verts[t].uv = slab_uv(m, s, t);
        verts[t].world = w;
        verts[t].local = p;
        verts[t].leaf = only_leaf(f, i, s.c, v);
#ifdef OWN
        Point q = slab_point(m, s, t);
        float3 n = i->skinned != nullptr ? unpack_n(i->skinned[figure_vertex(m, s.c, t)].normal) : q.normal;
        verts[t].normal = xform_n(i->m0, i->m1, i->m2, n);
        verts[t].rest = q.normal;
        verts[t].color = unpack_u8(color);
#endif
    }
    TRIANGLES
}

[shader("fragment")]
uint fs(Solid v, uint tri: SV_PrimitiveID): SV_Target0 { return (v.id << 7 | tri) + 1; }

[shader("fragment")]
uint fs_cut(Cut v, uint tri: SV_PrimitiveID, bool front: SV_IsFrontFace): SV_Target0 {
    Frame* f = pc.f;
    uint2 leaf = v.leaf;
    float dist = length(v.world - f->cam);
    // Verworfen wird erst ganz am Ende: Der Intel-Compiler verschiebt sonst das Auslesen von Eckwerten hinter
    // das discard, wo sie auf schmalen Dreiecken Müll sind
    bool weg = false;
#ifdef OWN
    Instance* i = nullptr;
    uint part = 0, flags = 0;
#endif
    if (leaf.x == NONE) {
        uint2 c = pc.w->visible[v.id];
        Instance* thing = f->instances + thing_of(c);
        Cluster cl = slab(f, f->meshes + thing->mesh, c.y).c;
        Material* m = f->materials + thing->materials[cl.counts >> 16];
        weg = cl.grow == 0 && level_hides(level_of(c), dither(f, v.pos.xy));
        if (dissolved(f, thing, v.local, v.pos.xy)) weg = true;
        if (see_through(f, thing, (m->flags & M_TWO_SIDED) != 0, v.world, v.pos.xy, front)) weg = true;
        if ((m->flags & M_CUT) != 0) leaf = uint2(m->a.base, asuint(m->a.tile));
#ifdef OWN
        i = thing;
        part = cl.counts >> 16;
        flags = m->flags;
#endif
    }
    if (leaf.x != NONE) {
        // In der Ferne franst der Rand zufällig aus, die Kantenglättung macht daraus weiche Kronen
        float fern = saturate(dist / 30);
        float a = T2[NonUniformResourceIndex(leaf.x)].SampleBias(S_REPEAT, v.uv * asfloat(leaf.y), f->mip_bias).a;
        float n = (f->tests & T_LEAVES) != 0 ? .5 : dither(f, v.pos.xy);
        if (a < lerp(.5, lerp(.12, .42, n), fern)) weg = true;
    }
#ifdef OWN
    float2 ux = ddx(v.uv), uy = ddy(v.uv);
    // Erst fragen, dann lesen: Hat noch kein Material so einen Shader, gibt es die Tabelle nicht
    if ((flags & M_PIERCED) != 0) {
        Mine o = own_of(f, i, part);
        own::Point p = own_begin(f, i, v.world);
        p.local = v.local;
        p.normal = normalize(v.normal);
        p.rest = normalize(v.rest);
        p.uv = v.uv;
        p.color = v.color;
        float px = dist * pixel_size(f);
        basis(p.normal, p.tangent, p.across);
        p.dwx = p.tangent * px;
        p.dwy = p.across * px;
        p.dlx = mul(transpose(p.turn), p.dwx) / max(p.size, 1e-6);
        p.dly = mul(transpose(p.turn), p.dwy) / max(p.size, 1e-6);
        p.dux = ux;
        p.duy = uy;
        if (o.nr != 0 && own_hole_of(f, o.nr, o.now, p)) weg = true;
    }
#endif
    if (weg) discard;
    return (v.id << 7 | tri) + 1;
}
