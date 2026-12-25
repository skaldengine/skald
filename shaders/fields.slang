// Felder: aus Millionen Kopien die sichtbaren heraussuchen. Nur sie bekommen eine Zeile in der Instanztabelle, danach
// behandelt sie jeder wie ein gewöhnliches Ding.
#pragma once
#include "geometry_test.slang"

/// Kleiner im Bild ist nichts mehr zu sehen
static const float TINY = .35;
/// Arten, die man so weit sieht, lichten sich nach hinten. Gegenstück: crates/skald-render/src/fields/far.rs
static const float TALL = 1000;
/// So viele Sekunden wächst ein Block heran, der zu spät kam. Gegenstück: fields/meadow.rs
static const float GROW = .6;

/// Im letzten Bild verdeckt, dort, wo es damals stand?
bool hid(float3 c, float r) { return pc.f->reset == 0 && occluded(c, r, true); }

/// Halbmesser eines Blocks mit allem, was darin schwankt oder ein Shader des Spiels hinausschiebt.
/// Ferne Kronen sind breiter, siehe `look`
float room(Field* f, uint k) {
    float r = f->blocks[k].w;
    return (f->marks != nullptr && f->marks[k].x >= TALL ? r * 1.25 : r) + .25 + f->reach;
}

/// Blöcke des Felds pc.level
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
        // Pflanzen: Jeder Block weiß, wie weit man etwas daraus sieht
        float far = f->marks[k].x;
        if (d > (far < 0 ? -far * f->limit.x : far * f->limit.y)) return;
    }
    // Ganz verdeckt: Darüber entscheidet erst die neue Tiefe
    if (hid(b.xyz, r)) {
        uint at = append(Q_LATE_BLOCKS, 1, 64);
        if (at < pc.w->max_nodes) pc.w->blocks[pc.w->max_nodes - 1 - at] = uint2(pc.level, k);
        return;
    }
    uint at = append(Q_BLOCKS, 1, 1);
    if (at < pc.w->max_nodes) pc.w->blocks[at] = uint2(pc.level, k);
}
/// Was die neue Tiefe doch zeigt, kommt hinter die anderen Blöcke. Die verdeckten stehen am Ende derselben Liste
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

/// Eine Kopie, wie sie in diesem Bild steht
struct Copy {
    float3 pos;
    float scale;
    float girth; // Breite im Verhältnis zur Höhe
    float4 rot;
    uint kind;
    float v; // Zufall der Kopie, 0 bis 1
};
Copy rooted(Seed s) {
    Copy c;
    c.pos = s.pos;
    c.scale = s.scale;
    c.girth = s.paint == 0 ? 1 : unpack_u8(s.paint).w * 2;
    c.rot = normalize(float4(int4(s.rot[0], s.rot[1], s.rot[2], s.rot[3])));
    c.kind = s.kind;
    c.v = float(s.variation) / 65535;
    return c;
}
/// Wo ein Gehender ist, wenn `part` seines Wegs hinter ihm liegt
Copy underway(Field* f, Walker w, float part) {
    Gait g = f->gaits[w.gait];
    float pose = frac(w.phase + w.pace * part + f->time * g.rate) * g.count;
    // Auf kurzem Weg drehen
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
/// Drehung, Größe und Ort als drei Zeilen
void rows_of(Copy s, float size, out float4 a, out float4 b, out float4 c) {
    float4 q = s.rot;
    float3 x = q.xyz * 2, xx = q.xyz * x, w = q.w * x;
    float xy = q.x * x.y, xz = q.x * x.z, yz = q.y * x.z;
    float3 wide = float3(size * s.girth, size, size * s.girth);
    a = float4(float3(1 - xx.y - xx.z, xy - w.z, xz + w.y) * wide, s.pos.x);
    b = float4(float3(xy + w.z, 1 - xx.x - xx.z, yz - w.x) * wide, s.pos.y);
    c = float4(float3(xz - w.y, yz + w.x, 1 - xx.x - xx.y) * wide, s.pos.z);
}

/// Zeile für eine Kopie. `old`: wo sie im vorigen Bild stand, `tint`: ihre Farbe mit Deckung.
/// `shrink`: kurz vor ihrer Grenze wird sie kleiner, sonst spränge sie ins Bild. `flat`: so weit ist sie schon ein Bild
void grow(uint row, Field* f, Copy s, Copy old, Kind kind, float shrink, float flat_, float4 tint) {
    float size = s.scale * shrink;
    Instance i;
    rows_of(s, size, i.m0, i.m1, i.m2);
    if (f->walkers == nullptr) {
        i.p0 = i.m0;
        i.p1 = i.m1;
        i.p2 = i.m2;
    } else {
        rows_of(old, size, i.p0, i.p1, i.p2);
    }
    i.skinned = nullptr;
    i.mesh = kind.mesh;
    i.flags = kind.flags;
    Mesh* m = pc.f->meshes + kind.mesh;
    float near = length(xform(i.m0, i.m1, i.m2, m->sphere.xyz) - pc.f->cam) - m->sphere.w * size * max(s.girth, 1);
    float far = seen_through(pc.f, i.flags);
    if (far > 0 && near < max(far, 6)) i.flags |= I_HOLES;
    i.scale = size * max(s.girth, 1);
    i.snow = max(f->snow * (.55 + .6 * s.v), f->least);
    i.glow = 1;
    i.variation = s.v;
    i.tint = tint;
    i.lod_bias = kind.lod_bias;
    i.dissolve = -flat_;
    if (flat_ > 0) i.flags |= I_HOLES;
    i.materials = m->materials;
    if (kind.paint > 0) i.materials = f->paints + (kind.paint - 1);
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
    i.lift = 0;
    i.own = 0;
    i.reach = kind.reach;
    pc.f->instances[row] = i;
}

/// Zum ersten Mal, oder im ersten Durchgang war sie verdeckt und nur das ist noch offen, oder es war ihr ganzer Block
static const uint FIRST = 0, LATE = 1, AGAIN = 2;
void look(uint2 id, uint when) {
    Field* f = pc.w->fields + id.x;
    Copy s, old;
    float4 tint = float4(1, 1, 1, 0);
    if (f->walkers == nullptr) {
        Seed seed = f->seeds[id.y];
        if (seed.paint != 0) tint = float4(unpack_u8(seed.paint).rgb * 2, 1);
        s = rooted(seed);
        old = s;
    } else {
        Walker w = f->walkers[id.y];
        s = underway(f, w, f->part);
        old = underway(f, w, f->was);
        if (w.tint != 0) tint = unpack_u8(w.tint);
    }
    Kind kind = f->kinds[s.kind];
    // Verborgenes hat eine negative Größe
    if (kind.mesh == NONE || s.scale <= 0 || (kind.flags & I_CLEAR) != 0) return;
    float d = length(s.pos - pc.f->cam), shrink = 1;
    float far = f->far * (.4 + .6 * s.v) * (1 - f->fewer * .45);
    float uneven = kind.far >= TALL ? .6 : .3;
    if (kind.far > 0) far = kind.far * (1 - uneven + uneven * s.v) * kind.limit;
    float gone = far > 0 ? d / far : 0;
    if (gone >= 1) return;
    Mesh* m = pc.f->meshes + kind.mesh;
    if (m->node_count == 0) return;
    if (kind.far > 0) {
        shrink = min((1 - gone) * 7, 1);
        if (kind.amount >= 0) {
            // Gras steht nach außen hin dünner. Wer geht, wird vorher klein
            float rest = min(1.35 - gone * kind.limit * 1.2, 1.08) * kind.amount - s.v;
            if (rest <= 0) return;
            shrink *= min(rest * 12.5, 1);
        } else if (kind.far >= TALL) {
            // Die übrigen Bäume füllen einen Teil der Lücken
            s.girth *= 1 + .25 * saturate((d / (kind.far * kind.limit) - .4) / .6);
        }
    } else if (gone > .8) shrink = (1 - gone) * 5;
    if (f->fewer > 0) {
        // Schwache Karten: Weiter weg schrumpfen erst die einen, dann die anderen
        float luck = float(id.y * 0x9E3779B1 >> 16) / 65536;
        shrink *= saturate((1 - f->fewer * saturate((d - 7) / 12) - luck) * 9);
        if (shrink <= 0) return;
    }
    if (f->marks != nullptr) {
        float age = saturate((f->time - f->marks[id.y / 64].y) / GROW);
        if (age <= 0) return;
        shrink *= age * age * (3 - 2 * age);
    }
    // Auch was nur noch ein Punkt ist, ginge sonst auf einmal
    float points = m->sphere.w * s.scale * pc.f->lod_px / (TINY * d);
    if (points <= 1) return;
    shrink *= min((points - 1) * 2, 1);
    // Hülle ohne Drehung: Kugel um den Ursprung, in der die des Netzes liegt
    float4 q = s.rot;
    float3 o = m->sphere.xyz * float3(s.girth, 1, s.girth);
    float3 c = s.pos + (o + 2 * cross(q.xyz, cross(q.xyz, o) + q.w * o)) * s.scale * shrink;
    float r = m->sphere.w * s.scale * max(s.girth, 1) * shrink + ((kind.flags & I_WIND) != 0 ? .25 : 0);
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
                // Klein genug für ein Bild. Auf dem letzten Stück davor steht beides da, ineinander gestreut
                float px = 2 * m->sphere.w * s.scale * max(s.girth, 1) / (pixel_size(pc.f) * max(d, pc.f->near));
                flat_ = saturate((pc.w->far_px - px) / max(pc.w->far_px * .15, .001));
            }
            grow(row, f, s, old, kind, shrink, flat_, tint);
            if (flat_ < 1) {
                uint level = when == FIRST ? 0 : 8, n = append(Q_NODES + level, 1, 1);
                if (n < pc.w->max_nodes) pc.w->nodes[0][n] = uint2(row, 0);
            }
            if (flat_ > 0) {
                // Der zweite Durchgang hängt hinten an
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
