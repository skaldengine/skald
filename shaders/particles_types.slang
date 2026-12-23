// Was Teilchen und Bänder teilen: Daten vom Programm.
#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint* p;
    uint depth;
    uint near, side; // vorderste Fläche von Glas, 1: nur dahinter, 2: nur davor
    uint fog; // Licht je Zelle des Nebels
};
[[vk::push_constant]] Push pc;

/// Auf der falschen Seite des Glases? w: Tiefe
bool other_side(float2 px, float w) {
    if (pc.side == 0) return false;
    float z = abs(T2[pc.near].Load(int3(px, 0)).x);
    return pc.side == 1 ? z == 0 || w <= z : z > 0 && w > z;
}
