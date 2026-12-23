// Zeichnen mit Mesh-Shadern: nur Tiefe und die Nummer von Cluster und Dreieck.
#pragma once
#include "geometry_corner.slang"
#include "geometry_lists.slang"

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
};
struct Prim {
    uint tri: SV_PrimitiveID;
};
/// Platz des Clusters in der Liste oder NONE
uint slot(uint3 g, uint n1, uint n2, bool cut) {
    uint n = g.y * 256 + g.x, first = pc.l->args[n1];
    bool second = (pc.phase & 1) != 0;
    if (n >= (second ? pc.l->args[n2] : first)) return NONE;
    if (second) n += first;
    if (n >= (cut ? MAX_CUT : MAX_SOLID)) return NONE;
    return cut ? MAX_CLUSTERS - 1 - n : n;
}
/// Anfang beider Mesh-Shader: Cluster holen und seine Größe melden
#define HEAD(n1, n2, cut) \
    uint k = slot(g, n1, n2, cut); \
    if (k == NONE) { \
        SetMeshOutputCounts(0, 0); \
        return; \
    } \
    uint2 v = pc.visible[k]; \
    Frame* f = pc.f; \
    Instance* i = f->instances + v.x; \
    Mesh* m = f->meshes + i->mesh; \
    Cluster* c = m->clusters + v.y; \
    uint nv = c->counts & 0xff, nt = c->counts >> 8 & 0xff; \
    SetMeshOutputCounts(nv, nt);
/// Ende beider Mesh-Shader: 124 Dreiecke auf 64 Aufrufe verteilt
#define TRIANGLES \
    for (uint q = t; q < nt; q += 64) { \
        uint w = m->ctris[c->tri_off + q]; \
        tris[q] = uint3(w & 255, w >> 8 & 255, w >> 16 & 255); \
        prims[q].tri = q; \
    }

[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Solid, 64> verts,
    out OutputIndices<uint3, 124> tris, out OutputPrimitives<Prim, 124> prims) {
    HEAD(13, 15, false)
    if (t < nv) {
        uint vi = m->cverts[c->vert_off + t];
        float3 w, wp;
        corner(f, i, m->verts + vi, vi, f->time, w, wp);
        verts[t].pos = mul(f->vp, float4(w, 1));
        verts[t].id = k;
    }
    TRIANGLES
}

/// Dasselbe für Blätter und Aufgelöstes: Der Fragment-Shader braucht mehr
[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_cut(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Cut, 64> verts,
    out OutputIndices<uint3, 124> tris, out OutputPrimitives<Prim, 124> prims) {
    HEAD(20, 21, true)
    if (t < nv) {
        uint vi = m->cverts[c->vert_off + t];
        float3 w, wp;
        corner(f, i, m->verts + vi, vi, f->time, w, wp);
        verts[t].pos = mul(f->vp, float4(w, 1));
        verts[t].id = k;
        verts[t].uv = m->verts[vi].uv;
        verts[t].world = w;
        verts[t].local = m->verts[vi].pos;
    }
    TRIANGLES
}

[shader("fragment")]
uint fs(Solid v, uint tri: SV_PrimitiveID): SV_Target0 { return (v.id << 7 | tri) + 1; }

/// Festes Streumuster gegen Stufen
float dither(Frame* f, float2 p) {
    return frac(52.9829189 * frac(dot(p + 5.588238 * (f->number % 8), float2(.06711056, .00583715))));
}
[shader("fragment")]
uint fs_cut(Cut v, uint tri: SV_PrimitiveID, bool front: SV_IsFrontFace): SV_Target0 {
    Frame* f = pc.f;
    uint2 c = pc.visible[v.id];
    Instance* i = f->instances + c.x;
    Mesh* ms = f->meshes + i->mesh;
    Material* m = f->materials + i->materials[(ms->clusters + c.y)->counts >> 16];
    // Verworfen wird erst ganz am Ende: Der Intel-Compiler verschiebt sonst das Auslesen von Eckwerten hinter
    // das discard, wo sie auf schmalen Dreiecken Müll sind
    bool weg = false;
    if (i->dissolve > 0 && fbm3(v.local * 26, 4) * 1.15 < i->dissolve) weg = true;
    // Unter null: gleichmäßig durchscheinend, für Geister. Die Kantenglättung mittelt das Muster weg
    if (i->dissolve < 0 && dither(f, v.pos.xy) < -i->dissolve) weg = true;
    float dist = length(v.world - f->cam);
    // Was zwischen Kamera und Spielfigur steht, wird aufgelöst statt sie zu verdecken
    if (f->see_through > 0 && i->skinned == nullptr && (i->flags & I_TERRAIN) == 0) {
        float3 fw = -f->view[2].xyz, o = v.world - f->cam;
        float along = dot(o, fw), side = length(o - fw * along);
        float gone = smoothstep(1.15, .55, side) * smoothstep(f->see_through - .8, f->see_through - 1.3, along) * .94;
        // Nie von innen in eine Mauer sehen
        bool innen = !front && (m->flags & M_TWO_SIDED) == 0 && along < 6;
        gone = max(gone, innen ? 1 : smoothstep(1.5, .8, length(o)));
        if (gone > 0 && dither(f, v.pos.xy) < gone) weg = true;
    }
    if ((m->flags & M_CUT) != 0) {
        // In der Ferne franst der Rand zufällig aus, die Kantenglättung macht daraus weiche Kronen
        float fern = saturate(dist / 30);
        float a = T2[NonUniformResourceIndex(m->a.base)].SampleBias(S_REPEAT, v.uv * m->a.tile, f->mip_bias).a;
        if (a < lerp(.5, lerp(.12, .42, dither(f, v.pos.xy)), fern)) weg = true;
    }
    if (weg) discard;
    return (v.id << 7 | tri) + 1;
}
