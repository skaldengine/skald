#pragma once
#include "common.slang"

struct Tone {
    float4 v;
};
struct Develop {
    float meter_strength, meter_min, meter_max, to_light;
    float to_dark, skip_low, skip_high, slow;
    float zones[12];
    uint local_map;
    float highlights, shadows, detail;
    uint table;
    float bloom, spread, dirt;
    uint dirt_map, glare_map;
    float flares, streak;
    float4 streak_color;
    float4 balance[3];
    Tone low, mid, high;
    float2 split;
    float vibrance, lut_strength;
    uint lut[2];
    float lut_mix, contrast;
    float3 lift;
    float saturation;
    float* curves;
    float2 blur;
    float blades, turn, cats_eye, squeeze;
};
static const uint CURVE = 64;
static const uint TABLE = 48;
