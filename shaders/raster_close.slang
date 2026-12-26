#pragma once

static const float CLOSE_FAR = 4096;

float4 close_packed(float2 share, float w) {
    float k = log2(1 + 8 * min(w, CLOSE_FAR)) / log2(1 + 8 * CLOSE_FAR) * 65535;
    uint n = uint(k + .5);
    return float4(share, float2(n >> 8, n & 255) / 255);
}
float close_depth(float4 c) {
    float k = (round(c.z * 255) * 256 + round(c.w * 255)) / 65535;
    return (exp2(k * log2(1 + 8 * CLOSE_FAR)) - 1) / 8;
}
