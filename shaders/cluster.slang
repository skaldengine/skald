// Ecken und Dreiecke eines Clusters lesen, gleich ob er immer da ist, auf einer Seite liegt oder zu einer Figur gehört.
// Gegenstück: crates/skald-asset/src/mesh/paged
#pragma once
#include "common.slang"
#include "math.slang"

/// Nummer eines Clusters im Bild: im immer geladenen Block mit diesem Bit, sonst Platz der Seite · 256 + Nummer darin
static const uint ROOT = 0x80000000;

/// Cluster und der Speicher, auf den sich seine Verweise beziehen
struct Slab {
    Cluster c;
    MeshRef<uint> data;
    float grown; // Halme und Blätter: 0 = wie gespeichert, 1 = wie in der gröberen Stufe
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

/// Eintrag in der Liste der gezeichneten Cluster: Ding in den unteren 21 Bit, in den oberen acht sein Zustand beim
/// Wechsel der Stufe, 0 = ganz da. Bei Halmen und Blättern (`Cluster::grow`), wie weit sie gewachsen sind.
/// Teile von Reliefs haben dort ihre Nummer, siehe relief.slang
uint2 level_pack(uint thing, uint cluster, uint state) { return uint2(thing | state << 24, cluster); }
uint thing_of(uint2 v) { return v.x & 0x1fffff; }
uint level_of(uint2 v) { return v.x >> 24; }
/// Zeile des Dings, das im Bild der Dreiecke an einem Punkt mit der Nummer n > 0 steht
uint thing_at(uint2* visible, uint n) {
    return thing_of(visible[(n - 1) >> 7]);
}

/// Cluster aus seinem Block holen. Der Treiber von Intel liest über einen umgewandelten und weitergerückten Zeiger
/// (`(Cluster*)(d + a) + b`) Falsches und stürzt daran ab. Deshalb bleibt der Zeiger am Beginn seines Speichers stehen,
/// nur Nummern rücken weiter, und der Cluster kommt als Wert heraus.
Cluster cluster_at(MeshRef<uint> d, uint block, uint nr) {
    uint at = block + nr * 20;
    Cluster c;
    c.sphere = asfloat(uint4(d[at], d[at + 1], d[at + 2], d[at + 3]));
    c.lod_sphere = asfloat(uint4(d[at + 4], d[at + 5], d[at + 6], d[at + 7]));
    c.uv = asfloat(uint4(d[at + 8], d[at + 9], d[at + 10], d[at + 11]));
    c.cone = d[at + 12];
    // Im Block zählen die Verweise ab seinem Beginn, hier ab `d`
    c.vert_off = block + d[at + 13];
    c.tri_off = block + d[at + 14];
    c.counts = d[at + 15];
    c.lod_error = asfloat(d[at + 16]);
    c.parent_error = asfloat(d[at + 17]);
    c.child = d[at + 18];
    c.grow = d[at + 19];
    return c;
}
Slab slab(Scene f, MeshView m, uint id) {
    Slab s;
    s.grown = 0;
    if ((id & ROOT) != 0) {
        s.c = m.clusters[id & ~ROOT];
        s.data = m.data;
    } else {
        uint slot = id >> 8;
        s.data = pages(f).chunks[slot >> 9];
        s.c = cluster_at(s.data, (slot & 511) * 32768, id & 255);
    }
    return s;
}
/// Cluster aus der Liste der gezeichneten. Bei Halmen und Blättern sagt der Zustand, wie weit sie gewachsen sind
Slab slab_drawn(Scene f, MeshView m, uint2 v) {
    Slab s = slab(f, m, v.y);
    if (s.c.grow != 0) s.grown = float(level_of(v)) / 255;
    return s;
}
/// Nummer der Ecke im Netz einer Figur
uint figure_vertex(MeshView m, Cluster c, uint k) { return m.cverts[c.vert_off + k]; }

float3 corner_pos(MeshView m, uint2 p) {
    int3 q = int3(p.x & 0x1fffff, (p.x >> 21 | p.y << 11) & 0x1fffff, p.y >> 10 & 0x1fffff);
    return float3(q + m.grid_min) * m.grid;
}
/// Ecke k in Worten ab d[at]. Der Treiber von Intel verträgt weder einen Zeiger auf MeshCorner noch einen
/// weitergerückten, durch den mehrmals gelesen wird. Deshalb rückt hier und unten die Nummer weiter, nicht der Zeiger
MeshCorner corner_at(MeshRef<uint> d, uint at, uint k) {
    at += k * 5;
    MeshCorner c;
    c.pos = uint2(d[at], d[at + 1]);
    c.frame = d[at + 2];
    c.uv = d[at + 3];
    c.color = d[at + 4];
    return c;
}
float2 corner_uv(float4 range, uint uv) { return range.xy + float2(uv & 0xffff, uv >> 16) * range.zw; }
/// Farbe und Ort allein: mehr braucht das Zeichnen nicht
float3 slab_pos(MeshView m, Slab s, uint k, out uint color) {
    if (given(m.verts)) {
        VertexView v = view(m.verts, figure_vertex(m, s.c, k));
        color = v.color;
        return v.pos;
    }
    MeshCorner c = corner_at(s.data, s.c.vert_off, k);
    color = c.color;
    return corner_pos(m, c.pos);
}
float2 slab_uv(MeshView m, Slab s, uint k) {
    if (given(m.verts)) return m.verts[figure_vertex(m, s.c, k)].uv;
    return corner_uv(s.c.uv, corner_at(s.data, s.c.vert_off, k).uv);
}
/// Drei Nummern im Cluster
uint3 slab_tri(MeshView m, Slab s, uint t) {
    uint w;
    if (given(m.verts))
        w = m.ctris[s.c.tri_off + t];
    else {
        uint at = s.c.tri_off + (t * 3 >> 2), r = (t * 3 & 3) * 8;
        w = s.data[at] >> r;
        if (r > 8) w |= s.data[at + 1] << (32 - r);
    }
    return uint3(w, w >> 8, w >> 16) & 255;
}

float3 frame_normal(uint f) { return oct_dec(float2(f & 2047, f >> 11 & 2047) / 2047.0 * 2 - 1); }
Point unpack(MeshView m, MeshCorner c, float4 uv) {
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
Point slab_point(MeshView m, Slab s, uint k) {
    if (given(m.verts)) return unpack(m.verts[figure_vertex(m, s.c, k)]);
    return unpack(m, corner_at(s.data, s.c.vert_off, k), s.c.uv);
}

/// Kopf eines Strahlenteils: Bereich der UV, Zahl der Ecken und Dreiecke, Fehler, eins leer. Gegenstück: `RayPartGpu`
static const uint RAY_HEAD = 8;
float4 ray_range(MeshRef<uint> r) { return asfloat(uint4(r[0], r[1], r[2], r[3])); }
/// So weit liegt das Strahlennetz eines Geländes unter ihm
float ray_error(InstanceView i) { return !given(i.rays) ? 0 : asfloat(i.rays[6]); }
/// Dreieck, das ein Strahl getroffen hat: Nummern seiner Ecken und sein Material im Netz
uint4 ray_tri(InstanceView i, MeshView m, uint prim) {
    if (!given(i.rays)) {
        uint k = prim + i.rt_first;
        return uint4(m.rt_idx[k * 3], m.rt_idx[k * 3 + 1], m.rt_idx[k * 3 + 2], m.rt_mat[k]);
    }
    // Vier Zahlen zu 16 Bit, als Worte gelesen: siehe `corner_at`
    MeshRef<uint> r = i.rays;
    uint at = RAY_HEAD + r[4] * 5 + prim * 2, a = r[at], b = r[at + 1];
    return uint4(a & 0xffff, a >> 16, b & 0xffff, b >> 16);
}
Point ray_point(InstanceView i, MeshView m, uint k) {
    if (!given(i.rays)) return unpack(m.verts[k]);
    return unpack(m, corner_at(i.rays, RAY_HEAD, k), ray_range(i.rays));
}
float2 ray_uv(InstanceView i, MeshView m, uint k) {
    if (!given(i.rays)) return m.verts[k].uv;
    return corner_uv(ray_range(i.rays), corner_at(i.rays, RAY_HEAD, k).uv);
}
