#pragma once
#include "geometry_test.slang"
#include "seed_shape.slang"

bool hid(float3 c, float r) { return pc.f->reset == 0 && occluded(c, r, true); }

float room(Field* f, uint k) {
    float r = f->blocks[k].w;
    return (f->marks != nullptr && f->marks[k].x >= TALL ? r * 1.25 : r) + .25 + f->reach;
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_blocks(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    Field* f = pc.w->fields + pc.level;
    uint k = (g.y * WIDE + g.x) * 64 + t;
    if (k >= f->block_count) return;
    float4 b = f->blocks[k];
    float d = length(b.xyz - pc.f->cam) - b.w, r = room(f, k);
    if (!in_frustum(b.xyz, r)) return;
    if (f->far > 0 && d > f->far) return;
    if (f->marks != nullptr) {
        float far = f->marks[k].x;
        if (d > (far < 0 ? -far * f->limit.x : far * f->limit.y)) return;
    }
    if (hid(b.xyz, r)) {
        uint at = append(Q_LATE_BLOCKS, 1, 64);
        if (at < pc.w->max_nodes) pc.w->blocks[pc.w->max_nodes - 1 - at] = uint2(pc.level, k);
        return;
    }
    uint at = append(Q_BLOCKS, 1, 1);
    if (at < pc.w->max_nodes) pc.w->blocks[at] = uint2(pc.level, k);
}
[shader("compute")] [numthreads(64, 1, 1)]
void cull_blocks_late(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = (g.y * WIDE + g.x) * 64 + t, most = pc.w->max_nodes, late = min(pc.w->l->q[Q_LATE_BLOCKS].n, most);
    if (k >= late) return;
    uint2 id = pc.w->blocks[most - 1 - k];
    Field* f = pc.w->fields + id.x;
    if (occluded(f->blocks[id.y].xyz, room(f, id.y), false)) return;
    uint at = pc.w->l->q[Q_BLOCKS].n + append(Q_BLOCKS_AGAIN, 1, 1);
    if (at + late < most) pc.w->blocks[at] = id;
}

Copy rooted(Seed s) {
    int4 rot = int4(s.rot[0], s.rot[1], s.rot[2], s.rot[3]);
    return rooted(s.pos, s.scale, rot, s.kind, s.variation, s.paint);
}
Copy underway(Field* f, Walker w, float part) {
    Gait g = f->gaits[w.gait];
    float pose = frac(w.phase + w.pace * part + f->time * g.rate) * g.count;
    int turn = int(w.yaw[1]) - int(w.yaw[0]);
    turn -= 65536 * int(floor(float(turn) / 65536 + .5));
    float half_yaw = (float(int(w.yaw[0])) + turn * part) * (PI / 65536);
    Copy c;
    c.pos = lerp(w.a, w.b, part);
    c.scale = w.scale;
    c.girth = 1;
    c.rot = float4(0, sin(half_yaw), 0, cos(half_yaw));
    c.kind = g.first + min(uint(pose), g.count - 1);
    c.v = float(w.variation) / 65535;
    return c;
}
void grow(uint row, Field* f, Copy s, Copy old, Kind kind, float shrink, float flat_, float4 tint) {
    Instance i = grown(pc.f, f, s, old, kind, shrink, flat_, tint);
    if (kind.paint > 0) i.materials = f->paints + (kind.paint - 1);
    pc.f->instances[row] = i;
}

static const uint FIRST = 0, LATE = 1, AGAIN = 2;
void look(uint2 id, uint when) {
    Field* f = pc.w->fields + id.x;
    Copy s, old;
    float4 tint = float4(1, 1, 1, 0);
    if (f->walkers == nullptr) {
        Seed seed = f->seeds[id.y];
        tint = seed_tint(seed.paint);
        s = rooted(seed);
        old = s;
    } else {
        Walker w = f->walkers[id.y];
        s = underway(f, w, f->part);
        old = underway(f, w, f->was);
        if (w.tint != 0) tint = unpack_u8(w.tint);
    }
    Kind kind = f->kinds[s.kind];
    if (kind.mesh == NONE || s.scale <= 0 || (kind.flags & I_CLEAR) != 0) return;
    Mesh* m = pc.f->meshes + kind.mesh;
    if (m->node_count == 0) return;
    float d = length(s.pos - pc.f->cam), shrink;
    if (!stands(pc.f, f, kind, m->sphere.w, id.y, d, s, shrink)) return;
    float4 ball = seed_ball(s, kind, m->sphere, shrink);
    float3 c = ball.xyz;
    float r = ball.w;
#ifdef OWN_ROOM
    r += kind.reach;
#endif
    if (when != LATE && !in_frustum(c, r)) return;
    bool hidden = when == FIRST ? hid(c + old.pos - s.pos, r) : occluded(c, r, false);
    if (when == FIRST && hidden) {
        uint at = append(Q_LATE_SEEDS, 1, 64);
        if (at < pc.w->max_late) pc.w->late_seeds[at] = id;
    }
    if (!hidden) {
        uint at = append(Q_ROWS, 1, 1);
        if (at < pc.w->max_rows) {
            uint row = pc.w->first_row + at;
            float flat_ = 0;
            if (kind.sheet != NONE) {
                float px = 2 * m->sphere.w * s.scale * max(s.girth, 1) / (pixel_size(pc.f) * max(d, pc.f->near));
                flat_ = saturate((pc.w->far_px - px) / max(pc.w->far_px * .15, .001));
            }
            grow(row, f, s, old, kind, shrink, flat_, tint);
            if (flat_ < 1) {
                uint level = when == FIRST ? 0 : 8, n = append(Q_NODES + level, 1, 1);
                if (n < pc.w->max_nodes) pc.w->nodes[0][n] = uint2(row, 0);
            }
            if (flat_ > 0) {
                uint n = append(Q_PORTRAIT + (when == FIRST ? 0 : 1), 1, PORTRAIT_GROUP);
                if (when != FIRST) n += pc.w->l->q[Q_PORTRAIT].n;
                if (n < pc.w->max_portraits)
                    pc.w->visible[pc.w->max_clusters + pc.w->max_patches + n] = uint2(row, kind.sheet);
            }
        }
    }
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = g.y * WIDE + g.x;
    if (k >= min(pc.w->l->q[Q_BLOCKS].n, pc.w->max_nodes)) return;
    uint2 b = pc.w->blocks[k];
    uint s = b.y * 64 + t;
    if (s < (pc.w->fields + b.x)->count) look(uint2(b.x, s), FIRST);
}
[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds_again(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = g.y * WIDE + g.x, most = pc.w->max_nodes;
    uint at = pc.w->l->q[Q_BLOCKS].n + k;
    if (k >= pc.w->l->q[Q_BLOCKS_AGAIN].n || at + min(pc.w->l->q[Q_LATE_BLOCKS].n, most) >= most) return;
    uint2 b = pc.w->blocks[at];
    uint s = b.y * 64 + t;
    if (s < (pc.w->fields + b.x)->count) look(uint2(b.x, s), AGAIN);
}
[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds_late(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = (g.y * WIDE + g.x) * 64 + t;
    if (k < min(pc.w->l->q[Q_LATE_SEEDS].n, pc.w->max_late)) look(pc.w->late_seeds[k], LATE);
}
