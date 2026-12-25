#pragma once
#include "flow_grid.slang"

struct Push {
    Frame* f;
    FlowGrid* g;
    uint a, b, c, d;
    uint n;
    uint turn;
    uint depth;
    uint pane;
    uint2 size;
    uint every;
    float fine;
};
[[vk::push_constant]] Push pc;
