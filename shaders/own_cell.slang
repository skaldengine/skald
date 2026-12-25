#pragma once
#include "own_api.slang"
#include "own_sight.slang"

namespace own {

struct Cell {
    int3 id;
    int3 size;
    float3 uv;
    float4 old;
    bool first;
    int number;
    float time;
    float dt;
    bool sight;

    Grid was;

    float4 near(int x, int y = 0, int z = 0) { return was.cell(id + int3(x, y, z)); }
    float4 back(float3 at) { return was.at(at); }
    float4 back(float2 at) { return was.at(at); }
    float ray(float3 from, float3 dir, float far = 100) { return sight ? own_feel(from, dir, far) : -1; }
};
}
