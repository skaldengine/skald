// Was Teilchen und Bänder teilen: Daten vom Programm.
#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint* p;
    uint depth;
    uint count;
};
[[vk::push_constant]] Push pc;
