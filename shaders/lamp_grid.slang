#include "lamp_cell.slang"
#include "noise.slang"

struct Push {
    Lamps* g;
    Light* lights;
    uint level;
    uint number;
};
[[vk::push_constant]] Push pc;

Entry source(Lamps* g, bool all, uint at, uint k) {
    Entry e;
    e.light = 0;
    e.weight = 1;
    if (all) e.light = g->near[at + k];
    else e = g->entries[at + k];
    return e;
}

struct Lots {
    float sure;
    float step;
};
Lots shared_out(Lamps* g, Cell up, bool all, float3 mid, float size, float sum, uint cap) {
    Lots o = { 0, sum / cap };
    uint had = 0;
    for (uint round = 0; round < 4; round++) {
        uint n = 0;
        float rest = 0;
        for (uint k = 0; k < up.n; k++) {
            Entry e = source(g, all, up.at, k);
            float w = reach(pc.lights[e.light & 0xffff], mid, size) * e.weight;
            if (w >= o.step) n++;
            else rest += w;
        }
        o.sure = o.step;
        if (n == had || n >= cap) break;
        had = n;
        o.step = rest / (cap - n);
    }
    return o;
}

[shader("compute")] [numthreads(64, 1, 1)]
void lamp_grid(uint3 id: SV_DispatchThreadID) {
    Lamps* g = pc.g;
    uint cell = id.x, cap = grid_cap(pc.level);
    float4 lv = g->level[pc.level];
    float size = 1 / lv.w;
    float3 mid = lv.xyz + (float3(cell % GRID, cell / GRID % GRID, cell / (GRID * GRID)) + .5) * size;
    bool all = pc.level == GRID_LEVELS - 1;
    Cell up = { g->near[cell * 2], g->near[cell * 2 + 1] };
    if (!all) cell_in(g, mid, pc.level + 1, up);
    float sum = 0;
    uint n = 0;
    for (uint k = 0; k < up.n; k++) {
        Entry e = source(g, all, up.at, k);
        float w = reach(pc.lights[e.light & 0xffff], mid, size) * e.weight;
        sum += w;
        n += w > 0 ? 1 : 0;
    }
    Lots lots = {};
    if (n > cap) lots = shared_out(g, up, all, mid, size, sum, cap);
    uint list = grid_first(pc.level) + cell * cap;
    uint out_n = 0;
    float run = 0, given = 0;
    uint s = seed_of(id.xx, pc.number, pc.level);
    float next = rnd(s) * lots.step;
    if (sum > 0)
        for (uint k = 0; k < up.n && out_n < cap; k++) {
            Entry e = source(g, all, up.at, k);
            uint light = e.light & 0xffff;
            float w = reach(pc.lights[light], mid, size) * e.weight;
            if (w <= 0) continue;
            float share = w;
            if (w < lots.sure) {
                run += w;
                uint m = run > next ? uint(ceil((run - next) / lots.step)) : 0;
                next += m * lots.step;
                share = m * lots.step;
                e.weight *= share / w;
            }
            given += share;
            if (share <= 0) continue;
            e.light = light | uint(clamp(round(given / sum * 65535), 0, 65535)) << 16;
            g->entries[list + out_n++] = e;
        }
    if (out_n > 0) g->entries[list + out_n - 1].light |= 0xffff0000;
    g->cells[pc.level * GRID_CELLS + cell] = out_n;
}
