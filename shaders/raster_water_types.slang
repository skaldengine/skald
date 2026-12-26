#pragma once
#include "common.slang"

struct Pool {
    float3 color;
    float murk;
    float3 absorb;
    float waves;
    float foam;
    float speed;
    float level;
    float bound;
};
struct Bank {
    float3 pos;
    float steep;
    float2 flow;
    float2 uv;
    float3 normal;
    float turb;
};
struct Piece {
    float2 at;
    float2 size;
    uint pool;
    uint first;
    uint rows;
    uint last;
};
static const uint SIDE = 10, CORNERS = 6;
