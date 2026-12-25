// Zeichnen mit Mesh-Shadern: nur Tiefe und die Nummer von Cluster und Dreieck.
#pragma once
#include "geometry_corner.slang"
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

/// Die meisten Blätter lösen sich nicht auf, blenden nicht über und stehen niemandem im Weg. Dann gibt der Mesh-Shader
/// mit, was der Fragment-Shader sonst über sechs Zeiger nacheinander sucht, für jeden Punkt neu
uint2 only_leaf(Frame* f, Instance* i, Cluster c, uint2 v) {
    bool fades = c.grow == 0 && level_of(v) != 0;
    bool aside = seen_through(f, i->flags) > 0 && i->skinned == nullptr && (i->flags & I_TERRAIN) == 0;
    if (!saves(f, T_GEOMETRY_LEAF) || fades || aside || i->dissolve != 0 || (i->flags & I_LAND) != 0) return NONE;
    Material* m = f->materials + i->materials[c.counts >> 16];
    if ((m->flags & (M_CUT | M_PIERCED)) != M_CUT) return NONE;
    return uint2(m->a.base, asuint(m->a.tile));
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

/// Festes Streumuster gegen Stufen
float dither(Frame* f, float2 p) {
    return frac(52.9829189 * frac(dot(p + 5.588238 * (f->number % 8), float2(.06711056, .00583715))));
}
/// Löst sich das Ding hier auf? Über null in Flecken. Unter null gleichmäßig, für Geister und für Figuren an ihrer
/// Grenze: Die Kantenglättung mittelt das Muster weg
bool dissolved(Frame* f, Instance* i, float3 local, float2 px) {
    if (i->dissolve < 0) return dither(f, px) < -i->dissolve;
    return i->dissolve > 0 && fbm3(local * 26, 4) * 1.15 < i->dissolve;
}
/// Was zwischen Kamera und Spielfigur steht, wird aufgelöst statt sie zu verdecken
bool see_through(Frame* f, Instance* i, bool both, float3 world, float2 px, bool front) {
    float far = seen_through(f, i->flags);
    if (far <= 0 || i->skinned != nullptr || (i->flags & I_TERRAIN) != 0) return false;
    float3 fw = -f->view[2].xyz, o = world - f->cam;
    float along = dot(o, fw), side = length(o - fw * along);
    float gone = smoothstep(1.15, .55, side) * smoothstep(far - .8, far - 1.3, along) * .94;
    // Nie von innen in eine Mauer sehen
    bool innen = !front && !both && along < 6;
    gone = max(gone, innen ? 1 : smoothstep(1.5, .8, length(o)));
    return gone > 0 && dither(f, px) < gone;
}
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
