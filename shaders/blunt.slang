#pragma once
#include "common.slang"
#include "math.slang"

float blunt(Scene f, float rough, float3 x, float3 y) {
    if ((f.tests & T_SHINE) != 0) return rough;
    float spread = .5 * (dot(x, x) + dot(y, y)) * exp2(2 * f.mip_bias);
    return sqrt(sqrt(min(sq(sq(rough)) + min(spread, .18), 1)));
}
