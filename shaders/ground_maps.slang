// Karten der Welt von oben: Wasserstand und Spuren im Schnee.
#pragma once
#include "common.slang"

/// Höhe des nächsten Wasserspiegels, weit unten wo keiner ist
float water_at(Frame* f, float2 xz) {
    float2 uv = (xz - f->water_area.xy) * f->water_area.z;
    if (f->water_map == NONE || any(uv < .002) || any(uv > .998)) return -1e4;
    return T2[f->water_map].SampleLevel(S_LINEAR, uv, 0).x;
}

/// Zellen der Karte der Spuren je Seite. Gegenstück: crates/skald-render/src/frame/tracks/map.rs
static const uint TRAIL_N = 2048;
/// x: Eindrücktiefe in Metern, y: verdichteter Schnee 0..1. Die Karte wandert mit der Kamera, deshalb laufen Spuren zu
/// ihrem Rand hin aus
float2 trail(Frame* f, float2 xz) {
    if (f->trail_size <= 0) return 0; // niemand hat etwas hinterlassen
    float2 uv = (xz - f->trail_center) / f->trail_size + .5;
    float2 e = min(uv, 1 - uv);
    float k = saturate((min(e.x, e.y) - .002) * 12);
    if (k <= 0) return 0;
    // Die Karte liegt als endlose Kachel in der Welt, ihre Ecke wandert darin
    float2 at = float2(f->trail_at & 0xffff, f->trail_at >> 16) / float(TRAIL_N);
    return T2[f->trail_tex].SampleLevel(S_REPEAT, uv + at, 0).xy * k;
}
