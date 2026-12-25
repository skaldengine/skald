#pragma once
#include "develop_data.slang"
#include "post_look.slang"

struct Push {
    Frame* f;
    uint src, dst, aux, depth;
    float2 size;
    float2 src_size;
    float amount;
    uint mode;
    float* expo;
    Develop* dev;
    Look* look;
    uint near_;
    float2 tiles;
    float tile;
};
[[vk::push_constant]] Push pc;
