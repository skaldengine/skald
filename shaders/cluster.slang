// Ecken und Dreiecke eines Clusters lesen, gleich ob er immer da ist, auf einer Seite liegt oder zu einer Figur gehört.
// Gegenstück: crates/skald-asset/src/mesh/paged
#pragma once
#include "common.slang"
#include "math.slang"

/// Nummer eines Clusters im Bild: im immer geladenen Block mit diesem Bit, sonst Platz der Seite · 256 + Nummer darin
static const uint ROOT = 0x80000000;

struct Slab {
    Cluster* c;
    uint* data;
};
/// Eine Ecke, ausgepackt
struct Point {
    float3 pos;
    float3 normal;
    float3 tangent;
    float2 uv;
    uint color;
    uint left; // Händigkeit der Tangente
    uint fixed; // Naht: ein Relief hebt die Ecke nicht an
};

uint* page_at(Frame* f, uint slot) { return f->pages->chunks[slot >> 9] + (slot & 511) * 32768; }

Slab slab(Frame* f, Mesh* m, uint id) {
    Slab s;
    if ((id & ROOT) != 0) {
        s.c = m->clusters + (id & ~ROOT);
        s.data = m->data;
    } else {
        s.data = page_at(f, id >> 8);
        s.c = (Cluster*)s.data + (id & 255);
    }
    return s;
}
/// Nummer der Ecke im Netz einer Figur
uint figure_vertex(Mesh* m, Cluster* c, uint k) { return m->cverts[c->vert_off + k]; }

float3 corner_pos(Mesh* m, uint2 p) {
    int3 q = int3(p.x & 0x1fffff, (p.x >> 21 | p.y << 11) & 0x1fffff, p.y >> 10 & 0x1fffff);
    return float3(q + m->grid_min) * m->grid;
}
/// Ecke k ab d, Wort für Wort: Ein Zeiger auf Corner bringt den Compiler des Intel-Treibers zum Absturz
Corner corner_at(uint* d, uint k) {
    d = d + k * 5;
    Corner c;
    c.pos = uint2(d[0], d[1]);
    c.frame = d[2];
    c.uv = d[3];
    c.color = d[4];
    return c;
}
float2 corner_uv(float4 range, uint uv) { return range.xy + float2(uv & 0xffff, uv >> 16) * range.zw; }
/// Farbe und Ort allein: mehr braucht das Zeichnen nicht
float3 slab_pos(Mesh* m, Slab s, uint k, out uint color) {
    if (m->verts != nullptr) {
        Vertex* v = m->verts + figure_vertex(m, s.c, k);
        color = v->color;
        return v->pos;
    }
    Corner c = corner_at(s.data + s.c->vert_off, k);
    color = c.color;
    return corner_pos(m, c.pos);
}
float2 slab_uv(Mesh* m, Slab s, uint k) {
    if (m->verts != nullptr) return m->verts[figure_vertex(m, s.c, k)].uv;
    return corner_uv(s.c->uv, corner_at(s.data + s.c->vert_off, k).uv);
}
/// Drei Nummern im Cluster
uint3 slab_tri(Mesh* m, Slab s, uint t) {
    uint w;
    if (m->verts != nullptr)
        w = m->ctris[s.c->tri_off + t];
    else {
        uint* d = s.data + s.c->tri_off + (t * 3 >> 2);
        uint r = (t * 3 & 3) * 8;
        w = d[0] >> r;
        if (r > 8) w |= d[1] << (32 - r);
    }
    return uint3(w, w >> 8, w >> 16) & 255;
}

float3 frame_normal(uint f) { return oct_dec(float2(f & 2047, f >> 11 & 2047) / 2047.0 * 2 - 1); }
Point unpack(Mesh* m, Corner c, float4 uv) {
    Point p;
    p.pos = corner_pos(m, c.pos);
    p.normal = frame_normal(c.frame);
    float3 t, b;
    basis(p.normal, t, b);
    float turn = float(c.frame >> 22 & 511) * (2 * PI / 512);
    p.tangent = t * cos(turn) + b * sin(turn);
    p.uv = corner_uv(uv, c.uv);
    p.color = c.color;
    p.left = c.pos.y >> 31;
    p.fixed = c.frame >> 31;
    return p;
}
Point unpack(Vertex v) {
    Point p;
    p.pos = v.pos;
    p.normal = unpack_n(v.normal);
    p.tangent = unpack_n(v.tangent & ~1u);
    p.uv = v.uv;
    p.color = v.color;
    p.left = v.tangent & 1;
    p.fixed = 1;
    return p;
}
Point slab_point(Mesh* m, Slab s, uint k) {
    if (m->verts != nullptr) return unpack(m->verts[figure_vertex(m, s.c, k)]);
    return unpack(m, corner_at(s.data + s.c->vert_off, k), s.c->uv);
}

/// Kopf eines Strahlenteils: Bereich der UV, Zahl der Ecken und Dreiecke, zwei leer. Gegenstück: `RayPartGpu`
static const uint RAY_HEAD = 8;
float4 ray_range(uint* r) { return asfloat(uint4(r[0], r[1], r[2], r[3])); }
/// Dreieck, das ein Strahl getroffen hat: Nummern seiner Ecken und sein Material im Netz
uint4 ray_tri(Instance* i, Mesh* m, uint prim) {
    if (i->rays == nullptr) {
        uint k = prim + i->rt_first;
        return uint4(m->rt_idx[k * 3], m->rt_idx[k * 3 + 1], m->rt_idx[k * 3 + 2], m->rt_mat[k]);
    }
    // Vier Zahlen zu 16 Bit, als Worte gelesen: siehe `corner_at`
    uint* w = i->rays + RAY_HEAD + i->rays[4] * 5 + prim * 2;
    return uint4(w[0] & 0xffff, w[0] >> 16, w[1] & 0xffff, w[1] >> 16);
}
Point ray_point(Instance* i, Mesh* m, uint k) {
    if (i->rays == nullptr) return unpack(m->verts[k]);
    return unpack(m, corner_at(i->rays + RAY_HEAD, k), ray_range(i->rays));
}
float2 ray_uv(Instance* i, Mesh* m, uint k) {
    if (i->rays == nullptr) return m->verts[k].uv;
    return corner_uv(ray_range(i->rays), corner_at(i->rays + RAY_HEAD, k).uv);
}
