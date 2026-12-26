#define RASTER
#include "geometry_cull.slang"

[shader("compute")] [numthreads(64, 1, 1)]
void reset(uint3 id: SV_DispatchThreadID) {
    set_word(id.x, 0);
}

uint page_slot(MeshView m, uint page, float need) {
    if (page == HERE) return HERE;
    uint id = m.page_first + page;
    if (id < PAGES && raise_word(AT_FEED + id, asuint(max(need, 1e-3))) == 0)
        set_word(AT_ASKED + append(Q_PAGES, 1, 64), id);
    return page_entry(id);
}

uint room_of(uint q) {
    if (q < Q_CLUSTERS || q == Q_LATE_NODES || q == Q_LATE_THINGS) return NODES;
    return q == Q_PAGES ? PAGES : CLUSTERS;
}

[shader("compute")] [numthreads(1, 1, 1)]
void make_order(uint3 id: SV_DispatchThreadID) {
    uint q = pc.level + id.x;
    if (pc.level == Q_SOLID && q >= Q_RETRY) q += Q_FEW - Q_RETRY;
    uint n = count_of(q);
    if (q >= Q_SOLID && q < Q_RETRY || q >= Q_FEW) {
        uint first = q & ~1u, room = room_for(first);
        uint before = q == first ? 0 : min(count_of(first), room);
        put_order(q, uint4(first == Q_FEW ? FEW_CORNERS : CORNERS, min(n, room - before), 0, 0));
        return;
    }
    uint per = q < Q_CLUSTERS ? 1 : 64, groups = (min(n, room_of(q)) + per - 1) / per;
    put_order(q, uint4(min(groups, WIDE), (groups + WIDE - 1) / WIDE, 1, 0));
}

[shader("compute")] [numthreads(64, 1, 1)]
void gather(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(count_of(Q_PAGES), PAGES)) return;
    uint id = word(AT_ASKED + k);
    if (k < ANSWERS) put_pair(AT_ANSWERS, k, uint2(id, word(AT_FEED + id)));
    set_word(AT_FEED + id, 0);
}
