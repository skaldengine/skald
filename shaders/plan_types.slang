#pragma once
#include "scene_ref.slang"

struct Strip {
    uint material;
    float half_width;
    float rut;
    uint color;
};
struct PlanLine {
    float2 a, b;
    float width;
    uint color;
};
struct Plan {
    Ref<uint> grid;
    Ref<Strip> strips;
    Ref<uint> colors;
    Ref<PlanLine> lines;
    float2 from;
    float per_m;
    uint w;
    uint h;
    float2 color_from;
    float color_per_m;
    uint cw;
    uint ch;
    uint lines_n;
    uint pad;
    float4 lines_box;
};
