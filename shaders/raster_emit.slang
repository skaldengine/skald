#pragma once

float relief_at(InstanceView i, Cluster c, float3 at) { return 0; }

void emit(InstanceView i, Cluster c, uint2 v, bool raised) {
    bool cut = is_cut(i, c, v);
    uint q = cut ? Q_CUT : Q_SOLID, at = append(q + (second() ? 1 : 0), 1, 1);
    if (second()) at += count_of(q);
    if (at < (cut ? CLUSTERS - SOLID : SOLID)) put_visible(cut ? CLUSTERS - 1 - at : at, v);
    append(Q_TRIS, c.counts >> 8 & 0xff, 1);
    if (is_fading(c, v) && level_of(v) >= LEAVING) append(Q_LEAVING, 1, 1);
}
