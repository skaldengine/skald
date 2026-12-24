// Bewegtes Wasser: Stand, Dünung und gerechnete Zellen. Gegenstück zu crates/skald-render/src/water/live.rs und
// frame/water/swash.rs. Wer hier nach einer Stelle fragt, bekommt dieselbe Oberfläche wie das Spiel.
#pragma once
#include "common.slang"
#include "water_ocean.slang"

struct LiveCell {
    float level; // in trockenen Zellen die Höhe des Grundes
    uint flow; // zwei halbe Zahlen
    uint deep; // Tiefe und Brodeln, zwei halbe Zahlen
};
struct Train {
    float2 k;
    float amp;
    float shift;
};
struct Live {
    LiveCell* cells;
    Train* trains;
    float2 corner; // des Ausschnitts, den die Zellen zeigen
    float cell;
    uint nx, nz;
    uint trains_n;
    float level; // Spiegel des offenen Wassers
    uint open; // hinter dem gerechneten Gebiet geht das Wasser weiter
    float rest; // Spiegel, wie die Szene ihn beschreibt
    float lift; // und wie weit er jetzt davon entfernt ist
    float4 area; // gerechnetes Gebiet: Ecke und Kanten
    float2 lo, hi; // Rechteck des ganzen Gewässers
    Ocean* ocean; // Wellen, die der Wind macht, sonst leer
};
/// Innen ist es trocken
struct Hull {
    float3 pos;
    float len;
    float4 turn;
    float wide, high, bow, pad;
};
/// Fenster vor der Kamera, darin ein Gewässer in feiner Auflösung: Spiegel, Strömung, Schaum, Nässe
struct Tide {
    Live* list;
    Hull* hulls;
    uint hulls_n;
    uint main; // Nummer des Gewässers im Fenster
    float2 corner;
    float size; // Meter
    float base; // Höhen für die Nässe zählen ab hier
    uint level; // x: Spiegel, y: Tiefe
    uint stream; // Strömung x, z, Brodeln, Anteil offenen Wassers
    uint wash; // frischer Schaum, alter Schaum, wie hoch es zuletzt stand, wie nass es noch ist
    uint n; // Zellen je Kante
};
/// So stark laufen die Kämme zusammen, wie in swell.rs
static const float SHARP = .85;
/// Breite des Streifens, in dem gerechnetes in offenes Wasser übergeht, wie in sea.rs
static const float BELT = 14;

float2 halves(uint v) { return float2(f16tof32(v & 0xffff), f16tof32(v >> 16)); }

/// Verschiebung durch die Dünung für ein Teilchen, das bei p ruht. px: Meter je Bildpunkt, Kürzeres fällt weg
float3 swell(Live* l, float2 p, float px) {
    float3 o = 0;
    for (uint i = 0; i < l->trains_n; i++) {
        Train t = l->trains[i];
        float k = length(t.k), s, c;
        sincos(dot(t.k, p) + t.shift, s, c);
        float a = t.amp * smoothstep(3, 1, px * k);
        o += float3(-t.k.x / k * s * SHARP, c, -t.k.y / k * s * SHARP) * a;
    }
    return o;
}
/// Neigung der Dünung und wie weit sich ihre Fläche staucht: unter 0,4 brechen die Kämme
float3 swell_slope(Live* l, float2 p, float px) {
    float2 g = 0;
    float xx = 1, zz = 1, xz = 0;
    for (uint i = 0; i < l->trains_n; i++) {
        Train t = l->trains[i];
        float k = length(t.k), s, c;
        sincos(dot(t.k, p) + t.shift, s, c);
        float a = t.amp * smoothstep(3, 1, px * k);
        g -= t.k * s * a;
        float q = c * a * SHARP / k;
        xx -= t.k.x * t.k.x * q;
        zz -= t.k.y * t.k.y * q;
        xz -= t.k.x * t.k.y * q;
    }
    float j = xx * zz - xz * xz;
    return float3(g / max(j, .35), j);
}
/// Höhe der Dünung über einem festen Ort
float swell_at(Live* l, float2 p) {
    if (l->trains_n == 0) return 0;
    float2 q = p - swell(l, p, 0).xz;
    return swell(l, p - swell(l, q, 0).xz, 0).y;
}
/// Anteil des offenen Wassers: 1 draußen und am Rand des Gebiets, 0 innen
float share(Live* l, float2 p) {
    if (l->cells == nullptr) return 1;
    if (l->open == 0) return 0;
    float2 q = min(p - l->area.xy, l->area.xy + l->area.zw - p);
    float t = saturate(1 - min(q.x, q.y) / BELT);
    return t * t * (3 - 2 * t);
}

struct Pond {
    float y;
    float wet; // 0 = trocken
    float depth;
    float churn;
    float2 flow;
    float2 slope;
};
bool in_cells(Live* l, float2 p) {
    float2 u = (p - l->corner) / l->cell;
    return l->cells != nullptr && all(u >= 0) && u.x < float(l->nx) && u.y < float(l->nz);
}
/// Zelle unter einem Ort, wenn dort ein Tor zwischen zwei Spiegeln steht, siehe `bars` in basin/grid.rs
bool barred(Live* l, float2 p) {
    int2 c = clamp(int2(floor((p - l->corner) / l->cell)), int2(0), int2(l->nx, l->nz) - 1);
    return halves(l->cells[c.y * int(l->nx) + c.x].deep).y < 0;
}
/// Seite des Tors, zu der ein Ort gehört: Er selbst, oder im Tor die nächste Stelle davor
float2 side_of(Live* l, float2 p) {
    if (!barred(l, p)) return p;
    float2 mid = l->corner + (floor((p - l->corner) / l->cell) + .5) * l->cell, best = p;
    float near = 1e9;
    for (int k = 0; k < 8; k++) {
        float2 e = (k & 1 ? 1 : -1) * float2(k & 2 ? 0 : 1, k & 2 ? 1 : 0), q = mid + e * l->cell * float(1 + k / 4);
        int2 c = int2(floor((q - l->corner) / l->cell));
        if (any(c < 0) || c.x >= int(l->nx) || c.y >= int(l->nz)) continue;
        if (halves(l->cells[c.y * int(l->nx) + c.x].deep).x <= 0) continue;
        float d = dot(q - p, e);
        if (d >= near) continue;
        near = d;
        best = q;
    }
    return best;
}
/// Gerechnetes Wasser zwischen vier Zellen. Nur nasse zählen, deshalb steht es bis an die Wand waagrecht
Pond pond_at(Live* l, float2 p) {
    Pond o = {};
    float2 u = max((p - l->corner) / l->cell - .5, 0);
    int2 c = min(int2(u), int2(l->nx, l->nz) - 2);
    float2 f = saturate(u - float2(c));
    float w = 0, q[4], best = -1e4;
    for (int k = 0; k < 4; k++) {
        int2 e = int2(k & 1, k >> 1);
        LiveCell z = l->cells[(c.y + e.y) * int(l->nx) + c.x + e.x];
        float2 deep = halves(z.deep);
        float a = (e.x == 1 ? f.x : 1 - f.x) * (e.y == 1 ? f.y : 1 - f.y);
        q[k] = -1e5;
        best = max(best, z.level);
        if (deep.x <= 0) continue;
        q[k] = z.level;
        w += a;
        o.y += z.level * a;
        o.depth += deep.x * a;
        o.churn += deep.y * a;
        o.flow += halves(z.flow) * a;
    }
    o.wet = w;
    if (w < .001) {
        o.y = best;
        return o;
    }
    o.y /= w;
    o.flow /= w;
    for (int k = 0; k < 4; k++)
        if (q[k] < -9e4) q[k] = o.y;
    o.slope = float2(lerp(q[1] - q[0], q[3] - q[2], f.y), lerp(q[2] - q[0], q[3] - q[1], f.x)) / l->cell;
    return o;
}

/// Lage im Fenster, 0 bis 1
float2 in_window(Tide* t, float2 p) { return (p - t->corner) / t->size; }
bool covers(Tide* t, float2 p) {
    float2 u = in_window(t, p);
    return all(u > .004) && all(u < .996);
}

/// Liegt der Ort in einem Boot?
bool in_hull(Tide* t, float3 p) {
    for (uint i = 0; i < t->hulls_n; i++) {
        Hull h = t->hulls[i];
        float3 d = p - h.pos;
        if (dot(d, d) > h.len * h.len + h.high * h.high + h.wide * h.wide) continue;
        // Mit der umgekehrten Drehung in das Boot
        float3 a = -h.turn.xyz, q = 2 * cross(a, d);
        d = d + h.turn.w * q + cross(a, q);
        // Dieselbe Form wie BoatDesc::half in phys/hull.rs: nach unten schmaler, zu den Spitzen hin höher
        float z = abs(d.z) / h.len, kiel = .35 * pow(z, 4), up = d.y / (2 * h.high) + .5;
        if (z >= 1 || up <= kiel || up >= 1) continue;
        float b = h.wide * (1 - pow(z, h.bow)) * (.6 + .4 * sqrt((up - kiel) / (1 - kiel)));
        if (abs(d.x) < b * .985) return true;
    }
    return false;
}
