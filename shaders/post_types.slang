#pragma once
#include "develop_data.slang"
#include "post_look.slang"

struct Push {
    Ref<Frame> f;
    uint src, dst, aux, depth;
    float2 size;
    float2 src_size;
    float amount;
    uint mode;
    Ref<float> expo;
    Ref<Develop> dev;
    Ref<Look> look;
    uint near_;
    float2 tiles;
    float tile;
    uint fine;
    float spread;
};
PASS(Push);
