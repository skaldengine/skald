// Scharf zwischen Bildpunkten lesen.
#pragma once
#include "common.slang"

/// Catmull-Rom mit fünf Zugriffen: Das alte Bild bleibt beim Verschieben scharf
float4 bicubic(Texture2D<float4> t, float2 uv, float2 size) {
    float2 p = uv * size, c = floor(p - .5) + .5, f = p - c;
    float2 w0 = f * (-.5 + f * (1 - .5 * f));
    float2 w1 = 1 + f * f * (-2.5 + 1.5 * f);
    float2 w2 = f * (.5 + f * (2 - 1.5 * f));
    float2 w3 = f * f * (-.5 + .5 * f);
    float2 w = w1 + w2;
    float2 o = w2 / w;
    float2 a = (c - 1) / size, b = (c + o) / size, d = (c + 2) / size;
    float4 r = t.SampleLevel(S_LINEAR, float2(b.x, a.y), 0) * w.x * w0.y
        + t.SampleLevel(S_LINEAR, float2(a.x, b.y), 0) * w0.x * w.y + t.SampleLevel(S_LINEAR, b, 0) * w.x * w.y
        + t.SampleLevel(S_LINEAR, float2(d.x, b.y), 0) * w3.x * w.y
        + t.SampleLevel(S_LINEAR, float2(b.x, d.y), 0) * w.x * w3.y;
    return r / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y);
}
