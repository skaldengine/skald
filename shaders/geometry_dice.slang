// Nahe Cluster mit Relief zerlegen: Welche Dreiecke, wie fein, und ihre Teile zeichnen. Siehe relief.slang
#pragma once
#include "geometry_cull.slang"
#include "geometry_draw.slang"
#include "relief.slang"

/// Schaut das Dreieck so weit weg, dass auch sein Relief nicht mehr hervorsieht?
bool behind(Frame* f, float3 w[3], bool both) {
    if (both) return false;
    float3 n = cross(w[1] - w[0], w[2] - w[0]), v = w[0] - f->cam;
    return dot(n, v) > .4 * length(n) * length(v);
}
/// Ein Dreieck des Clusters in Teile zerlegen und die im Bild vormerken
void dice_tri(uint2 v, Instance* i, Mesh* m, Slab s, uint t) {
    Frame* f = pc.f;
    Material* mt = f->materials + i->materials[s.c.counts >> 16];
    uint3 k = slab_tri(m, s, t);
    Point p[3];
    for (int n = 0; n < 3; n++) p[n] = slab_point(m, s, k[n]);
    float3 w[3];
    int3 e = edge_levels(f, i, mt->relief, p, w);
    if (behind(f, w, (mt->flags & M_TWO_SIDED) != 0)) return;
    int level = max(e.x, max(e.y, e.z)), more = max(level - 3, 0), parts = 1 << 2 * more;
    float3 mid = (w[0] + w[1] + w[2]) / 3;
    float r = max(length(w[0] - mid), max(length(w[1] - mid), length(w[2] - mid))) / (1 << more) + mt->relief;
    uint q = Q_PATCH + (second() ? 1 : 0), before = second() ? pc.w->l->q[Q_PATCH].n : 0, drawn = 0;
    for (int part = 0; part < parts; part++) {
        int2 g = grid_corner(part, 0) + grid_corner(part, 1) + grid_corner(part, 2);
        float3 b = float3(3 * (1 << more) - g.x, g.x - g.y, g.y) / (3 * (1 << more));
        float3 c = w[0] * b.x + w[1] * b.y + w[2] * b.z;
        if (!in_frustum(c, r)) continue;
        if (second() && occluded(c, r, false)) continue;
        uint at;
        InterlockedAdd(pc.w->l->q[q].n, 1, at);
        if (at + before >= pc.w->max_patches) continue;
        InterlockedMax(pc.w->l->q[q].x, min(at + 1, WIDE));
        InterlockedMax(pc.w->l->q[q].y, at / WIDE + 1);
        pc.w->visible[pc.w->max_clusters + before + at] = pack_patch(v, t, level, part);
        drawn += 1u << 2 * min(level, 3);
    }
    InterlockedAdd(pc.w->l->q[Q_TRIS].n, drawn);
}
[shader("compute")] [numthreads(64, 1, 1)]
void dice(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint q = Q_DICE + (second() ? 1 : 0), k = queue_index(g), first = second() ? pc.w->l->q[Q_DICE].n : 0;
    if (k >= pc.w->l->q[q].n || k + first >= pc.w->max_dice) return;
    uint2 v = pc.w->dice[k + first];
    Instance* i = pc.f->instances + thing_of(v);
    Mesh* m = pc.f->meshes + i->mesh;
    Slab s = slab(pc.f, m, v.y);
    for (uint n = t; n < (s.c.counts >> 8 & 0xff); n += 64) dice_tri(v, i, m, s, n);
}

struct Bump {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float3 world: WORLD;
    [[vk::location(2)]] float3 local: LOCAL;
};
[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_patch(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Bump, 45> verts,
    out OutputIndices<uint3, 64> tris, out OutputPrimitives<Prim, 64> prims) {
    uint k = g.y * WIDE + g.x, first = pc.w->l->q[Q_PATCH].n;
    bool late = (pc.phase & 1) != 0;
    uint count = late ? pc.w->l->q[Q_PATCH + 1].n : first;
    if (k >= count || (k += late ? first : 0) >= pc.w->max_patches) {
        SetMeshOutputCounts(0, 0);
        return;
    }
    k += pc.w->max_clusters;
    Shard p = open_patch(pc.f, pc.w->visible[k]);
    uint nt = uint(p.n * p.n);
    SetMeshOutputCounts(uint((p.n + 1) * (p.n + 2) / 2), nt);
    if (t < uint((p.n + 1) * (p.n + 2) / 2)) {
        // Ecken Reihe für Reihe: vor Reihe r stehen r(r+1)/2
        int r = int((sqrt(8 * float(t) + 1) - 1) * .5 + 1e-4);
        float3 w, wp;
        Point c = patch_corner(p, int2(r, int(t) - r * (r + 1) / 2), w, wp);
        verts[t].pos = mul(pc.f->vp, float4(w, 1));
        verts[t].id = k;
        verts[t].world = w;
        verts[t].local = c.pos;
    }
    if (t < nt) {
        uint3 o;
        for (uint n = 0; n < 3; n++) {
            int2 c = grid_corner(t, n);
            o[n] = uint(c.x * (c.x + 1) / 2 + c.y);
        }
        tris[t] = o;
        prims[t].tri = t;
    }
}
[shader("fragment")]
uint fs_patch(Bump v, uint tri: SV_PrimitiveID, bool front: SV_IsFrontFace): SV_Target0 {
    Frame* f = pc.f;
    uint2 c = pc.w->visible[v.id];
    Instance* i = f->instances + thing_of(c);
    bool weg = i->dissolve > 0 && fbm3(v.local * 26, 4) * 1.15 < i->dissolve;
    bool both = (f->materials[i->materials[slab(f, f->meshes + i->mesh, c.y & 0x80ffffff).c.counts >> 16]].flags
        & M_TWO_SIDED) != 0;
    if ((i->flags & I_HOLES) != 0 && see_through(f, i, both, v.world, v.pos.xy, front)) weg = true;
    if (level_hides(patch_state(f, c), dither(f, v.pos.xy))) weg = true;
    if (weg) discard;
    return (v.id << 7 | tri) + 1;
}
