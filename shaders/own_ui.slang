#pragma once
#include "own_more.slang"

namespace own {

struct Ui {
    float2 uv;
    float2 at;
    float2 size;
    float4 color;
    float time;
    float pixel;
    uint sheet;

    float4 image(float2 uv) {
        if (sheet == 0) return 1;
        return T2[NonUniformResourceIndex(sheet)].Sample(S_LINEAR, uv);
    }
    float4 image(float2 uv, float level) {
        if (sheet == 0) return 1;
        return T2[NonUniformResourceIndex(sheet)].SampleLevel(S_LINEAR, uv, level);
    }
    float cover(float d) { return saturate(.5 - d / max(pixel, 1e-6)); }
};
}
