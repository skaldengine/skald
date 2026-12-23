// Lichtgitter: für jede Zelle die Liste der Lampen, die sie erreichen, von grob nach fein.
#include "lamp_cell.slang"
#include "noise.slang"

struct Push {
    Lamps* g;
    Light* lights;
    uint level;
    uint number;
};
[[vk::push_constant]] Push pc;

/// Woraus die Zelle auswählt: die Liste der größeren Zelle um sie herum, beim gröbsten Würfel alle Lampen
Entry source(Lamps* g, bool all, uint at, uint k) {
    Entry e;
    e.light = k;
    e.weight = 1;
    if (!all) e = g->entries[at + k];
    return e;
}

[shader("compute")] [numthreads(64, 1, 1)]
void lamp_grid(uint3 id: SV_DispatchThreadID) {
    Lamps* g = pc.g;
    uint cell = id.x, cap = grid_cap(pc.level);
    float4 lv = g->level[pc.level];
    float size = 1 / lv.w;
    float3 mid = lv.xyz + (float3(cell % GRID, cell / GRID % GRID, cell / (GRID * GRID)) + .5) * size;
    bool all = pc.level == GRID_LEVELS - 1;
    Cell up = { 0, g->slots };
    if (!all) cell_in(g, mid, pc.level + 1, up);
    float sum = 0;
    uint n = 0;
    for (uint k = 0; k < up.n; k++) {
        Entry e = source(g, all, up.at, k);
        float w = reach(pc.lights[e.light & 0xffff], mid, size) * e.weight;
        sum += w;
        n += w > 0 ? 1 : 0;
    }
    uint list = grid_first(pc.level) + cell * cap;
    uint out_n = 0;
    float run = 0;
    // Passt nicht alles hinein, zieht jede Lampe nach ihrer Stärke Lose, und die Gezogenen zählen entsprechend mehr
    uint s = seed_of(id.xx, pc.number, pc.level);
    float step = sum / cap, next = rnd(s) * step;
    uint drawn = 0;
    if (sum > 0)
        for (uint k = 0; k < up.n && out_n < cap; k++) {
            Entry e = source(g, all, up.at, k);
            uint light = e.light & 0xffff;
            float w = reach(pc.lights[light], mid, size) * e.weight;
            if (w <= 0) continue;
            float end = run + w, share = w;
            if (n > cap) {
                uint m = end > next ? uint(ceil((end - next) / step)) : 0;
                next += m * step;
                drawn += m;
                share = m * step;
                e.weight *= share / w;
            }
            run = end;
            if (share <= 0) continue;
            e.light = light | uint(clamp(round((n > cap ? float(drawn) / cap : run / sum) * 65535), 0, 65535)) << 16;
            g->entries[list + out_n++] = e;
        }
    // Der letzte Eintrag schließt den Kreis
    if (out_n > 0) g->entries[list + out_n - 1].light |= 0xffff0000;
    g->cells[pc.level * GRID_CELLS + cell] = out_n;
}
