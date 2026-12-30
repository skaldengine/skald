#define RASTER
#include "raster_shadow_lists.slang"

uint2 pair(uint first, uint k) { return uint2(word(first + k * 2), word(first + k * 2 + 1)); }
void put_pair(uint first, uint k, uint2 v) {
    set_word(first + k * 2, v.x);
    set_word(first + k * 2 + 1, v.y);
}
uint at_nodes(uint level) { return COUNTERS + (level & 1) * NODES * 2; }
void add_node(uint level, uint2 v) {
    uint at = add_word(S_NODES + level, 1);
    if (at < NODES) put_pair(at_nodes(level), at, v);
}

[shader("compute")] [numthreads(64, 1, 1)]
void reset_shadows(uint3 id: SV_DispatchThreadID) {
    set_word(id.x, 0);
    if (pc.level == 0) set_ask(id.x, 0);
}

[shader("compute")] [numthreads(64, 1, 1)]
void seed_shadows(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count) return;
    uint s = pc.seeds[id.x];
    InstanceView i = instance(here(), s & THINGS);
    if (mesh(here(), i.mesh).node_count > 0) add_node(0, uint2(s, 0));
}

[shader("compute")] [numthreads(1, 1, 1)]
void order_shadows(uint3 id: SV_DispatchThreadID) {
    uint q = pc.level + id.x, n = word(q);
    if (q >= S_SOLID) {
        put_order(q, uint4(CORNERS, min(n, q < S_CUT ? SOLID : ROOM - SOLID), 0, 0));
        return;
    }
    uint groups = q == S_CLUSTERS ? (min(n, CLUSTERS) + 63) / 64 : min(n, NODES);
    put_order(q, uint4(min(groups, WIDE), (groups + WIDE - 1) / WIDE, 1, 0));
}

bool meets(View<Sight> s, float3 at, float r) {
    if (s.to_light.w > 0 && length(at - s.to_light.xyz) - r > s.to_light.w) return false;
    for (uint k = 0; k < 5; k++)
        if (dot(s.sides[k].xyz, at) + s.sides[k].w < -r) return false;
    return true;
}
float off(View<Sight> s, InstanceView i, float4 sphere, float err) {
    if (given(i.skinned)) return err > max(max(i.lod_error, i.lod_bias), s.texel / i.scale) ? 2 : 0;
    float size = s.texel;
    if (s.spread > 0) {
        float d = length(xform(i.m0, i.m1, i.m2, sphere.xyz) - s.mid) - sphere.w * i.scale;
        size += s.spread * max(d - s.reach, 0);
    }
    return err * i.scale * i.lod_bias / size;
}
bool is_there(uint entry) { return entry == HERE || entry != NONE && (entry & 0x80000000) == 0; }
uint page_slot(MeshView m, uint page, float need) {
    if (page == HERE) return HERE;
    uint id = m.page_first + page;
    if (id < PAGES && raise_ask(AT_FEED + id, asuint(max(need, 1e-3))) == 0)
        set_ask(AT_ASKED + add_ask(Q_PAGES, 1), id);
    return page_entry(id);
}

[shader("compute")] [numthreads(32, 1, 1)]
void follow_shadows(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = g.y * WIDE + g.x;
    if (k >= min(word(S_NODES + pc.level), NODES)) return;
    uint2 w = pair(at_nodes(pc.level), k);
    InstanceView i = instance(here(), w.x & THINGS);
    MeshView m = mesh(here(), i.mesh);
    NodeView n = view(m.nodes, w.y);
    if (t >= n.count) return;
    uint kid = n.first + t;
    NodeView c = view(m.nodes, kid);
    View<Sight> s = sight(sight_of(w.x));
    float next = 1e6;
    if (c.error < 1e29) next = off(s, i, c.lod_sphere, c.error);
    if (next <= 1) return;
    if (!given(i.skinned) && !meets(s, obj_center(i, c.sphere), c.sphere.w * i.scale)) return;
    if ((c.count & GROUP) == 0) {
        if (pc.level < 7) add_node(pc.level + 1, uint2(w.x, kid));
        return;
    }
    uint entry = page_slot(m, c.page, next);
    if (!is_there(entry)) return;
    uint count = c.count & ~GROUP, at = add_word(S_CLUSTERS, count);
    uint first = (entry == HERE ? ROOT : (entry & 0xffff) << 8) + c.first;
    for (uint q = 0; q < count && at + q < CLUSTERS; q++)
        put_pair(AT_CLUSTERS, at + q, uint2(w.x | uint(255 / next) << 24, first + q));
}

static const uint LEFT_OUT = 256;
uint state_of(View<Sight> s, InstanceView i, MeshView m, Cluster c, uint packed) {
    float own = off(s, i, c.lod_sphere, c.lod_error);
    uint page = c.child == FINEST || c.child == HERE ? c.child : page_entry(m.page_first + c.child);
    if (c.grow == 0) return own > 1 && (given(i.skinned) || is_there(page)) ? LEFT_OUT : 0;
    if (own > 1 && page != NONE) return LEFT_OUT;
    if ((c.grow & (GROW_CARDS | GROW_BLADES)) == 0) return 0;
    return uint(growth(own, 255.0 / float(max(packed, 1u))) * 255 + .5);
}

[shader("compute")] [numthreads(64, 1, 1)]
void pick_shadows(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = (g.y * WIDE + g.x) * 64 + t;
    if (k >= min(word(S_CLUSTERS), CLUSTERS)) return;
    uint2 v = pair(AT_CLUSTERS, k);
    uint nr = sight_of(v.x);
    View<Sight> s = sight(nr);
    InstanceView i = instance(here(), v.x & THINGS);
    MeshView m = mesh(here(), i.mesh);
    Cluster c = slab(here(), m, v.y).c;
    uint state = state_of(s, i, m, c, v.x >> 24);
    if (state == LEFT_OUT) return;
    if (!given(i.skinned) && !meets(s, obj_center(i, c.sphere), c.sphere.w * i.scale)) return;
    bool cut = i.dissolve != 0 && (i.flags & I_SHEER) == 0;
    if ((i.flags & (I_GLASS | I_CUT)) != 0) {
        uint flags = view(here().materials, i.materials[c.counts >> 16]).flags;
        if ((i.flags & I_GLASS) != 0 && (flags & M_GLASS) != 0) return;
        if ((flags & M_CUT) != 0) cut = true;
    }
    uint at = add_word((cut ? S_CUT : S_SOLID) + nr, 1);
    if (at < (cut ? ROOM - SOLID : SOLID))
        put_visible(room_at(nr, cut, at), uint2(v.x & 0xffffff | state << 24, v.y));
    add_word(S_TRIS + nr, c.counts >> 8 & 0xff);
}
