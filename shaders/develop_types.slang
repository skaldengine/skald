// Was alle Schritte der Entwicklung teilen: Daten vom Programm.
#pragma once
#include "develop_data.slang"

struct Push {
    Frame* f;
    Develop* d;
    float* expo;
    uint src, dst, aux, extra;
    float2 size, src_size;
    float2 texel; // Schrittweite in uv
    float amount;
    uint mode;
    uint dst2, depth;
};
[[vk::push_constant]] Push pc;
