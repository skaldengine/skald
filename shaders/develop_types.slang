// Was alle Schritte der Entwicklung teilen: Daten vom Programm.
#pragma once
#include "develop_data.slang"

/// Figur, die sich vom Hintergrund abheben soll. Gegenstück: frame/develop/probe.rs
struct Probe {
    float3 foot;
    float radius;
    float3 head;
    float id;
    float4* res;
};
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
    Probe* probe;
};
[[vk::push_constant]] Push pc;
