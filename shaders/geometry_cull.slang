// Auswahl der einzelnen Cluster, die der Baum übrig lässt: passt die Stufe, ist er im Blickfeld, zugewandt, unverdeckt?
#pragma once
#include "cluster_grow.slang"
#include "geometry_tree.slang"
#include "material_pixel.slang"

/// Muss der Fragment-Shader Pixel verwerfen können?
bool is_cut(Instance* i, Cluster c) {
    if ((i->flags & (I_CUT | I_HOLES)) != I_CUT) return (i->flags & I_HOLES) != 0;
    return (pc.f->materials[i->materials[c.counts >> 16]].flags & (M_CUT | M_PIERCED)) != 0;
}
/// Zum Zeichnen vormerken. `cut` muss für die ganze Welle gleich sein, deshalb der Umweg über `emit`
void emit_to(uint2 v, uint tris, bool cut) {
    uint q = (cut ? Q_CUT : Q_SOLID), at = append(q + (second() ? 1 : 0), 1, 1);
    if (second()) at += pc.w->l->q[q].n;
    uint last = pc.w->max_clusters - 1;
    if (at < (cut ? last + 1 - pc.w->max_solid : pc.w->max_solid)) pc.w->visible[cut ? last - at : at] = v;
    uint n = WaveActiveSum(tris);
    if (WaveIsFirstLane()) InterlockedAdd(pc.w->l->q[Q_TRIS].n, n);
}
/// Steht hier so nah etwas heraus, dass es echte Geometrie braucht?
float relief_at(Instance* i, Cluster c, float3 at) {
    // Bei einer Landschaft stehen dort keine Materialien
    if (i->skinned != nullptr || (i->flags & I_LAND) != 0) return 0;
    float h = pc.f->materials[i->materials[c.counts >> 16]].relief;
    if (h <= 0) return 0;
    return length(at - pc.f->cam) - c.sphere.w * i->scale < relief_end(pc.f, h) ? h : 0;
}
void emit(uint2 v, uint tris, bool cut, bool raised) {
    if (raised) {
        uint at = append(Q_DICE + (second() ? 1 : 0), 1, 1);
        if (second()) at += pc.w->l->q[Q_DICE].n;
        if (at < pc.w->max_dice) pc.w->dice[at] = v;
    } else if (cut)
        emit_to(v, tris, true);
    else
        emit_to(v, tris, false);
}
/// Gröbere Cluster gelten auch, solange die feineren nicht da sind
bool right_level(Instance* i, Mesh* m, Cluster c) {
    if (i->skinned != nullptr) return c.lod_error <= i->lod_error && c.parent_error > i->lod_error;
    if (c.child == FINEST || err_px(i, c.lod_sphere, c.lod_error) <= 1) return true;
    return c.child != HERE && pc.f->pages->table[m->page_first + c.child] == NONE;
}
bool turned_away(Instance* i, Cluster c, float3 at, float r) {
    if ((pc.f->materials[i->materials[c.counts >> 16]].flags & M_TWO_SIDED) != 0) return false;
    int4 q = (int4(uint4(c.cone, c.cone >> 8, c.cone >> 16, c.cone >> 24) & 255) ^ 128) - 128;
    // 127 = keine gemeinsame Richtung. Achse wäre dann 0 und der Vergleich mit NaN je nach Treiber verschieden.
    float3 ax = normalize(float3(.00001, 0, 0)
        + float3(dot(i->m0.xyz, float3(q.xyz)), dot(i->m1.xyz, float3(q.xyz)), dot(i->m2.xyz, float3(q.xyz))));
    float3 v = at - pc.f->cam;
    return q.w < 127 && dot(v, ax) >= q.w / 127.0 * length(v) + r;
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_clusters(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_CLUSTERS + (second() ? 1 : 0)].n, pc.w->max_clusters)) return;
    uint2 v = pc.w->clusters[k];
    Instance* i = pc.f->instances + thing_of(v);
    Mesh* m = pc.f->meshes + i->mesh;
    Cluster c = slab(pc.f, m, v.y).c;
    if (!right_level(i, m, c)) return;
    float next = 511.0 / float(max(v.x >> 23, 1u));
    v = level_pack(thing_of(v), v.y, 0);
    if (c.grow != 0 && (pc.f->tests & T_JUMP) == 0) {
        float grown = growth(err_px(i, c.lod_sphere, c.lod_error), next);
        v = level_pack(v.x, v.y, uint(grown * 255 + .5));
    }
    // Glas zeichnen Strahlen, siehe glass.slang
    if ((i->flags & I_GLASS) != 0 && (pc.f->materials[i->materials[c.counts >> 16]].flags & M_GLASS) != 0) return;
    float h = 0;
    if (i->skinned == nullptr) {
        float3 at = obj_center(i, c.sphere);
        h = relief_at(i, c, at);
        float r = c.sphere.w * i->scale + slack(i, m) + h;
        if (!in_frustum(at, r)) return;
        if ((i->flags & (I_TERRAIN | I_WIND | I_MOVED)) == 0 && turned_away(i, c, at, r)) return;
        if (second() ? occluded(at, r, false) : was_hidden(i, c.sphere, r)) {
            if (!second()) {
                uint n = append(Q_RETRY, 1, 64);
                if (n < pc.w->max_clusters) pc.w->retry[n] = v;
            }
            return;
        }
    }
    emit(v, c.counts >> 8 & 0xff, is_cut(i, c), h > 0);
}

/// Zurückgestelltes noch einmal gegen die neue Tiefe prüfen
[shader("compute")] [numthreads(64, 1, 1)]
void cull_again(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_RETRY].n, pc.w->max_clusters)) return;
    uint2 v = pc.w->retry[k];
    Instance* i = pc.f->instances + thing_of(v);
    Mesh* m = pc.f->meshes + i->mesh;
    Cluster c = slab(pc.f, m, v.y).c;
    float3 at = obj_center(i, c.sphere);
    float h = relief_at(i, c, at), r = c.sphere.w * i->scale + slack(i, m) + h;
    if (!occluded(at, r, false)) emit(v, c.counts >> 8 & 0xff, is_cut(i, c), h > 0);
}
