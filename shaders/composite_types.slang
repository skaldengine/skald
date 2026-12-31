#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint depth, albedo, normal, material, emissive, diff, spec, sun, fog, out_hdr;
    uint hist;
    uint out_fog;
    uint3 fog_size;
    uint sky_out;
    uint2 sky_size;
    uint hzb;
    uint motion;
    float hzb_level;
    uint out_mask;
    uint skin;
    uint style;
    float* expo;
    uint styles;
    uint turn, drift;
};
[[vk::push_constant]] Push pc;

float slice_z(float s) { return pc.f->fog_far * pow(s, 2.2); }
float z_slice(float z) { return pow(saturate(z / pc.f->fog_far), 1 / 2.2); }
