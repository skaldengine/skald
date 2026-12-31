#pragma once
#include "math.slang"

float largest(float3 c) { return max(c.r, max(c.g, c.b)); }
float3 sunlit(float3 c, float3 before, inout float len, float3 mean, float wide, float n) {
    float sure = sqrt(wide + sq(len) * .00025 / max(n, 1) + 1e-5);
    float gone = saturate(largest(abs(before - mean)) / (3 * sure) - 1);
    len = lerp(len, min(len, 1), gone);
    return lerp(lerp(before, mean, gone), c, 1 / (len + 1));
}
