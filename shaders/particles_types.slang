// Was Teilchen und Bänder teilen: Daten vom Programm.
#pragma once
#include "common.slang"

/// kind: 0 Staub und Rauch, 1 Funke, 2 Brocken, 3 Glut, 4 Flamme, 5 Tropfen
struct Particle {
    float3 pos;
    float size;
    float4 color;
    float3 vel;
    float kind;
};
struct Push {
    Frame* f;
    Particle* p;
    uint depth;
    uint count;
};
[[vk::push_constant]] Push pc;
