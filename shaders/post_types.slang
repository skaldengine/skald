// Was alle Schritte der Nachbearbeitung teilen: Daten vom Programm.
#pragma once
#include "develop_data.slang"

struct Push {
    Frame* f;
    uint src, dst, aux, depth;
    float2 size;
    float2 src_size;
    float amount;
    uint mode;
    float* expo;
    Develop* dev;
};
[[vk::push_constant]] Push pc;
