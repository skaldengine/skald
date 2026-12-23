// Karten der Welt von oben: Wasserstand und Spuren im Schnee.
#pragma once
#include "common.slang"

/// Höhe des nächsten Wasserspiegels, weit unten wo keiner ist
float water_at(Frame* f, float2 xz) {
    float2 uv = (xz - f->water_area.xy) * f->water_area.z;
    if (f->water_map == NONE || any(uv < .002) || any(uv > .998)) return -1e4;
    return T2[f->water_map].SampleLevel(S_LINEAR, uv, 0).x;
}

/// x: Eindrücktiefe in Metern, y: verdichteter Schnee 0..1. Die Karte wandert mit der Kamera, deshalb laufen Spuren zu
/// ihrem Rand hin aus
float2 trail(Frame* f, float2 xz) {
    float2 uv = (xz - f->trail_center) / f->trail_size + .5;
    float2 e = min(uv, 1 - uv);
    float k = saturate((min(e.x, e.y) - .002) * 12);
    if (k <= 0) return 0;
    return T2[f->trail_tex].SampleLevel(S_LINEAR, uv, 0).xy * float2(f->trail_depth, 1) * k;
}
