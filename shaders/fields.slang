// Felder: aus Millionen Kopien die sichtbaren heraussuchen. Nur sie bekommen eine Zeile in der Instanztabelle, danach
// behandelt sie jeder wie ein gewöhnliches Ding.
#pragma once
#include "geometry_test.slang"

/// Kleiner im Bild ist nichts mehr zu sehen
static const float TINY = .35;

/// Im letzten Bild verdeckt? Nichts davon bewegt sich
bool hid(float3 c, float r) { return pc.f->reset == 0 && occluded(c, r, true); }

/// Blöcke des Felds pc.level
[shader("compute")] [numthreads(64, 1, 1)]
void cull_blocks(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    Field* f = pc.w->fields + pc.level;
    uint k = (g.y * WIDE + g.x) * 64 + t;
    if (k >= f->block_count) return;
    float4 b = f->blocks[k];
    if (!in_frustum(b.xyz, b.w + .25)) return;
    float d = length(b.xyz - pc.f->cam) - b.w;
    if (f->far > 0 && d > f->far) return;
    uint at = append(Q_BLOCKS, 1, 1);
    if (at < pc.w->max_nodes) pc.w->blocks[at] = uint2(pc.level, k);
}

/// Zeile für eine Kopie. `shrink`: kurz vor ihrer Grenze wird sie kleiner, sonst spränge sie ins Bild
void grow(uint row, Field* f, Seed s, Kind kind, float v, float shrink) {
    float4 q = normalize(float4(int4(s.rot[0], s.rot[1], s.rot[2], s.rot[3])));
    float size = s.scale * shrink;
    float3 x = q.xyz * 2, xx = q.xyz * x, w = q.w * x;
    float xy = q.x * x.y, xz = q.x * x.z, yz = q.y * x.z;
    Instance i;
    i.m0 = float4(float3(1 - xx.y - xx.z, xy - w.z, xz + w.y) * size, s.pos.x);
    i.m1 = float4(float3(xy + w.z, 1 - xx.x - xx.z, yz - w.x) * size, s.pos.y);
    i.m2 = float4(float3(xz - w.y, yz + w.x, 1 - xx.x - xx.y) * size, s.pos.z);
    i.p0 = i.m0;
    i.p1 = i.m1;
    i.p2 = i.m2;
    i.skinned = nullptr;
    i.mesh = kind.mesh;
    i.flags = kind.flags;
    Mesh* m = pc.f->meshes + kind.mesh;
    float near = length(xform(i.m0, i.m1, i.m2, m->sphere.xyz) - pc.f->cam) - m->sphere.w * size;
    if (pc.f->see_through > 0 && near < max(pc.f->see_through, 6)) i.flags |= I_HOLES;
    i.scale = size;
    i.snow = max(f->snow * (.55 + .6 * v), f->least);
    i.glow = 1;
    i.variation = v;
    i.tint = float4(1, 1, 1, 0);
    i.lod_bias = kind.lod_bias;
    i.dissolve = 0;
    i.materials = m->materials;
    i.origin = 0;
    i.rt_first = 0;
    i.lod_error = 0;
    i.wet = 0;
    i.face = nullptr;
    i.decals = nullptr;
    i.rays = nullptr;
    i.channels = 1;
    i.dirt = 0;
    i.scars = 0;
    i.own = 0;
    i.reach = kind.reach;
    pc.f->instances[row] = i;
}

/// `late`: Im ersten Durchgang war sie verdeckt, nur das ist noch offen
void look(uint2 id, bool late) {
    Field* f = pc.w->fields + id.x;
    Seed s = f->seeds[id.y];
    Kind kind = f->kinds[s.kind];
    if (kind.mesh == NONE) return;
    Mesh* m = pc.f->meshes + kind.mesh;
    // Verborgenes hat eine negative Größe
    if (m->node_count == 0 || s.scale <= 0 || (kind.flags & I_CLEAR) != 0) return;
    float v = float(s.variation) / 65535, d = length(s.pos - pc.f->cam), shrink = 1;
    float gone = f->far > 0 ? d / (f->far * (.4 + .6 * v) * (1 - f->fewer * .45)) : 0;
    if (gone >= 1) return;
    if (gone > .8 && f->rt == 0) shrink = (1 - gone) * 5;
    if (f->fewer > 0) {
        // Schwache Karten: Weiter weg schrumpfen erst die einen, dann die anderen
        float luck = float(id.y * 0x9E3779B1 >> 16) / 65536;
        shrink *= saturate((1 - f->fewer * saturate((d - 7) / 12) - luck) * 9);
        if (shrink <= 0) return;
    }
    // Hülle ohne Drehung: Kugel um den Ursprung, in der die des Netzes liegt
    float4 q = normalize(float4(int4(s.rot[0], s.rot[1], s.rot[2], s.rot[3])));
    float3 o = m->sphere.xyz, c = s.pos + (o + 2 * cross(q.xyz, cross(q.xyz, o) + q.w * o)) * s.scale * shrink;
    float r = m->sphere.w * s.scale * shrink + ((kind.flags & I_WIND) != 0 ? .25 : 0);
#ifdef OWN_ROOM
    r += kind.reach;
#endif
    if (!late) {
        if (!in_frustum(c, r)) return;
        if (m->sphere.w * s.scale * pc.f->lod_px < TINY * d) return;
    }
    bool hidden = late ? occluded(c, r, false) : hid(c, r);
    if (!late && hidden) {
        uint at = append(Q_LATE_SEEDS, 1, 64);
        if (at < pc.w->max_late) pc.w->late_seeds[at] = id;
    }
    if (!hidden) {
        uint at = append(Q_ROWS, 1, 1);
        if (at < pc.w->max_rows) {
            uint row = pc.w->first_row + at;
            grow(row, f, s, kind, v, shrink);
            uint level = late ? 8 : 0, n = append(Q_NODES + level, 1, 1);
            if (n < pc.w->max_nodes) pc.w->nodes[0][n] = uint2(row, 0);
        }
    }
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = g.y * WIDE + g.x;
    if (k >= min(pc.w->l->q[Q_BLOCKS].n, pc.w->max_nodes)) return;
    uint2 b = pc.w->blocks[k];
    uint s = b.y * 64 + t;
    if (s < (pc.w->fields + b.x)->count) look(uint2(b.x, s), false);
}
[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds_late(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = (g.y * WIDE + g.x) * 64 + t;
    if (k < min(pc.w->l->q[Q_LATE_SEEDS].n, pc.w->max_late)) look(pc.w->late_seeds[k], true);
}
