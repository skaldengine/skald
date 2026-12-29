#pragma once
#include "common.slang"
#include "water_live.slang"

struct WRow {
    float3 pos;
    float width;
    float2 dir;
    float steep;
    float along;
    float drop;
    float turb;
    float speed;
    float pad;
};
struct WVert {
    float3 pos;
    float steep;
    float2 flow;
    float2 uv;
    float edge;
    float drop;
    float turb;
    float half;
};
struct Water {
    WRow* line;
    uint cols, rows;
    float3 pos;
    float waves;
    float2 size;
    float clear;
    float foam;
    float3 color;
    float murk;
    float3 absorb;
    float speed;
    float rain;
    float bound;
};
struct Set {
    uint depth, normal, sun, hdr_in, hdr_out, motion_out, fog;
    uint wdepth, wflow, wnormal, wuv, prev_hdr, prev_depth;
    uint3 wave_a, wave_b;
    uint ripple;
    float2 ripple_pos;
    float ripple_size;
    float under;
    uint river, ground;
    Fall* falls;
    uint falls_n;
    uint mask_out;
    uint above;
    uint own;
    Tide* tide;
    uint lace;
    float eye_level;
    uint moves;
    uint pad;
};
struct Push {
    Frame* f;
    Water* w;
    float2* h0;
    Set* s;
    uint id, count, src, dst, dir;
    float patch_size;
    float2 corner;
    float2 shift;
};
[[vk::push_constant]] Push pc;
static const uint N = 256;
static const float3 PATCH = float3(61, 17.3, 4.7);
