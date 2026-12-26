#pragma once

float relief_at(InstanceView i, Cluster c, float3 at) { return 0; }

void emit(InstanceView i, Cluster c, uint2 v, bool raised) {
    bool cut = is_cut(i, c, v);
    uint tris = c.counts >> 8 & 0xff;
    bool few = !cut && tris * 3 <= FEW_CORNERS;
    uint q = few ? Q_FEW : cut ? Q_CUT : Q_SOLID, at = append(q + (second() ? 1 : 0), 1, 1);
    if (second()) at += count_of(q);
    if (at < room_for(q)) put_visible(few ? CLUSTERS + at : cut ? CLUSTERS - 1 - at : at, v);
    append(Q_TRIS, tris, 1);
    if (is_fading(c, v) && level_of(v) >= LEAVING) append(Q_LEAVING, 1, 1);
}
