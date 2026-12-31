#pragma once
#include "common.slang"

struct Tiles {
    uint args[4];
    uint list[1];
};
static const uint BEAM = 97;
struct Beam {
    float3 pos;
    float area;
    float3 light;
    float pad;
};
struct Set {
    uint depth, normal, albedo, material, motion_out, hdr_out;
    uint back, back_mips;
    uint near_out, near;
    uint water, fog, prev_hdr, prev_depth;
    uint mask_out;
    uint tint_out, tint_old, motion, sun;
    uint react_out;
    uint glow_out, glow_old;
    uint drift, pad;
    Tiles* tiles;
    uint* grid;
    Tiles* plain;
};
struct Push {
    Frame* f;
    Set* s;
    Beam* beams;
    uint behind;
    uint id;
    uint2 lo, hi;
    float3 from;
    float size;
    float3 mid;
    float reach;
    float3 light;
};
[[vk::push_constant]] Push pc;

void put(Tiles* to, uint2 tile) {
    uint at;
    InterlockedAdd(to->args[0], 1, at);
    (&to->list[0])[at] = tile.x | tile.y << 16;
}
float3 ahead(Frame* f) { return -float3(f->view[2].xyz); }
