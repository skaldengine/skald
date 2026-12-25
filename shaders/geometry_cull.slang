// Auswahl der einzelnen Cluster, die der Baum übrig lässt: passt die Stufe, ist er im Blickfeld, zugewandt, unverdeckt?
#pragma once
#include "cluster_grow.slang"
#include "geometry_tree.slang"

/// Blendet der Cluster gerade zwischen zwei Stufen? Bei Halmen und Blättern heißt der Zustand etwas anderes
bool is_fading(Cluster c, uint2 v) { return c.grow == 0 && level_of(v) != 0; }
/// Muss der Fragment-Shader Pixel verwerfen können?
bool is_cut(InstanceView i, Cluster c, uint2 v) {
    if (is_fading(c, v)) return true;
    if ((i.flags & (I_CUT | I_HOLES)) != I_CUT) return (i.flags & I_HOLES) != 0;
    return (here().materials[i.materials[c.counts >> 16]].flags & (M_CUT | M_PIERCED)) != 0;
}
#ifdef RASTER
#include "raster_emit.slang"
#else
#include "geometry_emit.slang"
#endif

/// Zustand, in dem der Cluster zu zeichnen ist, NONE = gar nicht. Gröbere Cluster gelten auch, solange die feineren
/// nicht da sind. Die Gruppe selbst hat `judge` schon geprüft, siehe `follow`
uint right_level(InstanceView i, MeshView m, Cluster c, uint2 v) {
    // Ohne feinere Fassung bleibt hier NONE
    uint page = c.child == FINEST || c.child == HERE ? c.child : page_entry(m.page_first + c.child);
    if (c.grow != 0) {
        float own = err_px(i, c.lod_sphere, c.lod_error), next = 511.0 / float(max(v.x >> 23, 1u));
        if (next <= 1 || own > 1 && page != NONE) return NONE;
        if ((c.grow & (GROW_CARDS | GROW_BLADES)) == 0 || (here().tests & T_JUMP) != 0) return 0;
        return uint(growth(own, next) * 255 + .5);
    }
    // Figuren sind immer ganz da
    uint there = given(i.skinned) ? AT_BOTH : page_ends(page);
    uint finer = there == 0 ? 0 : too_coarse(i, c.lod_sphere, c.lod_error) & there;
    uint ends = v.x >> 21 & 3 & ~finer;
    return ends == 0 ? NONE : fade_state(here(), ends);
}
/// Gemessen im Modell, mal seine Größe: Ein flach gedrückter Stein dreht seine Normalen anders als seine Ecken
bool turned_away(InstanceView i, Cluster c, float3 at, float r) {
    if ((here().materials[i.materials[c.counts >> 16]].flags & M_TWO_SIDED) != 0) return false;
    int4 q = (int4(uint4(c.cone, c.cone >> 8, c.cone >> 16, c.cone >> 24) & 255) ^ 128) - 128;
    // 127 = keine gemeinsame Richtung. Achse wäre dann 0 und der Vergleich mit NaN je nach Treiber verschieden.
    float3 ax = normalize(float3(.00001, 0, 0) + float3(q.xyz)), w = at - here().cam;
    float3 r0 = cross(i.m1.xyz, i.m2.xyz), r1 = cross(i.m2.xyz, i.m0.xyz), r2 = cross(i.m0.xyz, i.m1.xyz);
    float det = dot(i.m0.xyz, r0);
    if (q.w >= 127 || abs(det) < 1e-20) return false;
    float3 v = (r0 * w.x + r1 * w.y + r2 * w.z) * (i.scale / det);
    return dot(v, ax) >= q.w / 127.0 * length(v) + r;
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_clusters(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(count_of(Q_CLUSTERS + (second() ? 1 : 0)), cluster_room())) return;
    uint2 v = cluster_entry(k);
    InstanceView i = instance(here(), thing_of(v));
    MeshView m = mesh(here(), i.mesh);
    Cluster c = slab(here(), m, v.y).c;
    uint state = right_level(i, m, c, v);
    if (state == NONE) return;
    v = level_pack(thing_of(v), v.y, state);
    // Glas zeichnen Strahlen, siehe glass.slang
    if ((i.flags & I_GLASS) != 0 && (here().materials[i.materials[c.counts >> 16]].flags & M_GLASS) != 0) return;
    float h = 0;
    if (!given(i.skinned)) {
        float3 at = obj_center(i, c.sphere);
        h = relief_at(i, c, at);
        float r = c.sphere.w * i.scale + slack(i, m) + h;
        if (!in_frustum(at, r)) return;
        if ((i.flags & (I_TERRAIN | I_WIND | I_MOVED)) == 0 && turned_away(i, c, at, r)) return;
        if (second() ? occluded(at, r, false) : was_hidden(i, c.sphere, r)) {
            if (!second()) {
                uint n = append(Q_RETRY, 1, 64);
                if (n < cluster_room()) put_retry(n, v);
            }
            return;
        }
    }
    emit(i, c, v, h > 0);
}

/// Zurückgestelltes noch einmal gegen die neue Tiefe prüfen
[shader("compute")] [numthreads(64, 1, 1)]
void cull_again(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(count_of(Q_RETRY), cluster_room())) return;
    uint2 v = retry_at(k);
    InstanceView i = instance(here(), thing_of(v));
    MeshView m = mesh(here(), i.mesh);
    Cluster c = slab(here(), m, v.y).c;
    float3 at = obj_center(i, c.sphere);
    float h = relief_at(i, c, at), r = c.sphere.w * i.scale + slack(i, m) + h;
    if (!occluded(at, r, false)) emit(i, c, v, h > 0);
}
