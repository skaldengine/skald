// Auswahl von oben nach unten: Dinge, dann die Knoten ihrer Bäume, dann Gruppen von Clustern. Was im letzten Bild
// verdeckt war, kommt auf eine Liste und wird im zweiten Durchgang gegen die neue Tiefe geprüft.
#pragma once
#include "geometry_test.slang"

[shader("compute")] [numthreads(1, 1, 1)]
void reset(uint3 id: SV_DispatchThreadID) {
    for (int k = 0; k < 40; k++) {
        Queue q = { 0, 0, 1, 0 };
        pc.w->l->q[k] = q;
    }
}

uint queue_index(uint3 g) { return g.y * WIDE + g.x; }
bool second() { return (pc.phase & 1) != 0; }

/// Was mit einem Knoten geschieht
static const uint GONE = 0, DOWN = 1, DRAW = 2, LATER = 3;

/// Seite der Gruppe anfordern oder als benutzt melden. Liefert ihren Platz
uint page_slot(Mesh* m, uint page, float need) {
    if (page == HERE) return HERE;
    Pages* p = pc.f->pages;
    uint id = m->page_first + page, old;
    InterlockedMax(p->feed[id], asuint(max(need, 1e-3)), old);
    if (old == 0) {
        uint at;
        InterlockedAdd(pc.w->l->q[Q_PAGES].n, 1, at);
        p->asked[at] = id;
        InterlockedMax(pc.w->l->q[Q_PAGES].x, min(at / 64 + 1, WIDE));
        InterlockedMax(pc.w->l->q[Q_PAGES].y, at / 64 / WIDE + 1);
    }
    return p->table[id];
}

/// `known`: Der Knoten war schon an der Reihe, nur die Verdeckung ist noch offen
uint judge(Instance* i, Mesh* m, Node* n, bool known, out uint slot, out float need) {
    slot = HERE;
    need = 1e6;
    if (i->skinned != nullptr) {
        if (n->error <= i->lod_error) return GONE;
    } else if (n->error < 1e29) {
        need = err_px(i, n->lod_sphere, n->error);
        if (need <= 1) return GONE;
    }
    float3 c = obj_center(i, n->sphere);
    float r = n->sphere.w * i->scale + slack(i, m);
    if (!known && !in_frustum(c, r)) return GONE;
    if (!second()) {
        if (was_hidden(i, n->sphere, r)) return LATER;
    } else if (i->skinned == nullptr && occluded(c, r, false))
        return GONE;
    if ((n->count & GROUP) == 0) return DOWN;
    slot = page_slot(m, n->page, need);
    // Fehlt die Seite, zeichnen sich die gröberen Cluster darüber
    return slot == NONE ? GONE : DRAW;
}

/// Urteil ausführen. `level`: Schlange für Knoten, die weiter hinab führen
/// `need`: Fehler der gröberen Stufe in Bildpunkten. Ihr Kehrwert fährt über dem Ding mit
void follow(uint what, uint thing, uint node, Node* n, uint slot, float need, uint level) {
    if (what == DOWN) {
        uint at = append(Q_NODES + level, 1, 1);
        if (at < pc.w->max_nodes) pc.w->nodes[level & 1][at] = uint2(thing, node);
    }
    if (what == LATER) {
        uint at = append(Q_LATE_NODES, 1, 64);
        if (at < pc.w->max_nodes) pc.w->late_nodes[at] = uint2(thing, node);
    }
    if (what == DRAW) {
        uint count = n->count & ~GROUP, at = append(Q_CLUSTERS + (second() ? 1 : 0), count, 64);
        uint first = (slot == HERE ? ROOT : slot << 8) + n->first;
        for (uint k = 0; k < count && at + k < pc.w->max_clusters; k++)
            pc.w->clusters[at + k] = uint2(thing | uint(511 / max(need, 1)) << 23, first + k);
    }
}

/// Ganze Dinge: Sie beginnen an der Wurzel ihres Baums
[shader("compute")] [numthreads(64, 1, 1)]
void cull_things(uint3 id: SV_DispatchThreadID, uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (second()) {
        if (k >= min(pc.w->l->q[Q_LATE_THINGS].n, pc.w->max_nodes)) return;
        k = pc.w->late_things[k];
    } else if (k >= pc.f->instance_count)
        return;
    Instance* i = pc.f->instances + k;
    Mesh* m = pc.f->meshes + i->mesh;
    if (m->node_count == 0 || (i->flags & (I_UNSEEN | I_CLEAR)) != 0) return;
    float3 c = obj_center(i, m->sphere);
    float r = m->sphere.w * i->scale + slack(i, m);
    if (second() ? occluded(c, r, false) : !in_frustum(c, r)) return;
    bool later = !second() && was_hidden(i, m->sphere, r);
    if (later) {
        uint at = append(Q_LATE_THINGS, 1, 64);
        if (at < pc.w->max_nodes) pc.w->late_things[at] = k;
    } else {
        uint level = second() ? 8 : 0, at = append(Q_NODES + level, 1, 1);
        if (at < pc.w->max_nodes) pc.w->nodes[0][at] = uint2(k, 0);
    }
}

/// Kinder eines Knotens
[shader("compute")] [numthreads(32, 1, 1)]
void cull_nodes(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g);
    if (k >= min(pc.w->l->q[Q_NODES + pc.level].n, pc.w->max_nodes)) return;
    uint2 w = pc.w->nodes[pc.level & 1][k];
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    Node* n = m->nodes + w.y;
    if (t >= n->count) return;
    uint kid = n->first + t, slot;
    Node* c = m->nodes + kid;
    float need;
    uint what = judge(i, m, c, false, slot, need);
    follow(what, w.x, kid, c, slot, need, pc.level + 1);
}

/// Im ersten Durchgang Verdecktes: gegen die neue Tiefe
[shader("compute")] [numthreads(64, 1, 1)]
void cull_late(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_LATE_NODES].n, pc.w->max_nodes)) return;
    uint2 w = pc.w->late_nodes[k];
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    Node* n = m->nodes + w.y;
    uint slot;
    float need;
    uint what = judge(i, m, n, true, slot, need);
    follow(what, w.x, w.y, n, slot, need, 8);
}

/// Benötigte Seiten für die CPU zusammentragen und den Merkzettel leeren
[shader("compute")] [numthreads(64, 1, 1)]
void gather(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= pc.w->l->q[Q_PAGES].n) return;
    uint id = pc.f->pages->asked[k];
    if (k < pc.w->max_answer) pc.w->answer[k] = uint2(id, pc.f->pages->feed[id]);
    pc.f->pages->feed[id] = 0;
}
