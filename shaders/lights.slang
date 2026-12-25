// Lampen auswählen: Aus der Liste der Zelle ziehen einige Lampen Lose, eine davon gewinnt nach ihrem Beitrag am Ort.
#pragma once
#include "common.slang"
#include "lamp_cell.slang"
#include "lamp_shape.slang"
#include "math.slang"
#include "noise.slang"

/// Lose aus der Liste einer Zelle: `n` Stück, gleichmäßig über die Stärke verteilt. Kurze Listen kommen ganz dran
struct Draw {
    uint at, most, i, k, n; // Anfang und Länge der Liste, Stelle darin, Los, Zahl der Lose
    float from, u;
    bool all;
    /// lots: Lose, r: Zufall
    __init(Cell cell, uint lots, float r) {
        at = cell.at;
        most = cell.n;
        i = 0;
        k = 0;
        all = cell.n <= lots;
        n = all ? cell.n : lots;
        from = 0;
        u = r;
    }
    /// Nächste Lampe und wofür sie steht (1 / Wahrscheinlichkeit)
    [mutating]
    bool next(Lamps* g, out uint light, out float weight) {
        light = 0;
        weight = 0;
        if (k >= n) return false;
        if (all) {
            Entry e = g->entries[at + k++];
            light = e.light & 0xffff;
            weight = e.weight;
            return true;
        }
        float want = (k++ + u) / n * 65535;
        while (i < most - 1) {
            float end = float(g->entries[at + i].light >> 16);
            if (end >= want) break;
            from = end;
            i++;
        }
        Entry e = g->entries[at + i];
        light = e.light & 0xffff;
        weight = e.weight * 65535 / (max(float(e.light >> 16) - from, 1) * n);
        return true;
    }
};

/// Ein Licht nach Stärke auswählen, dessen Beitrag hochrechnen. e: Beleuchtung der Fläche, noch ohne Schatten
bool pick_light(Frame* f, float3 p, float3 n, inout uint s, out Light l, out float3 dir, out float dist, out float3 e,
    float2 u, uint channels = 255) {
    l = {};
    dir = 0;
    dist = 0;
    e = 0;
    Draw d = Draw(cell_at(f, p), 6, rnd(s));
    float sum = 0, best = 0;
    uint id, won = 0;
    float w;
    while (d.next(f->lamps, id, w)) {
        Light c = f->lights[id];
        if ((c.flags & channels & 255) == 0) continue;
        Ray2Lamp r = to_lamp(c, p, u);
        float3 v = r.e * facing(c, p, n, r.dir);
        float g = lum(v) * w;
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            won = id;
            best = lum(v);
            e = v;
            dir = r.dir;
            dist = r.dist;
        }
    }
    if (sum <= 0) return false;
    l = f->lights[won];
    e *= sum / best;
    return true;
}
/// So weit muss der Weg zur Lampe frei sein. dist: Entfernung aus pick_light
float free_way(Light l, float dist) {
    return (l.flags & LF_BARE) != 0 ? 0 : dist - max(max(.03, l.radius * 1.2), l.gap);
}
