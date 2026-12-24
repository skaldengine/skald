// Strömungsgitter für Feuer und Rauch in der Nähe: Speicherlayouts, und wie man es liest. Die Geschwindigkeit steht auf
// den Seiten der Zellen (x auf der Seite nach −x und so fort), alles andere in ihrer Mitte.
// Gegenstück: crates/skald-render/src/frame/flow/slot.rs, crates/skald-render/src/view/flow.rs
#pragma once
#include "common.slang"

/// Was brennt oder qualmt: ein gedrehter Kasten oder eine Kugel
struct FlowSource {
    float3 pos;
    float heat; // so heiß wird es darin, 1 = helle Flamme
    float3 half_;
    float fuel; // Brennbares je Sekunde
    float4 back; // dreht aus der Welt in den Kasten
    float3 vel;
    float soot; // Rauch je Sekunde
    float grain; // Wellen je Meter in den Zungen
    float ragged; // 0 = brennt überall gleich, 1 = in einzelnen Zungen
    float seed;
    uint ball;
};
/// Druckwelle. Aufbau wie FxGust
struct FlowGust {
    float3 pos;
    float radius;
    float power;
    float front;
    float age;
    uint pad;
};
struct FlowGrid {
    float3 lo; // Ecke in der Welt
    float cell; // Meter je Zelle
    float3 was; // beides, als zuletzt gerechnet wurde
    float was_cell;
    uint3 n;
    uint fresh; // 1 = noch leer, 2 = weitergerückt: Alle Wände werden neu gesucht
    float3 wind;
    float dt;
    FlowSource* sources;
    FlowGust* gusts;
    Tread* treads;
    uint* walls; // je Zelle: Bit 0 bis 2 Wand auf der Seite nach −x, −y, −z, ab Bit 8 die offenen Seiten
    float* press; // Druck, dahinter die Quellen
    uint sources_n, gusts_n, treads_n, turn;
    float burn, soot, swell, cool; // Verbrennen je Sekunde, Rauch und Ausdehnung daraus, Abkühlen
    float fade, rise, swirl, share; // Vergehen des Rauchs, Auftrieb, Wirbel, wie sehr es zu sehen ist
    float3 color;
    float density;
    float3 tint;
    float heat;
    float owed; // Sekunden seit dem letzten Rechenschritt
    uint vel, stuff, light;
};
static const uint OPEN_W = 1, OPEN_E = 2, OPEN_D = 4, OPEN_U = 8, OPEN_N = 16, OPEN_S = 32;
static const uint OPEN_ALL = 63;

uint flow_at(uint3 n, int3 c) { return (uint(c.z) * n.y + uint(c.y)) * n.x + uint(c.x); }
bool flow_in(uint3 n, int3 c) { return all(c >= 0) && all(c < int3(n)); }
/// Offene Seiten einer Zelle. Außerhalb steht nichts im Weg
uint flow_open(FlowGrid g, int3 c) { return flow_in(g.n, c) ? g.walls[flow_at(g.n, c)] >> 8 & OPEN_ALL : OPEN_ALL; }

/// Eine Seite der Geschwindigkeit. p: Ort in Zellen, von der Ecke aus
float flow_u(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(.5, 0, 0)) / n, 0).x;
}
float flow_v(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(0, .5, 0)) / n, 0).y;
}
float flow_w(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(0, 0, .5)) / n, 0).z;
}
float3 flow_vel(uint tex, float3 n, float3 p) {
    return float3(flow_u(tex, n, p), flow_v(tex, n, p), flow_w(tex, n, p));
}
/// Ort so rücken, dass weiches Lesen nicht durch eine Wand greift: Dort endet es in der Mitte der eigenen Zelle
float3 flow_snug(FlowGrid g, float3 p) {
    int3 c = int3(floor(p));
    uint open = flow_open(g, c);
    if (open == OPEN_ALL) return p;
    float3 m = float3(c) + .5;
    if (p.x < m.x && (open & OPEN_W) == 0 || p.x > m.x && (open & OPEN_E) == 0) p.x = m.x;
    if (p.y < m.y && (open & OPEN_D) == 0 || p.y > m.y && (open & OPEN_U) == 0) p.y = m.y;
    if (p.z < m.z && (open & OPEN_N) == 0 || p.z > m.z && (open & OPEN_S) == 0) p.z = m.z;
    return p;
}
/// Luft in m/s an einem Ort der Welt, wenn eines der Gitter dort rechnet. inside: wie sehr, 0 = keines
float3 flow_air(FlowGrid* all, uint count, float3 p, out float inside) {
    inside = 0;
    for (uint i = 0; i < count; i++) {
        FlowGrid g = all[i];
        float3 n = float3(g.n), q = (p - g.lo) / g.cell, e = min(q, n - q);
        float in_ = saturate(min(e.x, min(e.y, e.z)) * .25) * g.share;
        if (in_ <= 0) continue;
        inside = in_;
        return flow_vel(g.vel, n, q);
    }
    return 0;
}
