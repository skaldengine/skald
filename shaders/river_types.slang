#pragma once
#include "common.slang"

struct Spray {
    float3 pos;
    float life;
    float3 vel;
    float size;
    float sun;
    float kind;
    float age;
    float seed;
};
struct Push {
    Frame* f;
    Fall* falls;
    Spray* spray;
    float2 corner;
    float cell;
    float dt;
    float2 shift;
    uint falls_n;
    uint fresh;
    uint a, b, c, d;
    uint flow_map;
    uint n;
    float pad;
    uint turn;
    float2 moved;
};
[[vk::push_constant]] Push pc;

static const int R = 512;

#define LOADT(t, q) T2[t].Load(int3(clamp(q, int2(0), int2(R - 1)), 0))

float2 at_cell(float2 p) { return (p + .5) * pc.cell + pc.corner; }
float4 lin(uint t, float2 p) { return T2[t].SampleLevel(S_LINEAR, (p + .5) / float(R), 0); }
