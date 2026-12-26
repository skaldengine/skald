#pragma once
#include "common.slang"
#include "math.slang"

static const uint CELLS_BEGIN = 4;
static const uint CELL_LEVELS = 4;
static const uint CELL_STEP = 4;
static const uint SMALLEST_CELL = 2;
static const uint MOST_LOOKS = 64;

#ifdef WEB
Ref<uint> decal_cells(Scene f) { return { f.decal_world.x, f.decal_world.y }; }
#else
Ref<uint> decal_cells(Scene f) { return (uint*)f.decal_world; }
#endif

uint decals_of(Ref<uint> t, uint bits, uint key) {
    uint at = key * 2654435761u >> (32 - bits);
    for (uint k = 0; k < MOST_LOOKS; k++) {
        uint list = t[CELLS_BEGIN + at * 2 + 1];
        if (list == 0 || t[CELLS_BEGIN + at * 2] == key) return list;
        at = (at + 1) & ((1u << bits) - 1);
    }
    return 0;
}
void put_in(uint k, inout uint n, inout uint id[STACK]) {
    if (n == STACK) {
        if (k <= id[0]) return;
        for (uint i = 1; i < STACK; i++) id[i - 1] = id[i];
        n--;
    }
    uint at = n++;
    for (; at > 0 && id[at - 1] > k; at--) id[at] = id[at - 1];
    id[at] = k;
}
uint decals_at(Scene f, float3 p, out uint id[STACK]) {
    id = {};
    uint n = 0;
    Ref<uint> t = decal_cells(f);
    uint bits = t[0], used = t[1], lists = CELLS_BEGIN + (2u << bits);
    float size = float(SMALLEST_CELL);
    for (uint level = 0; level < CELL_LEVELS; level++) {
        uint3 c = uint3(int3(floor(p / size))) & 1023;
        size *= float(CELL_STEP);
        if ((used >> level & 1) == 0) continue;
        uint list = decals_of(t, bits, level << 30 | c.x << 20 | c.y << 10 | c.z);
        for (uint i = list & 255; i > 0; i--) {
            uint k = t[lists + (list >> 8) + i - 1];
            Decal d = f.decals[k];
            if (all(abs(xform(d.m0, d.m1, d.m2, p)) <= 1)) put_in(k, n, id);
        }
    }
    return n;
}
