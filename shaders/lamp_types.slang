#pragma once
#include "scene_ref.slang"

struct Patch {
    float3 pos;
    uint normal;
    float wide;
};
struct Light {
    float3 pos;
    float radius;
    float3 color;
    float range;
    float3 dir;
    float cone;
    float3 side;
    float inner;
    float2 size;
    uint kind;
    uint tex;
    Ref<Patch> patches;
    uint patches_n;
    uint flags;
    float gap;
    float fog;
    float shine;
    float fresh;
};
static const uint L_POINT = 0;
static const uint L_SPOT = 1;
static const uint L_RECT = 2;
static const uint L_DISC = 3;
static const uint L_TUBE = 4;
static const uint L_MESH = 5;
static const uint LF_BOTH = 256;
static const uint LF_BARE = 512;
static const uint LF_PROFILE = 1024;
static const uint LF_KEYED = 2048;
static const uint LF_HIDDEN = 4096;

static const uint GRID = 16;
static const uint GRID_CELLS = GRID * GRID * GRID;
static const uint GRID_LEVELS = 4;
uint grid_cap(uint level) { return 32 * (level + 1); }
uint grid_first(uint level) { return GRID_CELLS * 16 * level * (level + 1); }
struct Entry {
    uint light;
    float weight;
};
struct Lamps {
    float4 level[4];
    Ref<uint> cells;
    Ref<Entry> entries;
    Ref<uint> shown;
    uint slots;
    uint count;
    uint shown_n;
    uint channels;
    uint first;
    uint hidden_n;
    Ref<float4> balls;
    Ref<uint> near;
};
