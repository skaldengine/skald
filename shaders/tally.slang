#include "cluster.slang"
#include "geometry_shared.slang"

struct Push {
    Frame* f;
    uint4* lists;
    uint2* visible;
    uint* found;
    uint2 size;
    uint vis;
    uint clusters;
    uint solid;
    uint patches;
    uint portraits;
    uint meshes;
    uint materials;
    uint pad;
};
[[vk::push_constant]] Push pc;

static const uint ROW = 3;

uint both(uint q, uint room) { return min(pc.lists[q].w + pc.lists[q + 1].w, room); }
bool was_drawn(uint k) {
    if (k < pc.clusters) {
        uint last = pc.clusters - 1;
        return k < both(Q_SOLID, pc.solid) || last - k < both(Q_CUT, pc.clusters - pc.solid);
    }
    k -= pc.clusters;
    return k < pc.patches ? k < both(Q_PATCH, pc.patches) : k - pc.patches < both(Q_PORTRAIT, pc.portraits);
}
uint row_of(uint2 v) {
    Instance* i = pc.f->instances + thing_of(v);
    return (i->flags & I_LAND) != 0 ? pc.meshes : i->mesh;
}
Cluster cluster_of(uint2 v, bool whole) {
    Instance* i = pc.f->instances + thing_of(v);
    return slab(pc.f, pc.f->meshes + i->mesh, whole ? v.y : v.y & 0x80ffffff).c;
}
uint triangles_of(uint k, uint2 v) {
    if (k >= pc.clusters + pc.patches) return 2;
    if (k >= pc.clusters) return 1u << 2 * min(v.x >> 23, 3);
    return cluster_of(v, true).counts >> 8 & 0xff;
}

[shader("compute")] [numthreads(64, 1, 1)]
void tally_drawn(uint3 id: SV_DispatchThreadID) {
    uint k = id.x;
    if (k >= pc.clusters + pc.patches + pc.portraits || !was_drawn(k)) return;
    uint2 v = pc.visible[k];
    uint at = row_of(v) * ROW, n = triangles_of(k, v), was;
    InterlockedAdd(pc.found[at], n, was);
    InterlockedAdd(pc.found[at + 1], 1, was);
}

[shader("compute")] [numthreads(8, 8, 1)]
void tally_seen(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0)), at = (n - 1) >> 7, was;
    if (n == 0 || at >= pc.clusters + pc.patches + pc.portraits) return;
    uint2 v = pc.visible[at];
    uint row = row_of(v), look = pc.materials;
    InterlockedAdd(pc.found[row * ROW + 2], 1, was);
    if (at >= pc.clusters + pc.patches)
        look++;
    else if (row != pc.meshes)
        look = (pc.f->instances + thing_of(v))->materials[cluster_of(v, at < pc.clusters).counts >> 16];
    InterlockedAdd(pc.found[(pc.meshes + 1) * ROW + look], 1, was);
}
