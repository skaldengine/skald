// Was Teilchen und Bänder teilen: Daten vom Programm.
#pragma once
#include "pane_side.slang"

struct Push {
    Frame* f;
    uint* p;
    uint depth;
    uint pane; // siehe pane_side.slang
    uint fog; // Licht je Zelle des Nebels
};
[[vk::push_constant]] Push pc;
