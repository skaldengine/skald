// Ausgeschnittene Cluster von vorn nach hinten: Was ein nahes Blatt schon verdeckt, muss niemand mehr aus seiner Textur
// ausschneiden. Gezählt wird beim Auswählen (geometry_cull.slang), hier bekommt jedes Fach seinen Anfang und jeder
// Cluster seinen Platz. Innerhalb eines Fachs bleibt die Reihenfolge offen.
#pragma once
#include "geometry_cull.slang"

[shader("compute")] [numthreads(1, 1, 1)]
void order_begin(uint3 id: SV_DispatchThreadID) {
    Lists* l = pc.w->l;
    uint sum = 0;
    for (int b = 0; b < 64; b++) {
        uint n = l->bins[b];
        l->starts[b] = sum;
        l->bins[b] = 0; // ab hier: wie viele schon ihren Platz haben
        sum += n;
    }
}
[shader("compute")] [numthreads(64, 1, 1)]
void order_place(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_ORDER].n, pc.w->max_nodes)) return;
    uint bin = pc.w->nodes[1][k].x, at;
    InterlockedAdd(pc.w->l->bins[bin], 1, at);
    at += pc.w->l->starts[bin];
    // Dieselben Plätze wie in emit_to()
    uint last = pc.w->max_clusters - 1;
    if (at < last + 1 - pc.w->max_solid) pc.w->visible[last - at] = pc.w->nodes[0][k];
}
