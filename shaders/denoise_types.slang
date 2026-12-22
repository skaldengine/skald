// Was beide Schritte des Entrauschens teilen: Daten vom Programm.
#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint depth, normal, material, motion, prev_depth, prev_normal;
    uint in_diff, in_spec, in_sun; // verrauscht
    uint hist_diff, hist_spec, hist_sun; // letzter Frame
    uint hist_len;
    uint out_diff, out_spec, out_sun, out_len;
    uint step;
};
[[vk::push_constant]] Push pc;

Texture2D<float4> tx(uint i) { return T2[i]; }
