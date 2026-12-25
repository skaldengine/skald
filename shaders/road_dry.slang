// Wo eine nasse Rennstrecke schon trocken gefahren ist. Gegenstück: crates/skald-core/src/cars/damp.rs
#pragma once
#include "common.slang"
#include "noise.slang"

/// Wie trocken die Straße hier schon gefahren ist, 0 bis 1. Zellen sind quer 0.25 m breit
float driven_dry(Scene f, float2 uv) {
    if (f.rubber.dry == 0) return 0;
    let dry = image((f.rubber.dry & 0xffffff) - 1);
    uint2 size = image_size((f.rubber.dry & 0xffffff) - 1);
    uint wide = size.x, high = size.y;
    float2 at = float2(uv.y / (f.rubber.dry >> 24), uv.x / .25 + high * .5);
    if (at.y < 0 || at.y > high) return 0;
    // Zellen sind lang: Rauschen bricht ihre Kanten
    at.y += (vnoise(float3(uv.x * 3, uv.y * .6, 51)) - .5) * .7;
    return dry.SampleLevel(S_LINEAR, at / float2(wide, high), 0).x;
}
