#define RASTER
#include "lamp_cell.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint> cells;
    Ref<Entry> entries;
    uint level;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] RWStructuredBuffer<uint> CELLS;
[[vk::binding(1, 2)]] RWStructuredBuffer<Entry> ENTRIES;
uint lamps_in(uint cell) { return CELLS[cell]; }
uint lamp_at(uint at) { return ENTRIES[at].light; }
void put_count(uint cell, uint n) { CELLS[cell] = n; }
void put_entry(uint at, Entry e) { ENTRIES[at] = e; }
#else
uint lamps_in(uint cell) { return pc.cells[cell]; }
uint lamp_at(uint at) { return pc.entries[at].light; }
void put_count(uint cell, uint n) { pc.cells[cell] = n; }
void put_entry(uint at, Entry e) { pc.entries[at] = e; }
#endif

static float STRENGTH[128];

uint weakest(uint n) {
    uint at = 0;
    for (uint k = 1; k < n; k++)
        if (STRENGTH[k] < STRENGTH[at]) at = k;
    return at;
}

[shader("compute")] [numthreads(64, 1, 1)]
void lamps_near(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    uint cell = id.x, cap = grid_cap(pc.level), list = grid_first(pc.level) + cell * cap;
    float4 lv = lamps(f).level[pc.level];
    float size = 1 / lv.w;
    float3 mid = lv.xyz + (float3(cell % GRID, cell / GRID % GRID, cell / (GRID * GRID)) + .5) * size;
    bool all = pc.level == GRID_LEVELS - 1;
    uint from = lamps(f).near[cell * 2], count = lamps(f).near[cell * 2 + 1], n = 0, low = 0;
    if (!all) {
        float4 up = lamps(f).level[pc.level + 1];
        uint3 i = uint3(clamp(floor((mid - up.xyz) * up.w), 0, float(GRID - 1)));
        uint over = i.x + (i.y + i.z * GRID) * GRID;
        from = grid_first(pc.level + 1) + over * grid_cap(pc.level + 1);
        count = lamps_in((pc.level + 1) * GRID_CELLS + over);
    }
    for (uint k = 0; k < count; k++) {
        Entry e;
        e.light = all ? lamps(f).near[from + k] : lamp_at(from + k);
        e.weight = 1;
        float w = reach(lamp(f, e.light), mid, size);
        if (w <= 0) continue;
        uint at = n;
        if (n < cap) {
            n++;
        } else {
            if (w <= STRENGTH[low]) continue;
            at = low;
        }
        STRENGTH[at] = w;
        put_entry(list + at, e);
        if (n == cap) low = weakest(cap);
    }
    put_count(pc.level * GRID_CELLS + cell, n);
}
