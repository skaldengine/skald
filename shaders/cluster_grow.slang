// Halme und Blätter wachsen stufenlos von einer Detailstufe zur nächsten. Die gröbere hat halb so viele, dafür größere:
// Auf dem Weg dorthin schrumpft einer von zwei Nachbarn auf nichts, der andere übernimmt seine Fläche und Farbe. Am
// Wechsel sehen beide Stufen gleich aus. Gegenstück: crates/skald-asset/src/mesh/foliage/merge.rs
#pragma once
#include "cluster.slang"

/// Bits von `Cluster::grow`, darunter eines je Halm, der verschwindet. Gegenstück: paged/blob.rs
static const uint GROW_CARDS = 1u << 31, GROW_BLADES = 1u << 30;

/// Wie weit der Weg zurückgelegt ist. own, next: Fehler dieser und der gröberen Stufe in Bildpunkten. Diese gilt,
/// solange own ≤ 1 < next ist. Im feinen Teil des Wegs steht alles still, damit Kronen aus der Nähe dicht bleiben
float growth(float own, float next) {
    float a = max(1 - own, 0), b = max(next - 1, 0);
    return saturate(a / max(a + b, 1e-4) * 1.6 - .6);
}

/// Zwei Farben mischen, der Wind in den oberen acht Bit bleibt der erste
uint grown_color(uint a, uint b, float t) {
    uint3 q = uint3(lerp(unpack_u8(a).rgb, unpack_u8(b).rgb, t * .5) * 255 + .5);
    return q.x | q.y << 8 | q.z << 16 | (a & 0xff000000);
}
/// Ecke k an ihren Ort zwischen den Stufen rücken
void grow(MeshView m, Slab s, uint k, inout float3 p, inout uint color, inout float3 normal) {
    bool card = (s.c.grow & GROW_CARDS) != 0;
    uint per = card ? 4 : 3, me = k / per, at = me * per, mate = (me ^ 1) * per;
    // Der letzte einer ungeraden Zahl hat keinen Nachbarn und bleibt, wie er ist
    if (mate + per > (s.c.counts & 0xff)) return;
    MeshRef<uint> d = s.data;
    uint v = s.c.vert_off;
    float t = s.grown, both = 1 - sq(1 - t);
    float3 a = corner_pos(m, corner_at(d, v, at).pos), b = corner_pos(m, corner_at(d, v, at + 1).pos);
    float3 e = corner_pos(m, corner_at(d, v, at + 2).pos), root = (a + b) * .5;
    if ((s.c.grow >> me & 1) != 0) {
        float3 mid = card ? (a + e) * .5 : (root + e) * .5;
        p = lerp(p, mid, t);
        return;
    }
    MeshCorner o = corner_at(d, v, mate + k - at);
    float3 a2 = corner_pos(m, corner_at(d, v, mate).pos), b2 = corner_pos(m, corner_at(d, v, mate + 1).pos);
    float3 e2 = corner_pos(m, corner_at(d, v, mate + 2).pos);
    float wide = max(length(b - a), 1e-6), wide2 = length(b2 - a2);
    if (card) {
        float more = min(wide2 * length(e2 - b2) / max(wide * length(e - b), 1e-9), 1.6);
        float3 mid = (a + e) * .5;
        p = mid + (p - mid) * sqrt(1 + more * both);
    } else {
        // Sehr breite Halme wachsen auch in die Länge, damit sie Halme bleiben
        float len = max(length(e - root), 1e-5);
        float w = wide + wide2 * length(e2 - (a2 + b2) * .5) / len, s = max(sqrt(w / (len * .4)), 1);
        p = lerp(p, root + (p - root) * (k == at + 2 ? s : w / (s * wide)), both);
        normal = normalize(lerp(normal, normalize(normal + frame_normal(o.frame) + 1e-5), t) + 1e-6);
    }
    color = grown_color(color, o.color, t);
}

/// Wie `slab_pos` und `slab_point`, für Cluster aus der Liste der gezeichneten
float3 drawn_pos(MeshView m, Slab s, uint k, out uint color) {
    float3 p = slab_pos(m, s, k, color), n = float3(0, 1, 0);
    if (s.grown > 0) grow(m, s, k, p, color, n);
    return p;
}
Point drawn_point(MeshView m, Slab s, uint k) {
    Point p = slab_point(m, s, k);
    if (s.grown > 0) grow(m, s, k, p.pos, p.color, p.normal);
    return p;
}
