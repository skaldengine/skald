#pragma once
#include "own_api.slang"

namespace own {

struct Speck {
    int id;
    int count;
    float time;
    float3 eye;
    float random;

    float3 pos;
    float size;
    float4 color;
    float3 trail;
    float soft;

    Grid was;

    float4 row(int y = 0) { return was.cell(int2(id, y)); }
};
}
