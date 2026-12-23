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

/// Was außer der Länge des Verlaufs gemerkt wird: kurzes Mittel der Helligkeit (16 Bit) und Streuung der Strahlen
/// (8 Bit, deshalb mit r zufällig gerundet), beides als Logarithmus
float4 pack_memory(float n, float brief, float spread, float r) {
    uint b = uint(saturate((log2(max(brief, 1.6e-5)) + 16) / 32) * 65535 + .5);
    float s = floor(saturate((log2(max(spread, 1e-9)) + 30) / 60) * 255 + r) / 255;
    return float4(n / 255, float(b >> 8) / 255, float(b & 255) / 255, s);
}
float brief_stops(float4 m) { return (round(m.y * 255) * 256 + round(m.z * 255)) / 65535 * 32 - 16; }
float spread_stops(float4 m) { return m.w * 60 - 30; }
