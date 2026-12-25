#pragma once
#include "pane_side.slang"

struct Push {
    Frame* f;
    uint* p;
    uint depth;
    uint pane;
    uint fog;
};
[[vk::push_constant]] Push pc;
