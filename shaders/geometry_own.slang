// Bildpunkte, deren Material ein Shader des Spiels ausrechnet, auf einer Liste. Äste mit Schnee liegen zwischen Nadeln
// ohne: Ginge resolve_own über die Fläche, wäre in jeder Kachel nur ein Teil der Rechenbahnen beschäftigt, und die
// Karte rechnete so lange, als wären es alle. In jeder Kachel steht Gleiches beieinander, damit wenige Bahnen auf den
// Shader eines anderen Materials warten.
#pragma once
#include "geometry_resolve.slang"
#include "geometry_tree.slang"

groupshared uint MINE[64];
groupshared uint START;

/// Sein Material, um 1 höher. 0 = das macht ein anderer Durchgang
uint own_key(uint2 px) {
    if (any(px >= pc.size)) return 0;
    uint n = TU[pc.vis].Load(int3(px, 0)), at = (n - 1) >> 7;
    if (n == 0 || at >= pc.w->max_clusters + pc.w->max_patches) return 0;
    uint2 c = pc.w->visible[at];
    Instance* i = pc.f->instances + thing_of(c);
    if ((i->flags & (I_LAND | I_OWN)) != I_OWN) return 0;
    c.x = thing_of(c);
    Cluster k;
    if (at >= pc.w->max_clusters)
        k = open_patch(pc.f, pc.w->visible[at]).s.c;
    else
        k = slab_drawn(pc.f, pc.f->meshes + i->mesh, pc.w->visible[at]).c;
    return owned(i, k) ? i->materials[k.counts >> 16] + 1 : 0;
}
[shader("compute")] [numthreads(8, 8, 1)]
void own_gather(uint3 id: SV_DispatchThreadID, uint t: SV_GroupIndex) {
    uint key = own_key(id.xy);
    MINE[t] = key;
    GroupMemoryBarrierWithGroupSync();
    if (t == 0) {
        uint n = 0, at = 0;
        for (uint k = 0; k < 64; k++) n += uint(MINE[k] != 0);
        if (n > 0) {
            Queue* q = &pc.w->l->q[Q_OWN];
            InterlockedAdd(q->n, n, at);
            uint g = (at + n + 63) / 64;
            InterlockedMax(q->x, min(g, WIDE));
            InterlockedMax(q->y, (g - 1) / WIDE + 1);
        }
        START = at;
    }
    GroupMemoryBarrierWithGroupSync();
    if (key == 0) return;
    uint before = 0;
    for (uint k = 0; k < 64; k++) {
        uint o = MINE[k];
        before += uint(o != 0 && (o < key || o == key && k < t));
    }
    pc.w->own_px[START + before] = id.x | id.y << 16;
}
/// Der `t`-te Bildpunkt der Gruppe `g` aus der Liste
void own_pixel(uint3 g, uint t) {
    uint k = queue_index(g) * 64 + t;
    if (k >= pc.w->l->q[Q_OWN].n) return;
    uint p = pc.w->own_px[k];
    pixel(uint3(p & 0xffff, p >> 16, 0));
}
