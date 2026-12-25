// Das Lichtgitter lesen: Zelle zu einem Ort, und wie stark eine Lampe eine Zelle höchstens beleuchtet.
#pragma once
#include "common.slang"
#include "math.slang"

struct Cell {
    uint at; // wo ihre Liste in `Lamps.entries` beginnt
    uint n;
};
/// edge: Was außerhalb liegt, gehört zur nächsten Zelle am Rand
bool cell_in(LampsView g, float3 p, uint level, out Cell c, bool edge = false) {
    c.at = 0;
    c.n = 0;
    float4 lv = g.level[level];
    float3 q = floor((p - lv.xyz) * lv.w);
    if (edge) q = clamp(q, 0, GRID - 1);
    if (any(q < 0) || any(q >= GRID)) return false;
    uint3 i = uint3(q);
    uint k = i.x + (i.y + i.z * GRID) * GRID;
    c.at = grid_first(level) + k * grid_cap(level);
    c.n = g.cells[level * GRID_CELLS + k];
    return true;
}
/// Die feinste Zelle um einen Ort. Mehr als einen Kilometer von der Kamera entfernt gilt die am Rand
Cell cell_at(Scene f, float3 p) {
    Cell c = { 0, 0 };
#ifndef RASTER
    if (lamps(f).count > 0)
        for (uint k = 0; k < GRID_LEVELS; k++)
            if (cell_in(lamps(f), p, k, c, k == GRID_LEVELS - 1)) break;
#endif
    return c;
}
/// Größte Lichtstärke, die eine Zelle (Mitte, Kante) ungefähr erreicht. 0 = sicher dunkel
float reach(Light l, float3 mid, float size) {
    float g = lum(l.color);
    if (g <= 0) return 0;
    float3 v = mid - l.pos;
    float half = size * .87, wide = l.kind == L_TUBE ? l.size.x : l.kind > L_SPOT ? length(l.size) : 0;
    float d = length(v), close = max(d - half - wide, 0);
    if (close >= l.range) return 0;
    float ball = half + wide;
    if (d > ball) {
        // Winkel zwischen Achse und Zelle, um den Winkel der Zelle verkleinert
        float c = dot(v, l.dir) / d, open = ball / d;
        float rand = sqrt(max(1 - open * open, 0)), near = c * rand + sqrt(max(1 - c * c, 0)) * open;
        if (c >= rand) near = 1;
        if (l.cone > -1.5 && near < l.cone) return 0;
        if ((l.kind == L_RECT || l.kind == L_DISC) && (l.flags & LF_BOTH) == 0) {
            if (near <= 0) return 0;
            g *= max(near, .1);
        }
    }
    float s = max(d * d, half * half * .35);
    return g * max(sq(saturate(1 - sq(sq(close / l.range)))), 1e-4) / (s + sq(l.radius));
}
